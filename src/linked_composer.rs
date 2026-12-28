//! A merged timeline suggests a destination while the box is empty. Writing,
//! attaching or picking a particular message binds the entire draft to one
//! member and one account. Never look for the next available writer on failure.
use crate::linked::merged::{merged_address, merged_key};
use crate::open_chat::draft::DraftPlace;
use crate::text::format::{plain, web_links};
use crate::{calls, names, wire};

names! {
    pub enum LinkedDelivery { Offline, Changed, Direct, Edit, Reply, Quote }
}

wire! {
    /// The account includes the local user and, for Uplink, the recipient's
    /// stable identity. The person's address alone can be reused.
    pub struct LinkedEndpoint {
        pub person: String,
        pub address: String,
        pub place: DraftPlace,
    }
    /// Only messages visible in the open conversation are supplied. File
    /// indexes refer to their own row, never to a service-wide file number.
    pub struct LinkedSharedRow {
        pub address: String,
        pub sender: String,
        pub text: String,
        pub files: Vec<String>,
    }
    pub struct LinkedSharedItem {
        pub row: u32,
        pub file: Option<u32>,
        pub title: String,
    }
}

calls! {
    now {
        /// A deliberate reply or edit picks its source. A malformed key must
        /// never turn into a message to the currently suggested account.
        pub fn linked_draft_address(held: Option<&str>, newest: Option<&str>, source: Option<&str>) -> Option<String> {
            if let Some(key) = source {
                return merged_key(key).filter(|k| !k.id.is_empty()).map(|k| k.address);
            }
            held.or(newest).map(str::to_owned)
        }

        /// Called again at dispatch. The caller resolves only the bound
        /// member among the person's currently visible and writable chats.
        pub fn linked_delivery(
            held: LinkedEndpoint, current: Option<LinkedEndpoint>, source: Option<&str>, editing: bool, native: bool,
        ) -> LinkedDelivery {
            use LinkedDelivery::*;
            let Some(current) = current else { return Offline };
            if held != current || held.person.is_empty() {
                return Changed;
            }
            let Some(member) = merged_address(&held.address, held.place.network == "uplink") else { return Changed };
            if member.chat != held.place.chat || member.via != held.place.network {
                return Changed;
            }
            let Some(key) = source else { return if editing { Changed } else { Direct } };
            if !merged_key(key).is_some_and(|it| it.address == held.address && !it.id.is_empty()) {
                return Changed;
            }
            if editing { Edit } else if native { Reply } else { Quote }
        }

        /// Search private, already visible rows in memory. Spoiler text
        /// must not turn into a discoverable URL. No URL is visited here.
        pub fn linked_shared_items(rows: Vec<LinkedSharedRow>, address: Option<&str>, search: &str) -> Vec<LinkedSharedItem> {
            let query = search.trim().to_lowercase();
            let mut found = Vec::new();
            for (index, line) in rows.into_iter().enumerate().rev() {
                if address.is_some_and(|a| a != line.address) {
                    continue;
                }
                let row = index as u32;
                let text = plain(&line.text);
                let all = query.is_empty() || line.sender.to_lowercase().contains(&query) || text.to_lowercase().contains(&query);
                for (i, title) in line.files.into_iter().enumerate() {
                    if all || title.to_lowercase().contains(&query) {
                        found.push(LinkedSharedItem { row, file: Some(i as u32), title });
                    }
                }
                for link in web_links(&text) {
                    if all || link.address.to_lowercase().contains(&query) {
                        found.push(LinkedSharedItem { row, file: None, title: link.address });
                    }
                }
            }
            found
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn signal() -> LinkedEndpoint {
        LinkedEndpoint {
            person: "maya".into(),
            address: "signal:7".into(),
            place: DraftPlace { network: "signal".into(), account: "work".into(), epoch: 1, chat: "7".into(), target: None, destination: None },
        }
    }

    #[test]
    fn arrivals_suggest_only_for_empty_drafts() {
        let newer = Some("telegram:8");
        let held = Some("signal:7");
        assert_eq!(linked_draft_address(None, newer, None).as_deref(), newer);
        assert_eq!(linked_draft_address(held, newer, None).as_deref(), held);
        assert_eq!(linked_draft_address(newer, newer, Some("signal:7\x1e1")).as_deref(), held);
        assert!(linked_draft_address(held, newer, Some("invalid")).is_none());
    }

    #[test]
    fn replies_and_edits_are_account_and_message_bound() {
        use LinkedDelivery::*;
        let key = Some("signal:7\x1e1");
        let route = |now, source, edit, native| linked_delivery(signal(), now, source, edit, native);
        assert_eq!(route(None, key, false, true), Offline);
        assert_eq!(route(Some(signal()), None, false, false), Direct);
        assert_eq!(route(Some(signal()), key, false, true), Reply);
        assert_eq!(route(Some(signal()), key, false, false), Quote);
        assert_eq!(route(Some(signal()), key, true, false), Edit);
        assert_eq!(route(Some(signal()), None, true, true), Changed);
        assert_eq!(route(Some(signal()), Some("telegram:8\x1e1"), false, true), Changed);
        let mut other = signal();
        other.place.account = "home".into();
        assert_eq!(route(Some(other), key, true, true), Changed);
        let mut logged_back_in = signal();
        logged_back_in.place.epoch += 1;
        assert_eq!(route(Some(logged_back_in), None, false, true), Changed);
    }

    #[test]
    fn shared_items_keep_their_original_row_and_source() {
        let rows = vec![
            LinkedSharedRow { address: "signal:7".into(), sender: "Maya".into(), text: String::new(), files: vec!["Stage.pdf".into()] },
            LinkedSharedRow { address: "telegram:8".into(), sender: "Jo".into(), text: "https://example.org".into(), files: vec![] },
        ];
        let found = linked_shared_items(rows.clone(), None, "");
        assert_eq!(found.len(), 2);
        assert_eq!((found[0].row, found[0].file), (1, None));
        assert_eq!(linked_shared_items(rows.clone(), Some("signal:7"), "PDF"), found[1..]);
        assert!(linked_shared_items(rows, Some("telegram:8"), "Maya").is_empty());
    }

    #[test]
    fn hidden_words_are_not_searchable_links() {
        let row = LinkedSharedRow { address: "signal:7".into(), sender: "Maya".into(), text: "||https://example.org/hidden||".into(), files: vec![] };
        assert!(linked_shared_items(vec![row], None, "").is_empty());
    }
}
