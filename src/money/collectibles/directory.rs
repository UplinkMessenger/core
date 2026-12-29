//! Opt-in directory for free handles such as alice#0123. The ordinary
//! username parser, key, profile and stored contacts retain their old
//! semantics until an official directory explicitly activates the switch.
use super::collectible_name;
use crate::crypto::{name_of, p256::public_point};
use crate::signed::tidy_username;
use crate::text::base64;
use crate::time::DAY;
use crate::{calls, json, wire};

const PRIORITY: i64 = 90 * DAY;
const LAST_MS: i64 = 8_640_000_000_000_000;

wire! {
    pub struct DirectoryName {
        pub base: String,
        /// Exactly four ASCII digits, retaining leading zeroes. No hash sign.
        pub suffix: Option<String>,
        /// Full canonical spelling without the leading at sign.
        pub name: String,
        pub protected: bool,
    }
    /// A self reply names only the signed-in account's own handle.
    /// A lookup includes the exact matching identity and its compressed key.
    pub struct TaggedReply {
        pub name: String,
        pub id: Option<String>,
        pub key: Option<String>,
    }
    pub struct CollectiblePriority {
        /// Eligibility for a review only. The directory arbitrates live claims and reservations.
        pub eligible: bool,
        /// Exclusive priority deadline in Unix milliseconds for a pre-activation claim.
        pub until: Option<i64>,
    }
}

calls! {
    now {
        /// A plain name or a complete free handle. Never guess or silently remove a suffix.
        pub fn directory_name(typed: &str) -> Option<DirectoryName> {
            if typed.len() > 128 {
                return None;
            }
            let name = tidy_username(typed);
            let (base, suffix) = match name.split_once('#') {
                None => (name.as_str(), None),
                Some((base, digits)) if valid_suffix(digits) => (base, Some(digits.to_owned())),
                _ => return None,
            };
            let checked = collectible_name(base).filter(|checked| checked.name == base)?;
            Some(DirectoryName { base: checked.name, suffix, name, protected: checked.protected })
        }
        /// A verified collectible binding can show the bare spelling after migration.
        /// Free names must have a server-assigned suffix. Legacy accounts keep their old spelling.
        pub fn directory_display(base: &str, suffix: Option<&str>, migrated: bool, collectible: bool) -> Option<String> {
            let checked = collectible_name(base)?;
            if !migrated {
                return (suffix.is_none() && !collectible).then_some(checked.name);
            }
            if checked.protected {
                return None;
            }
            match (collectible, suffix) {
                (true, None) => Some(checked.name),
                (false, Some(tag)) if valid_suffix(tag) => Some(format!("{}#{tag}", checked.name)),
                _ => None,
            }
        }
        /// Require canonical wire spelling, exact suffix and the correct kind of binding.
        /// Never use a bare-name result for an exact free-handle lookup, or the reverse.
        pub fn directory_match(typed: &str, returned: &str, migrated: bool, collectible: bool) -> bool {
            let Some(name) = directory_name(typed) else { return false };
            name.name == returned && directory_display(&name.base, name.suffix.as_deref(), migrated, collectible).as_deref() == Some(returned)
        }
        /// Send through the authenticated tagged directory only once it is enabled.
        /// Claim asks for a base. Lookup always identifies all four digits. Mine takes an empty string.
        pub fn directory_request(typed: &str, op: &str) -> Option<String> {
            let name = requested(typed, op)?;
            Some(json!({"dir":"tagged", "op":op, "name":name}).to_string())
        }
        /// Match a signed-in directory answer to the exact request. A bad or missing response is never a fallback.
        pub fn directory_reply(typed: &str, op: &str, reply: &str) -> Option<TaggedReply> {
            if reply.len() > 4096 { return None; }
            let expected = requested(typed, op)?;
            let said: Answer = serde_json::from_str(reply).ok()?;
            if !said.ok || said.dir != "tagged" || said.op != op { return None; }
            let found = directory_name(said.name)?;
            if found.protected || found.suffix.is_none() || found.name != said.name {
                return None;
            }
            if op == "lookup" {
                if expected != found.name { return None; }
                let key = said.key?;
                let bytes = base64::exactly::<33>(key)?;
                public_point(&bytes)?;
                let id = name_of(&bytes)?;
                if base64::encode(&bytes) != key || said.id != Some(&id) { return None; }
                return Some(TaggedReply { name: found.name, id: Some(id), key: Some(key.into()) });
            }
            if (op == "claim" && found.base != expected) || said.id.is_some() || said.key.is_some() { return None; }
            Some(TaggedReply { name: found.name, id: None, key: None })
        }
        /// The 90-day priority begins with permanent registration. Use authenticated snapshot and current
        /// ownership facts. Expiry never makes an occupied name available to another account.
        pub fn collectible_priority(started: i64, now: i64, previous_holder: bool, mine: bool, occupied_by_other: bool) -> CollectiblePriority {
            if !(1..=LAST_MS - PRIORITY).contains(&started) || !(started..=LAST_MS).contains(&now) {
                return CollectiblePriority { eligible: false, until: None };
            }
            // Public registration, including for an unclaimed base, starts only
            // after the snapshot holders' exclusive window has elapsed.
            let until = started + PRIORITY;
            let eligible = !occupied_by_other && (now >= until || (previous_holder && mine));
            CollectiblePriority { eligible, until: Some(until) }
        }
    }
}

fn valid_suffix(suffix: &str) -> bool {
    suffix.len() == 4 && suffix != "0000" && suffix.bytes().all(|digit| digit.is_ascii_digit())
}

fn requested(typed: &str, op: &str) -> Option<String> {
    if op == "mine" {
        return typed.is_empty().then(String::new);
    }
    let checked = directory_name(typed).filter(|name| !name.protected)?;
    match (op, checked.suffix) {
        ("lookup", Some(_)) | ("claim", None) => Some(checked.name),
        _ => None,
    }
}

// Strict success schema rejects duplicate fields, conflicting errors, and
// messages that ask us to substitute a different identity or key.
#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct Answer<'a> {
    dir: &'a str,
    op: &'a str,
    ok: bool,
    name: &'a str,
    id: Option<&'a str>,
    key: Option<&'a str>,
}

#[cfg(test)]
mod tests;
