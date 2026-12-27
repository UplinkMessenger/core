//! Desktop notification targets, profile boundaries and account files.
use crate::files::is_hex;
use crate::json::Json;
use crate::linked::word;
use crate::{calls, json, names, wire};
use std::collections::HashSet;

names! {
    pub enum DeskBlock { Done, Short, Over, Report, Write }

    pub enum DeskVaultRead { Stored, Retire, Missing, Locked, Migrate, Local }
}

wire! {
    pub struct DeskHttp {pub request:i64,pub read:i64}
    pub struct DeskNotification {pub words:bool,pub banners:bool}

    pub struct DeskPhoneAccount {
        pub address:String,
        pub username:String,
    }
    pub struct DeskAdoption {
        pub scalar:String,
        pub account:Option<String>,
        pub buddies:String,
        pub chats:Option<String>,
    }
    pub struct DeskTap {
        pub thread:Option<i64>,
        pub other:bool,
        pub room:Option<String>,
        pub network:Option<String>,
        pub target:Option<String>,
    }
    pub struct DeskFriendNotice {
        pub lines:Vec<String>,
        pub unread:i64,
    }
}

fn old_key(name: &str) -> bool {
    let Some(suffix) = name.strip_prefix("identity.key.").and_then(|v| v.strip_suffix(".tmp")) else { return false };
    let mut fields = suffix.split('.');
    let digits = |s: &str| !s.is_empty() && s.bytes().all(|c| c.is_ascii_digit());
    fields.next().is_some_and(digits)
        && fields.next().is_some_and(digits)
        && fields.next().is_some_and(|value| is_hex(value, 16))
        && fields.next().is_none()
}

fn thread(text: &str) -> Option<i64> {
    let number = text.trim();
    if let Ok(id) = number.parse() {
        return Some(id);
    }
    let magnitude = number.strip_prefix(['+', '-']).unwrap_or(number);
    let digits = magnitude.strip_prefix("0x").or_else(|| magnitude.strip_prefix("0X"))?;
    if !digits.bytes().all(|v| v.is_ascii_hexdigit()) {
        return None;
    }
    let n = u64::from_str_radix(digits, 16).ok()? as i64;
    Some(if number.starts_with('-') { n.wrapping_neg() } else { n })
}

