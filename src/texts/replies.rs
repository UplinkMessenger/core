//! Small replies from Android and older linked phones. A missing or null
//! optional field uses its historical default. A wrong type on a required
//! cast must not turn a damaged reply into a successful empty one.
use crate::json::Json;
use crate::{calls, wire};

wire! {
    pub struct SmsPermissionReply {
        pub is_default: bool,
        pub contacts: bool,
        pub notifications: bool,
        pub phone: bool,
        pub gm_installed: bool,
        pub bridge: bool,
        pub sms: bool,
        pub gm_default: bool,
        pub bubbles: Option<String>,
        pub battery: Option<bool>,
    }
    pub struct SmsAttemptReply {
        pub at: i64,
        pub ok: bool,
        pub detail: String,
    }
    pub struct SmsMmsReply {
        pub data_on: Option<bool>,
        pub carrier: Option<String>,
        pub sim: bool,
        pub allowed: Option<bool>,
        pub max_bytes: Option<i64>,
        pub last_send: Option<SmsAttemptReply>,
        pub last_download: Option<SmsAttemptReply>,
        pub waiting: i64,
    }
    pub struct SmsArrivalReply {
        pub old: Option<String>,
        pub old_label: Option<String>,
        pub old_installed: bool,
        pub old_has_rcs: bool,
        pub texts: Option<i64>,
        pub recent_texts: Option<i64>,
        pub pictures: Option<i64>,
        pub last_received: Option<i64>,
        pub samsung_chats: Option<i64>,
        pub sideloaded: bool,
        pub android: i64,
    }
    pub struct SmsUpdateReply {
        pub phase: String,
        pub current: String,
        pub available: Option<String>,
        pub progress: Option<f64>,
        pub error: Option<String>,
        pub auto: bool,
        pub can_install: bool,
        pub source: String,
        pub minimum: Option<String>,
    }
    pub struct SmsComputerReply {
        pub id: String,
        pub name: String,
        pub mode: String,
        pub relay: String,
        pub since: Option<i64>,
        pub seen: Option<i64>,
        pub via: Option<String>,
    }
    pub struct SmsPairReply {
        pub phase: String,
        pub name: String,
        pub mode: String,
        pub offered: String,
        pub relay: String,
        pub code: Option<String>,
        pub mine: bool,
        pub theirs: bool,
        pub error: Option<String>,
    }
    pub struct SmsVoiceReply {
        pub part: i64,
        pub position: i64,
        pub length: i64,
        pub playing: bool,
    }
}

fn object(reply: &str) -> Option<Json> {
    let row = Json::read(reply)?;
    row.map()?;
    Some(row)
}

fn field<T>(row: &Json, key: &str, read: impl FnOnce(&Json) -> Option<T>) -> Option<Option<T>> {
    match row.get(key) {
        None | Some(Json::Null) => Some(None),
        Some(value) => read(value).map(Some),
    }
}

fn text(row: &Json, key: &str) -> Option<Option<String>> {
    field(row, key, |value| Some(value.text()?.into_owned()))
}

fn yes(row: &Json, key: &str) -> bool {
    row.get(key).and_then(Json::bool) == Some(true)
}

fn unless_off(row: &Json, key: &str) -> bool {
    row.get(key).and_then(Json::bool) != Some(false)
}

fn attempt(row: &Json) -> Option<SmsAttemptReply> {
    Some(SmsAttemptReply { at: row.get("at")?.whole()?, ok: yes(row, "ok"), detail: text(row, "detail")?.unwrap_or_default() })
}

fn when(row: &Json, key: &str) -> Option<Option<i64>> {
    match row.get(key) {
        // Only paired computers use the numeric zero as a missing date.
        Some(v) if v.real() == Some(0.) => Some(None),
        _ => field(row, key, Json::whole),
    }
}

