//! Pairing and mirror records written by released desktops. Only the host reads
//! slots, atomically replaces the file and deletes superseded records.
use crate::json::Json;
use crate::look::desktop::{PairSlots, desk_slots};
use crate::text::base64;
use crate::{calls, json, wire};

wire! {
    pub struct PairStored {
        pub id:String,
        pub name:String,
        pub mode:String,
        pub relay:String,
        pub since:i64,
        pub host:Option<String>,
        pub port:Option<i64>,
        pub key:Vec<u8>,
        pub link:Option<Vec<u8>>,
    }
    pub struct PairReadFile {
        pub key_slot:Option<String>,
        /// No slot for an inline or absent key. An empty slot refuses a malformed
        /// linked record before any vault read can replace the missing inline key.
        pub link_slot:Option<String>,
        pub migrate:bool,
    }
    pub struct PairWriteFile {
        pub text:String,
        pub slots:PairSlots,
        pub key:Option<String>,
        pub link:Option<String>,
    }
    pub struct PairCacheInfo {
        pub items:String,
        pub limit:i64,
        pub ended:bool,
    }
}

fn yes(row: &Json, key: &str) -> bool {
    row.get(key).and_then(Json::bool) == Some(true)
}
fn number(row: &Json, key: &str) -> Option<Option<i64>> {
    match row.get(key) {
        None | Some(Json::Null) => Some(None),
        Some(value) => value.whole().map(Some),
    }
}

fn current(alternate: bool) -> PairSlots {
    desk_slots(alternate, false, false, false)
}

fn digits(s: &str) -> bool {
    !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit())
}

