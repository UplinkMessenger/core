//! Recognising an action is purely local. Only the optional worker can join a swarm.
use crate::calls;

calls! {
    now {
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
