//! Only the vault and service readers get clear accounts. Network records
//! hold sealed rows, including removals. Unchanged rows keep their seals.
use super::{Account, Accounts, WorkCopy};
use crate::crypto::{derive, hmac, seal, unseal};
use crate::json::{Json, Map};
use crate::text::base64;
use std::collections::BTreeMap;
use zeroize::Zeroizing;

const LIMIT: usize = 24_000;
const MAX_ROWS: usize = 256;

struct Row {
    n: i64,
    value: Option<Account>,
    sealed: String,
}

impl Row {
    // A disconnect beats a simultaneous edit. Simultaneous edits converge
    // without relying on either device's clock.
    fn order(&self) -> (i64, bool, &str) {
        (self.n, self.value.is_none(), &self.sealed)
    }
}

type Rows = BTreeMap<String, Row>;

fn tag(key: &[u8], id: &str) -> String {
    crate::files::hex(&hmac(key, id.as_bytes()))
}

fn read(key: &[u8], index: &[u8], text: &str) -> Option<Rows> {
    let mut rows = Rows::new();
    if text.is_empty() {
        return Some(rows);
    }
    if text.len() > MAX_ROWS * (LIMIT + 80) {
        return None;
    }
    let object = Json::read(text)?;
    let input = &object.map()?.0;
    if input.len() > MAX_ROWS {
        return None;
    }
    for (name, encrypted) in input {
        let sealed = encrypted.str()?;
        if sealed.len() > LIMIT || name.len() != 64 {
            return None;
        }
        let bytes = Zeroizing::new(unseal(key, name.as_bytes(), &base64::decode(sealed)?)?);
        let data = Zeroizing::new(Json::read(std::str::from_utf8(&bytes).ok()?)?);
        let id = data.get_str("id")?;
        let n = data.get("n")?.int()?;
        if tag(index, id) != *name || !(0..i64::MAX - 1).contains(&n) {
            return None;
        }
        let value = match data.get("value")? {
            Json::Null => None,
            fields => {
                let account = Account::read(fields)?;
                if account.key != id || account.service == "github" {
                    return None;
                }
                Some(account)
            }
        };
        if rows.insert(id.to_string(), Row { n, value, sealed: sealed.into() }).is_some() {
            return None;
        }
    }
    Some(rows)
}

fn change(key: &[u8], index: &[u8], id: &str, n: i64, value: Option<Account>) -> Option<Row> {
    let fields = value.as_ref().map(|a| (*a.fields).clone()).unwrap_or_default();
    let data = Zeroizing::new(crate::json!({"id":id, "n":n, "value":fields}));
    let text = Zeroizing::new(data.to_string());
    let sealed = base64::encode(&seal(key, tag(index, id).as_bytes(), text.as_bytes()));
    if sealed.len() > LIMIT {
        return None;
    }
    Some(Row { n, value, sealed })
}

pub(super) fn join(mine: &[u8], owner: &str, previous: &str, kept: &str, incoming: &str) -> Option<WorkCopy> {
    if mine.len() != 32 || owner.is_empty() {
        return None;
    }
    let owner = owner.to_ascii_lowercase();
    let key = derive(mine, &format!("uplink work accounts v1 key {owner}"));
    let index = derive(mine, &format!("uplink work accounts v1 index {owner}"));
    let mut rows = read(&key, &index, previous)?;
    let received = read(&key, &index, incoming)?;
    let mut accounts = Accounts::load(kept).ok()?;
    if !kept.is_empty() && *accounts.saved() != kept {
        // Never infer a disconnect from a partial or malformed vault.
        return None;
    }
    // Keep the device's preferred order of readers.
    for account in &accounts.list {
        if account.service == "github" {
            continue;
        }
        let id = &account.key;
        let old = rows.get(id);
        if old.and_then(|r| r.value.as_ref()).is_some_and(|a| a.fields == account.fields) {
            continue;
        }
        let n = old.map_or(0, |r| r.n + 1);
        rows.insert(id.clone(), change(&key, &index, id, n, Some(Account::read(&account.fields)?))?);
    }
    for (id, row) in &mut rows {
        if row.value.is_some() && !accounts.list.iter().any(|a| a.key == *id) {
            *row = change(&key, &index, id, row.n + 1, None)?;
        }
    }
    for (id, row) in received {
        if rows.get(&id).is_none_or(|old| row.order() > old.order()) {
            rows.insert(id, row);
        }
    }
    if rows.len() > MAX_ROWS {
        return None;
    }
    let mut lines = Map::default();
    for (id, row) in rows {
        lines.0.push((tag(&index, &id), row.sealed.into()));
        match row.value {
            Some(a) => accounts.connected(a),
            None => accounts.disconnected(&id),
        }
    }
    Some(WorkCopy { kept: accounts.saved().to_string(), lines: Json::Map(lines).to_string() })
}

#[cfg(test)]
mod tests {
    use super::*;

    const KEY: &[u8] = &[17; 32];
    fn sync(before: &str, kept: &str, from: &str) -> WorkCopy {
        join(KEY, "owner", before, kept, from).unwrap()
    }
    fn account(service: &str, token: &str) -> String {
        format!(r#"[{{"service":"{service}","id":"one","name":"My team","token":"{token}"}}]"#)
    }

    #[test]
    fn only_bound_ciphertext_leaves_the_legacy_vault() {
        for service in ["notion", "sentry", "expo", "vercel", "figma", "linear"] {
            let old = account(service, "sample-only");
            let phone = sync("", &old, "");
            for field in ["sample-only", "My team", "\"token\""] {
                assert!(!phone.lines.contains(field));
            }
            assert_eq!(phone.kept, old);
            assert_eq!(sync("", "", &phone.lines).kept, old);
            assert_eq!(sync(&phone.lines, &old, "").lines, phone.lines);
            assert!(join(KEY, "other", "", "", &phone.lines).is_none());
            assert!(join(&[1; 32], "owner", "", "", &phone.lines).is_none());
            let mut damaged = Json::read(&phone.lines).unwrap().into_map();
            damaged.0[0].0.replace_range(..2, "xx");
            assert!(join(KEY, "owner", "", "", &Json::Map(damaged).to_string()).is_none());
        }
    }

    #[test]
    fn offline_additions_survive_and_old_copies_cannot_restore_a_disconnected_key() {
        let a = sync("", &account("expo", "one"), "");
        assert!(join(KEY, "owner", &a.lines, "[{}]", "").is_none());
        assert!(join(KEY, "owner", &a.lines, &a.kept, "broken").is_none());
        let b = sync("", &account("sentry", "two"), &a.lines);
        let both = sync(&a.lines, &a.kept, &b.lines);
        assert_eq!(both.lines, b.lines);
        assert!(both.kept.contains("expo") && both.kept.contains("sentry"));
        let edit = sync(&a.lines, &account("expo", "replacement"), "");
        let drop = sync(&a.lines, "", &edit.lines);
        assert!(drop.kept.is_empty());
        let merged = sync(&both.lines, &both.kept, &drop.lines);
        assert_eq!(merged.kept, account("sentry", "two"));
        assert_eq!(sync(&merged.lines, &merged.kept, &a.lines).lines, merged.lines);
        let reconnect = sync(&drop.lines, &account("expo", "new"), "");
        assert_eq!(sync(&merged.lines, &merged.kept, &reconnect.lines).lines, sync(&reconnect.lines, &reconnect.kept, &merged.lines).lines);
    }
}