calls! {
    now {
        pub fn pair_accounts() -> Vec<String> {
            let slots=current(false);
            vec![slots.account,slots.link,slots.old_account,slots.old_link]
        }
        /// The protected values absent from this record, before asking the platform key store.
        pub fn pair_read_file(text:&str, vault:bool) -> Option<PairReadFile> {
            let row=Json::read(text)?;
            row.get_str("id")?;
            let key=row.maybe_str("key")?;
            let link=row.maybe_str("link")?;
            let slots=current(yes(&row,"alternate"));
            Some(PairReadFile {
                key_slot:(vault && key.is_none()).then_some(slots.account),
                link_slot:match link.as_deref() {
                    None if vault && yes(&row,"linked") => Some(slots.link),
                    Some("") if vault && yes(&row,"linked") => Some(String::new()),
                    _ => None,
                },
                migrate:vault && (key.is_some() || link.is_some()),
            })
        }
        pub fn pair_recover_file(text:&str, key:Option<&str>, link:Option<&str>) -> Option<PairStored> {
            let row=Json::read(text)?;
            let key=row.get_str("key").or(key)?;
            let link=row.get_str("link").or(link).filter(|value|!value.is_empty());
            Some(PairStored {
                id:row.get_str("id")?.to_owned(),
                name:row.maybe_str("name")?.unwrap_or_else(||"Your phone".into()),
                mode:row.maybe_str("mode")?.unwrap_or_else(||"both".into()),
                relay:row.maybe_str("relay")?.unwrap_or_default(),
                since:number(&row,"since")?.unwrap_or_default(),
                host:row.maybe_str("host")?,port:number(&row,"port")?,
                key:base64::from_link(key)?,
                link:match link {Some(s)=>Some(base64::from_link(s)?),None=>None},
            })
        }
        pub fn pair_write_file(phone:PairStored, vault:bool, previous:Option<&str>) -> PairWriteFile {
            let prior=previous.and_then(Json::read).filter(|v|vault && v.map().is_some());
            let slots=match prior {
                Some(row)=>desk_slots(true,row.get("key").is_some_and(|k|!k.is_null()),yes(&row,"linked"),yes(&row,"alternate")),
                None=>current(false),
            };
            let key=base64::encode(&phone.key);
            let link=phone.link.as_deref().map(base64::encode);
            let text=json!({"id":phone.id,"name":phone.name,"mode":phone.mode,"relay":phone.relay,
                "since":phone.since,"host":phone.host,"port":phone.port})
                .and("alternate",slots.alternate.then_some(true))
                .and("key",(!vault).then_some(key.as_str()))
                .and("linked",(vault && link.is_some()).then_some(true))
                .and("link",link.as_deref().filter(|_|!vault)).to_string();
            PairWriteFile {text,slots,key:vault.then_some(key),link:link.filter(|_|vault)}
        }
        /// A clear removes the paired mirror's files only, including its own unfinished writes.
        pub fn pair_cache_owned(name:&str) -> bool {
            let Some((stem,tail))=name.split_once(".bin") else {return false};
            if stem!="list" && !stem.strip_prefix('t').is_some_and(|n|digits(n.strip_prefix('-').unwrap_or(n))) {return false}
            tail.is_empty() || tail.strip_prefix('.').and_then(|s|s.strip_suffix(".tmp")).is_some_and(digits)
        }
        /// Already-encoded device rows. Construct the envelope off the UI thread in the cache worker.
        pub fn pair_cache_text(items:&str, limit:Option<i64>, ended:bool) -> String {
            match limit {
                None=>format!(r#"{{"v":1,"items":{items}}}"#),
                Some(limit)=>format!(r#"{{"v":1,"limit":{limit},"ended":{ended},"items":{items}}}"#),
            }
        }
        pub fn pair_cache_info(text:&str) -> Option<PairCacheInfo> {
            let record=Json::read(text)?;
            let items=record.get("items")?;
            let limit=number(&record,"limit")?.unwrap_or(items.list()?.len() as i64);
            Some(PairCacheInfo{items:items.to_string(),limit,ended:yes(&record,"ended")})
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn legacy_inline_and_protected_replacement() {
        let text = r#"{"id":"desk","key":"AQI=","link":"AwQ="}"#;
        let malformed = r#"{"id":"desk","key":"AQI=","linked":true,"link":""}"#;
        assert_eq!(pair_read_file(malformed, true).unwrap().link_slot.as_deref(), Some(""));
        assert_eq!(pair_read_file(malformed, false).unwrap().link_slot, None);
        let old = pair_recover_file(text, None, None).unwrap();
        assert_eq!(old.name, "Your phone");
        assert_eq!(old.mode, "both");
        assert!(pair_read_file(text, true).unwrap().migrate);
        let inline = pair_write_file(old.clone(), false, None);
        assert_eq!(
            inline.text,
            r#"{"id":"desk","name":"Your phone","mode":"both","relay":"","since":0,"host":null,"port":null,"key":"AQI=","link":"AwQ="}"#
        );
        let first = pair_write_file(old.clone(), true, Some(text));
        assert!(!first.slots.alternate && !first.text.contains("AQI="));
        assert_eq!(pair_recover_file(&first.text, first.key.as_deref(), first.link.as_deref()), Some(old.clone()));
        let second = pair_write_file(old, true, Some(&first.text));
        assert!(second.slots.alternate && !second.text.contains("AwQ="));
        let slots = pair_read_file(&second.text, true).unwrap();
        assert_eq!(slots.key_slot.as_deref(), Some("pairing-key-next"));
        assert_eq!(slots.link_slot.as_deref(), Some("pairing-link-next"));
    }

    #[test]
    fn cache_cleanup_is_confined_to_its_own_files() {
        for f in ["list.bin", "t-1.bin", "t77.bin.9.tmp"] {
            assert!(pair_cache_owned(f))
        }
        for f in ["photo.bin", "t.bin", "t-.bin", "t2.bin.tmp", "list.bin.1.tmp.bak"] {
            assert!(!pair_cache_owned(f))
        }
        assert_eq!(pair_cache_text("[]", Some(120), false), r#"{"v":1,"limit":120,"ended":false,"items":[]}"#);
        assert_eq!(pair_cache_info(r#"{"items":[1,2]}"#).unwrap().limit, 2);
    }
}
