//! Desktop requests that depend on a phone capability. The same fallback is used for
//! a missing feature and a lost connection only when callers accept the same answer.
use crate::{calls, wire};

wire! {
    pub struct PairService {
        pub method: String,
        pub timeout: u32,
        pub operation: Option<String>,
        pub disabled: bool,
        pub unsupported: Option<String>,
        pub offline: Option<String>,
        pub failed: Option<String>,
    }
}

calls! {
    now {
        pub fn pair_service(method: &str, caps: Vec<&str>) -> Option<PairService> {
            let operation = match method {
                "translate" => Some("text"),
                "translateLanguages" => Some("languages"),
                "translateModel" => Some("model"),
                _ => None,
            };
            let capability = if operation.is_some() {"translate"} else {method};
            let timeout = match capability {
                "me" => 45,
                "telegram" | "buddies" | "handover" => 40,
                "rcs" | "voice" => 15,
                "signins" | "translate" | "ownNumber" | "mmsStatus" | "blockedNumbers" | "e2eList" => 20,
                _ => return None,
            };
            let unsupported = match method {
                "ownNumber" => Some("null"),
                "mmsStatus" => Some("{}"),
                "blockedNumbers" | "e2eList" | "translateLanguages" => Some("[]"),
                "translateModel" => Some("false"),
                "translate" => Some(r#"{"state":"unavailable"}"#),
                "signins" => Some(r#"{"entries":{}}"#),
                _ => None,
            };
            let offline = match method {
                "signins" => None,
                "translate" => Some(r#"{"state":"offline"}"#),
                _ => unsupported,
            };
            let failed = match method {
                "translate" => Some(r#"{"state":"failed"}"#),
                _ if operation.is_some() => unsupported,
                _ => None,
            };
            Some(PairService {
                method:capability.into(), timeout, operation:operation.map(str::to_owned),
                disabled:!caps.contains(&capability), unsupported:unsupported.map(str::to_owned),
                offline:offline.map(str::to_owned), failed:failed.map(str::to_owned),
            })
        }
        pub fn pair_video_copy(id:i64, time:i64, ending:&str) -> String {
            let ending = ending.to_lowercase();
            let safe = if (1..=5).contains(&ending.len()) && ending.bytes().all(|c|c.is_ascii_alphanumeric()) {&ending} else {"mp4"};
            format!("{id}-{time}.{safe}")
        }
        pub fn pair_video_evict(kept: Vec<i64>) -> Vec<i64> {
            let excess = kept.len().saturating_sub(4);
            kept.into_iter().take(excess).collect()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn translation_fallbacks_and_older_phones() {
        let text = pair_service("translate", vec![]).unwrap();
        assert!(text.disabled);
        assert_eq!(text.unsupported.as_deref(), Some(r#"{"state":"unavailable"}"#));
        assert_eq!(text.offline.as_deref(), Some(r#"{"state":"offline"}"#));
        assert_eq!(text.failed.as_deref(), Some(r#"{"state":"failed"}"#));
        let languages = pair_service("translateLanguages", vec!["translate"]).unwrap();
        assert!(!languages.disabled);
        assert_eq!(languages.method, "translate");
        assert_eq!(languages.operation.as_deref(), Some("languages"));
        assert_eq!(languages.failed.as_deref(), Some("[]"));
        let signins = pair_service("signins", vec![]).unwrap();
        assert_eq!(signins.unsupported.as_deref(), Some(r#"{"entries":{}}"#));
        assert_eq!(signins.offline, None);
        assert_eq!(pair_service("me", vec!["me"]).unwrap().timeout, 45);
    }

    #[test]
    fn video_file_names_are_local() {
        assert_eq!(pair_video_copy(4, 10, "MOV"), "4-10.mov");
        assert_eq!(pair_video_copy(4, 10, "../x"), "4-10.mp4");
        assert_eq!(pair_video_evict(vec![2, 1, 4, 5, 7]), [2]);
    }
}