calls! {
    now {
        pub fn desk_http()->DeskHttp { DeskHttp{request:20,read:60} }
        pub fn desk_validator(etag:Option<&str>)->Option<String> {
            etag.filter(|tag| tag.starts_with('"')).map(str::to_owned)
        }
        /// A missing chunk means EOF. Bounds are exclusive, for both a
        /// single response and a range ending at the last requested byte.
        pub fn desk_block(offset:i64, length:Option<i64>, limit:i64, previous:i64)->DeskBlock {
            use DeskBlock::*;
            let Some(n)=length else {return if offset==limit {Done} else {Short}};
            let Some(next)=offset.checked_add(n) else {return Over};
            if n<0 || next>limit {Over} else if next>previous {Report} else {Write}
        }
        pub fn desk_notification(preview:bool, locked:bool, island:bool, front:bool)->DeskNotification {
            DeskNotification{words:preview && !locked,banners:island && front && !locked}
        }
        pub fn desk_directory(after:bool, missing:bool,directory:bool)->bool {
            directory || (!after && missing)
        }
        pub fn desk_profile_blank(path:&str)->bool {
            crate::text::units::trim(path).is_empty()
        }
        pub fn desk_tap(key:&str) -> DeskTap {
            let room=key.strip_prefix("space:").map(str::to_owned);
            let inbox=key.strip_prefix("inbox:");
            let chat=inbox.and_then(|value|value.split_once(':'));
            DeskTap {
                thread:key.strip_prefix("chat:").and_then(thread), other:room.is_some() || inbox.is_some(), room,
                network:chat.map(|(name,_)|name.to_owned()),target:chat.map(|(_,target)|target.to_owned()),
            }
        }
        pub fn desk_thread_key(id:i64) -> String {
            format!("chat:{id}")
        }
        pub fn desk_shell_retry(attempt:u32) -> Option<u32> {
            (attempt<150).then_some(200)
        }
        pub fn desk_friend_notice(entries:Vec<String>, body:&str, unread:Option<i64>) -> DeskFriendNotice {
            let mut lines=entries;
            if lines.is_empty(){lines.push(body.to_owned())}
            DeskFriendNotice{unread:unread.unwrap_or(lines.len() as i64),lines}
        }
        pub fn desk_phone_account(text:&str) -> Option<DeskPhoneAccount> {
            let row=Json::read(text)?;
            let address=word(row.get("a"));
            (!address.is_empty()).then(||DeskPhoneAccount {address,username:word(row.get("u"))})
        }
        pub fn desk_account_record(text:&str) -> Option<String> {
            let account=desk_phone_account(text)?;
            Some(json!({"a":account.address,"u":account.username}).to_string())
        }
        pub fn desk_secret_file(name:&str) -> String {
            let safe=name.chars().filter(|c|c.is_ascii_lowercase() || c.is_ascii_digit() || *c=='_').collect::<String>();
            format!("secret-{safe}.key")
        }
        pub fn desk_identity_temp(name:&str) -> bool {
            old_key(name)
        }
        pub fn desk_adopted(id:&str,at:i64) -> String {
            json!({"id":id,"at":at}).to_string()
        }
        pub fn desk_adoption(text:&str,existing:bool) -> Option<DeskAdoption> {
            let message=Json::read(text)?;
            let scalar=message.get_str("scalar")?.to_owned();
            let account=message.get("account").filter(|item|item.map().is_some()).map(Json::to_string);
            let buddies=message.get("buddies").filter(|v|!v.is_null()).map(|v|word(Some(v))).unwrap_or_else(||"[]".into());
            let chats=message.get("chats").filter(|v|!existing && v.map().is_some()).map(Json::to_string);
            Some(DeskAdoption {scalar,account,buddies,chats})
        }
        /// A marker without a readable protected value is never equivalent to an absent secret.
        pub fn desk_vault_read(vault:bool, kept:Option<&str>, file:Option<&str>, marker:&str) -> DeskVaultRead {
            use DeskVaultRead::*;
            let marked=file.is_some_and(|s|s.trim()==marker);
            if kept.is_some(){return if !marked && kept==file {Retire} else {Stored}}
            if file.is_none(){Missing} else if marked {Locked} else if vault {Migrate} else {Local}
        }
        pub fn desk_vault_marker(markers:bool, posix:bool, mode:i64, size:i64, marker:&str) -> bool {
            markers && (!posix || crate::private_files::private_mode(mode,false).is_none()) && size==marker.len() as i64
        }
        pub fn desk_mac_cache(mac:bool,home:Option<&str>) -> Option<String> {
            home.filter(|_|mac).map(|dir|format!("{dir}/Library/Caches/Ghost Messaging"))
        }
        pub fn desk_protected(data:&str,cache:&str,state:&str,folder_sync:&str,default_data:&str,mac_cache:Option<&str>) -> Vec<String> {
            let mut seen=HashSet::new();
            [data,cache,state,folder_sync,default_data].into_iter().chain(mac_cache).filter(|p|seen.insert(*p)).map(str::to_owned).collect()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn notification_taps_and_unread_fallback() {
        assert_eq!(desk_tap(&desk_thread_key(-42)).thread, Some(-42));
        assert_eq!(desk_tap("chat: 0x2a").thread, Some(42));
        assert_eq!(desk_tap("chat:nobody").thread, None);
        let inbox = desk_tap("inbox:signal:group:17");
        assert_eq!(inbox.network.as_deref(), Some("signal"));
        assert_eq!(inbox.target.as_deref(), Some("group:17"));
        assert_eq!(desk_tap("space:123").room.as_deref(), Some("123"));
        assert_eq!(desk_shell_retry(149), Some(200));
        assert_eq!(desk_shell_retry(150), None);
        assert_eq!(desk_friend_notice(vec![], "first", None).unread, 1);
    }
    #[test]
    fn an_identity_is_scoped_to_its_own_files() {
        assert!(desk_identity_temp("identity.key.1.2.abcdef1234567890.tmp"));
        assert!(!desk_identity_temp("identity.key.1.2.abcdef1234567890.tmp.old"));
        assert!(!desk_identity_temp("secret.key.1.2.abcdef1234567890.tmp"));
        assert_eq!(desk_secret_file("../aB0_d"), "secret-a0_d.key");
        assert_eq!(desk_account_record(r#"{"u":"me","a":"address","extra":1}"#).as_deref(), Some(r#"{"a":"address","u":"me"}"#));
        assert_eq!(desk_account_record(r#"{"a":""}"#), None);
    }
    #[test]
    fn protected_values_and_markers() {
        use DeskVaultRead::*;
        let marker = "uplink-vault-v1";
        assert_eq!(desk_vault_read(true, None, Some(marker), marker), Locked);
        assert_eq!(desk_vault_read(true, Some("old"), Some("old"), marker), Retire);
        assert_eq!(desk_vault_read(true, Some("other"), Some("old"), marker), Stored);
        assert_eq!(desk_vault_read(true, None, Some("old"), marker), Migrate);
        assert_eq!(desk_vault_read(false, None, Some("old"), marker), Local);
        assert_eq!(desk_vault_read(false, None, None, marker), Missing);
    }

    #[test]
    fn desktop_host_recordings() {
        let mut rows = include_str!("../../vectors/desktop_io_v1.txt").lines();
        for tag in [None, Some(""), Some("x"), Some("W/\"1\""), Some("\"123\""), Some("\"")] {
            assert_eq!(desk_validator(tag).as_deref().unwrap_or("-"), rows.next().unwrap());
        }
        for offset in [0, 1, 8, 9, 10] {
            for n in [None, Some(0), Some(1), Some(2), Some(10)] {
                assert_eq!(format!("{:?}", desk_block(offset, n, 9, 5)), rows.next().unwrap());
            }
        }
        for i in 0..16 {
            let notice = desk_notification(i & 1 != 0, i & 2 != 0, i & 4 != 0, i & 8 != 0);
            assert_eq!(format!("{} {}", notice.words, notice.banners), rows.next().unwrap());
        }
        for after in [false, true] {
            for kind in ["missing", "file", "directory", "other"] {
                assert_eq!(desk_directory(after, kind == "missing", kind == "directory").to_string(), rows.next().unwrap());
            }
        }
        assert!(rows.next().is_none());
        assert!(desk_profile_blank(" \u{feff} "));
        assert_eq!(desk_block(i64::MAX, Some(2), i64::MAX, 0), DeskBlock::Over);
    }

}
