//! Recognising an action is purely local. Only the optional worker can join a swarm.
use crate::calls;

calls! {
    now {
        /// The install loader authenticates the review. Require its exact subject
        /// here too, and never run the helper for a dev copy or a store build.
        pub fn torrent_available(desktop: bool, store: bool, reviewed: bool, paused: bool, version: &str, digest: &str, approval: Option<&str>) -> bool {
            desktop && !store && reviewed && !paused && approval.is_some_and(|raw| {
                let Some(record) = crate::json::Json::read(raw) else {return false};
                record.get("plugin").and_then(crate::json::Json::str) == Some("torrents")
                    && record.get("version").and_then(crate::json::Json::str) == Some(version)
                    && record.get("sha256").and_then(crate::json::Json::str) == Some(digest)
            })
        }
        pub fn torrent_metadata_file(name: &str) -> bool {
            name.rsplit_once('.').is_some_and(|(base, ext)| !base.is_empty() && ext.eq_ignore_ascii_case("torrent"))
        }

        /// Offer one explicit action for a standalone v1 magnet in a message.
        /// Do not forward trackers, web seeds, titles or peer addresses to the worker.
        pub fn torrent_in_message(text: &str) -> Option<String> {
            for token in text.split_whitespace() {
                let token = token.trim_matches(['<','>','(',')','[',']',',','.']);
                let Some(query) = token.strip_prefix("magnet:?") else {continue};
                if query.len() > 8192 {continue}
                for field in query.split('&') {
                    let Some(hash) = field.strip_prefix("xt=urn:btih:") else { continue };
                    if hash.len() == 40 && hash.bytes().all(|b| b.is_ascii_hexdigit())
                        || hash.len() == 32 && hash.bytes().all(|b| b.is_ascii_alphabetic() || matches!(b,b'2'..=b'7')) {
                        return Some(format!("magnet:?xt=urn:btih:{hash}"));
                    }
                }
            }
            None
        }
    }
}

#[test]
fn message_actions_keep_only_the_hash() {
    let link = format!("magnet:?xt=urn:btih:{}", "af".repeat(20));
    assert_eq!(torrent_in_message(&format!("Download <{link}&tr=https://tracker>")), Some(link.clone()));
    assert_eq!(torrent_in_message(&format!("https://example.org/{link}")), None);
    assert_eq!(torrent_in_message("magnet:?xt=urn:btih:short"), None);
    assert!(torrent_metadata_file("Trip.TORRENT"));
    assert!(!torrent_metadata_file("Trip.torrent.exe"));
}

#[test]
fn the_worker_requires_the_installed_review_subject_and_direct_desktop_build() {
    let subject = Some(r#"{"plugin":"torrents","version":"1.0.0","sha256":"payload"}"#);
    assert!(torrent_available(true, false, true, false, "1.0.0", "payload", subject));
    for (desktop, store, reviewed, paused) in
        [(false, false, true, false), (true, true, true, false), (true, false, false, false), (true, false, true, true)]
    {
        assert!(!torrent_available(desktop, store, reviewed, paused, "1.0.0", "payload", subject));
    }
    assert!(!torrent_available(true, false, true, false, "1.0.0", "payload", None));
    assert!(!torrent_available(true, false, true, false, "1.0.1", "payload", subject));
    assert!(!torrent_available(true, false, true, false, "1.0.0", "other", subject));
}