calls! {
    now {
        /// Bubble preferences and battery exemptions were added later and may have older types.
        pub fn sms_permission_reply(reply: &str) -> Option<SmsPermissionReply> {
            let row = object(reply)?;
            Some(SmsPermissionReply {
                is_default: yes(&row,"isDefault"), contacts: yes(&row,"contacts"),
                notifications: yes(&row,"notifications"), phone: yes(&row,"phone"),
                gm_installed: yes(&row,"gmInstalled"), bridge: yes(&row,"bridge"),
                sms: yes(&row,"sms"), gm_default: yes(&row,"gmDefault"),
                bubbles: row.get_text("bubbles"), battery: row.get("battery").and_then(Json::bool),
            })
        }
        pub fn sms_attempt_reply(reply: &str) -> Option<SmsAttemptReply> {
            attempt(&object(reply)?)
        }
        pub fn sms_mms_reply(reply: &str) -> Option<SmsMmsReply> {
            let row = object(reply)?;
            Some(SmsMmsReply {
                data_on: field(&row,"dataOn",Json::bool)?, carrier: text(&row,"carrier")?,
                sim: unless_off(&row,"sim"), allowed: field(&row,"allowed",Json::bool)?,
                max_bytes: field(&row,"maxBytes",Json::whole)?,
                last_send: field(&row,"lastSend",attempt)?, last_download: field(&row,"lastDownload",attempt)?,
                waiting: field(&row,"waiting",Json::whole)?.unwrap_or_default(),
            })
        }
        pub fn sms_arrival_reply(reply: &str) -> Option<SmsArrivalReply> {
            let row = object(reply)?;
            Some(SmsArrivalReply {
                old: text(&row,"old")?, old_label: text(&row,"oldLabel")?,
                old_installed: yes(&row,"oldInstalled"), old_has_rcs: yes(&row,"oldHasRcs"),
                texts: field(&row,"texts",Json::whole)?, recent_texts: field(&row,"recentTexts",Json::whole)?,
                pictures: field(&row,"pictures",Json::whole)?, last_received: field(&row,"lastReceived",Json::whole)?,
                samsung_chats: field(&row,"samsungChats",Json::whole)?, sideloaded: yes(&row,"sideloaded"),
                android: field(&row,"android",Json::whole)?.unwrap_or_default(),
            })
        }
        pub fn sms_update_reply(reply: &str) -> Option<SmsUpdateReply> {
            let row = object(reply)?;
            Some(SmsUpdateReply {
                phase: text(&row,"phase")?.unwrap_or_else(|| "idle".into()),
                current: text(&row,"current")?.unwrap_or_default(), available: text(&row,"available")?,
                progress: field(&row,"progress",Json::real)?, error: text(&row,"error")?,
                auto: unless_off(&row,"auto"), can_install: unless_off(&row,"canInstall"),
                source: text(&row,"source")?.unwrap_or_default(), minimum: text(&row,"required")?,
            })
        }
        pub fn sms_computer_reply(reply: &str) -> Option<SmsComputerReply> {
            let row = object(reply)?;
            Some(SmsComputerReply {
                id: text(&row,"id")?.unwrap_or_default(),
                name: text(&row,"name")?.unwrap_or_else(|| "A computer".into()),
                mode: text(&row,"mode")?.unwrap_or_else(|| "both".into()),
                relay: text(&row,"relay")?.unwrap_or_default(), since: when(&row,"since")?,
                seen: when(&row,"seen")?, via: text(&row,"via")?,
            })
        }
        pub fn sms_pair_reply(reply: &str) -> Option<SmsPairReply> {
            let row = object(reply)?;
            Some(SmsPairReply {
                phase: text(&row,"phase")?.unwrap_or_else(|| "none".into()),
                name: text(&row,"name")?.unwrap_or_default(), mode: text(&row,"mode")?.unwrap_or_else(|| "both".into()),
                offered: text(&row,"offered")?.unwrap_or_else(|| "both".into()),
                relay: text(&row,"relay")?.unwrap_or_default(), code: text(&row,"code")?,
                mine: yes(&row,"mine"), theirs: yes(&row,"theirs"), error: text(&row,"error")?,
            })
        }
        pub fn sms_voice_reply(reply: &str) -> Option<SmsVoiceReply> {
            let row = object(reply)?;
            Some(SmsVoiceReply {
                part: field(&row,"part",Json::whole)?.unwrap_or(-1),
                position: field(&row,"position",Json::whole)?.unwrap_or_default(),
                length: field(&row,"duration",Json::whole)?.unwrap_or_default(), playing: yes(&row,"playing"),
            })
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recorded_provider_maps_and_malformed_attempts() {
        let empty = sms_mms_reply("{}").unwrap();
        assert!(empty.sim && empty.data_on.is_none() && empty.waiting == 0);
        let said = r#"{"sim":false,"dataOn":false,"allowed":true,"waiting":4.8,"maxBytes":256001,"lastSend":{"at":-10,"ok":true},"lastDownload":{"at":12,"detail":"d"},"isDefault":false,"contacts":true,"battery":true,"bubbles":"on","sms":true}"#;
        let picture = sms_mms_reply(said).unwrap();
        assert_eq!(
            (picture.sim, picture.data_on, picture.allowed, picture.waiting, picture.max_bytes),
            (false, Some(false), Some(true), 4, Some(256001))
        );
        assert_eq!(picture.last_send, Some(SmsAttemptReply { at: -10, ok: true, detail: String::new() }));
        assert_eq!(picture.last_download, sms_attempt_reply(r#"{"at":12,"detail":"d"}"#));
        let p = sms_permission_reply(said).unwrap();
        assert!(p.contacts && p.sms && !p.is_default && p.battery == Some(true) && p.bubbles.as_deref() == Some("on"));
        let p = sms_permission_reply(r#"{"battery":"on","bubbles":true,"isDefault":"true"}"#).unwrap();
        assert!(!p.is_default && p.battery.is_none() && p.bubbles.is_none());
        assert!(sms_mms_reply(r#"{"lastSend":{"ok":true}}"#).is_none());
        assert!(sms_mms_reply(r#"{"waiting":"2"}"#).is_none());
    }

    #[test]
    fn old_phone_defaults_and_zero_dates() {
        let p = sms_computer_reply("{}").unwrap();
        assert_eq!((p.name.as_str(), p.mode.as_str(), p.seen), ("A computer", "both", None));
        let p = sms_computer_reply(r#"{"id":"P","name":"","mode":"","since":0,"seen":-33}"#).unwrap();
        assert_eq!((p.name.as_str(), p.mode.as_str(), p.since, p.seen), ("", "", None, Some(-33)));
        let state = sms_pair_reply("{}").unwrap();
        assert_eq!((state.phase.as_str(), state.mode.as_str(), state.offered.as_str()), ("none", "both", "both"));
        let update = sms_update_reply("{}").unwrap();
        assert!(update.auto && update.can_install && update.phase == "idle");
        let update = sms_update_reply(r#"{"auto":false,"canInstall":false,"progress":0.5,"required":"3"}"#).unwrap();
        assert!(!update.auto && !update.can_install && update.progress == Some(0.5) && update.minimum.as_deref() == Some("3"));
        let previous = sms_arrival_reply(r#"{"lastReceived":0,"oldInstalled":true,"oldHasRcs":true}"#).unwrap();
        assert!(previous.old_installed && previous.old_has_rcs && previous.last_received == Some(0));
        assert_eq!(sms_voice_reply("{}").unwrap(), SmsVoiceReply { part: -1, position: 0, length: 0, playing: false });
        assert_eq!(sms_voice_reply(r#"{"part":12,"duration":2.4}"#).unwrap().length, 2);
    }
}
