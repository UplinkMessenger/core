//! The device's work accounts. Publish a change only after the vault has accepted the new list.
use super::{Link, answers::Trouble};
use crate::json::{Json, Map};
use std::collections::{HashMap, HashSet};
use zeroize::Zeroizing;

pub(super) fn vault_key(user: &str) -> String {
    format!("work_accounts_{}", if user.is_empty() { "local".into() } else { user.to_lowercase() })
}

struct Account {
    service: String,
    key: String,
    fields: Zeroizing<Json>,
}

impl Account {
    fn read(row: &Json) -> Option<Self> {
        let service = row.get_str("service")?;
        if !matches!(service, "notion" | "sentry" | "vercel" | "expo" | "linear" | "figma" | "github") {
            return None;
        }
        let id = row.get_str("id")?;
        let name = row.get_str("name")?;
        let token = row.get_str("token").filter(|s| !s.is_empty())?;
        let mut keep = Map::default();
        keep.set("service", service);
        keep.set("id", id);
        keep.set("name", name);
        keep.set("token", token);
        for field in ["who", "whoId"] {
            if let Some(value) = row.get_str(field).filter(|v| !v.is_empty()) {
                keep.set(field, value);
            }
        }
        if let Some(places) = row.get("places").and_then(Json::map) {
            let valid: Vec<_> = places.0.iter().filter(|(_, value)| value.str().is_some()).cloned().collect();
            if !valid.is_empty() {
                keep.set("places", Map(valid));
            }
        }
        Some(Self { service: service.into(), key: format!("{service}:{id}"), fields: Zeroizing::new(Json::Map(keep)) })
    }

    fn knows(&self, place: &str) -> bool {
        !place.is_empty() && self.fields.get("places").and_then(|m| m.get_str(place)).is_some()
    }
}

#[derive(Default)]
struct Accounts {
    list: Vec<Account>,
    expired: HashSet<String>,
    opened: HashMap<String, String>,
    version: u64,
}

impl Accounts {
    fn load(kept: &str) -> Result<Self, Trouble> {
        if kept.is_empty() {
            return Ok(Self::default());
        }
        let rows = Zeroizing::new(Json::read(kept).ok_or(Trouble::Storage)?);
        let list = rows.list().ok_or(Trouble::Storage)?.iter().filter_map(Account::read).collect();
        Ok(Self { list, ..Self::default() })
    }

    fn saved(&self) -> Zeroizing<String> {
        if self.list.is_empty() {
            return Zeroizing::new(String::new());
        }
        let mut out = Zeroizing::new(String::from("["));
        for (i, account) in self.list.iter().enumerate() {
            if i > 0 {
                out.push(',');
            }
            account.fields.write(&mut out);
        }
        out.push(']');
        out
    }

    fn connected(&mut self, account: Account) {
        self.expired.remove(&account.key);
        if let Some(had) = self.list.iter_mut().find(|a| a.key == account.key) {
            *had = account;
        } else {
            self.list.push(account);
        }
        self.version = self.version.wrapping_add(1);
    }

    fn disconnected(&mut self, key: &str) {
        self.list.retain(|a| a.key != key);
        self.opened.retain(|_, v| v != key);
        self.expired.remove(key);
        self.version = self.version.wrapping_add(1);
    }

    fn order(&self, link: &Link<'_>) -> Result<Vec<usize>, Trouble> {
        let opened = self.opened.get(&format!("{}/{}", link.service, link.place));
        let mut order = vec![];
        let mut empty = Trouble::Hidden;
        for (index, account) in self.list.iter().enumerate() {
            if account.service == link.service && link.service != "github" {
                empty = Trouble::SignedOut;
                if !self.expired.contains(&account.key) {
                    order.push(index);
                }
            }
        }
        if order.is_empty() {
            return Err(empty);
        }
        order.sort_by_key(|&i| {
            let a = &self.list[i];
            if a.knows(&link.place) { 0 } else if opened == Some(&a.key) { 1 } else { 2 }
        });
        Ok(order)
    }

    fn answered(&mut self, link: &Link<'_>, version: u64, index: usize, failure: Option<Trouble>) -> Result<(), Trouble> {
        if self.version != version {
            return Err(Trouble::Cancelled);
        }
        let a = self.list.get(index).filter(|a| a.service == link.service).ok_or(Trouble::Cancelled)?;
        match failure {
            Some(Trouble::SignedOut) => {
                self.expired.insert(a.key.clone());
            }
            None if !link.place.is_empty() => {
                self.opened.insert(format!("{}/{}", link.service, link.place), a.key.clone());
            }
            _ => {}
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::json;

    #[test]
    fn vault_bytes() {
        assert_eq!(vault_key(""), "work_accounts_local");
        assert_eq!(vault_key("ABC"), "work_accounts_abc");
        let cases = Json::read(include_str!("../../vectors/work_reads_v1.json")).unwrap();
        for row in cases.get("vault").unwrap().list().unwrap() {
            let row = row.list().unwrap();
            let accounts = Accounts::load(row[0].str().unwrap());
            match row[1].str() {
                Some(kept) => assert!(accounts.unwrap().saved().as_str() == kept),
                None => assert!(matches!(accounts, Err(Trouble::Storage))),
            }
        }
    }

    #[test]
    fn known_place_then_last_success_then_the_rest() {
        let link = Link::parse("https://team.sentry.io/issues/9").unwrap();
        let mut accounts = Accounts::default();
        assert_eq!(accounts.order(&link), Err(Trouble::Hidden));
        let account = |id: &str, places: Json| {
            Account::read(&json!({"service": "sentry", "id": id, "name": id, "token": "example", "places": places})).unwrap()
        };
        accounts.connected(account("one", Json::Null));
        accounts.connected(account("two", Json::Null));
        accounts.connected(account("three", json!({"team": "eu"})));
        let version = accounts.version;
        accounts.answered(&link, version, 1, None).unwrap();
        assert_eq!(accounts.order(&link), Ok(vec![2, 1, 0]));
        accounts.answered(&link, version, 2, Some(Trouble::SignedOut)).unwrap();
        assert_eq!(accounts.order(&link), Ok(vec![1, 0]));
        accounts.connected(account("three", Json::Null));
        assert_eq!(accounts.order(&link), Ok(vec![1, 0, 2]));
        accounts.disconnected("sentry:two");
        assert_eq!(accounts.answered(&link, version, 1, None), Err(Trouble::Cancelled));
        assert_eq!(accounts.order(&link), Ok(vec![0, 1]));
        for i in 0..2 {
            accounts.answered(&link, accounts.version, i, Some(Trouble::SignedOut)).unwrap();
        }
        assert_eq!(accounts.order(&link), Err(Trouble::SignedOut));
    }
}
