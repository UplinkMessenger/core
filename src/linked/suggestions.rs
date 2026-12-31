//! Optional links between DMs with matching service handles.
use super::links::read;
use crate::{calls, wire};

wire! {
    /// A visible direct chat and its peer's username from the service.
    pub struct ChatLinkCandidate<'a> {
        pub address: &'a str,
        pub handle: &'a str,
    }
}

calls! {
    now {
        /// Suggestions are never evidence of identity. Exclude existing links so
        /// accepting one cannot accidentally merge a whole group of accounts.
        pub fn chat_link_suggestions(kept: &str, chat: &str, handle: &str, candidates: Vec<ChatLinkCandidate>) -> Vec<String> {
            let Some(name) = username(handle) else { return vec![] };
            let links = read(kept);
            if links.person_of(chat).is_some() {
                return vec![];
            }
            let network = chat.split_once(':').map(|p| p.0);
            let mut matches = vec![];
            for ChatLinkCandidate { address, handle } in candidates {
                if username(handle).is_some_and(|other| name.eq_ignore_ascii_case(other))
                    && address.split_once(':').map(|p| p.0) != network
                    && links.person_of(address).is_none()
                    && !links.dismissed(chat, address)
                    && !matches.iter().any(|seen| seen == address)
                {
                    matches.push(address.to_owned());
                }
            }
            matches
        }

        pub fn chat_link_dismissed(kept: &str, chat: &str, others: Vec<&str>, dismissed: bool, now: i64) -> String {
            let mut links = read(kept);
            links.dismiss(chat, &others, dismissed, now);
            links.text().into()
        }
    }
}

// No phone numbers, display names, fuzzy matches or Unicode lookalikes.
fn username(handle: &str) -> Option<&str> {
    let handle = handle.trim();
    let name = handle.strip_prefix('@').unwrap_or(handle);
    let valid = name.bytes().all(|b| b.is_ascii_alphanumeric() || b"._-".contains(&b));
    (valid && name.bytes().any(|b| b.is_ascii_alphabetic())).then_some(name)
}

#[cfg(test)]
mod tests {
    use super::super::links::{chat_link, chat_links_joined, chat_people};
    use super::*;

    #[test]
    fn suggests_unlinked_peers_on_other_services_only() {
        let kept = chat_link("", "signal:2", "discord:3", 1).kept;
        let candidates = || {
            [("telegram:2", "mayA"), ("signal:2", "@maya"), ("discord:4", "Maya"), ("discord:4", "@maya"), ("text:5", "maya1")]
                .map(|(address, handle)| ChatLinkCandidate { address, handle })
                .to_vec()
        };
        assert_eq!(chat_link_suggestions(&kept, "telegram:1", " @maya ", candidates()), ["discord:4"]);
        assert!(chat_link_suggestions(&kept, "signal:2", "@maya", candidates()).is_empty());
        for bad in ["@", "@@maya", "Maya Lin", "123", "+123", "mаya", ""] {
            assert!(username(bad).is_none());
        }
    }

    #[test]
    fn dismissal_and_undo_sync_in_both_directions_without_changing_links() {
        let a = "telegram:1";
        let b = "discord:dm:2";
        let dismissed = chat_link_dismissed("", a, vec![b, "signal:3"], true, 3);
        let another = chat_link("", "text:@jo", "signal:7", 4);
        let joined = chat_links_joined(&another.kept, &dismissed);
        let from_b = |kept: &str| chat_link_suggestions(kept, b, "alex", vec![ChatLinkCandidate { address: a, handle: "@alex" }]);
        assert!(from_b(&joined).is_empty());
        assert_eq!(chat_people(&joined)[0].id, another.person);
        let undo = chat_link_dismissed(&joined, a, vec![b], false, 5);
        assert_eq!(from_b(&chat_links_joined(&undo, &dismissed)), [a]);
        assert!(read(&undo).dismissed(a, "signal:3"));
    }
}
