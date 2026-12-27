//! A username conversation presented to a host that expects the phone's list.
use super::{Chat, ChatLine, ChatState, NOTES};
use crate::open_chat::words::message_line;
use crate::people::{self, NamedSince, friend};
use crate::running::Core;
use crate::text::base64;
use crate::{calls, crypto, names, wire};
use std::cmp::Reverse;
use std::collections::HashMap;

names! {
    pub enum DeliveryStep { Empty, Send, Retry, Sent, Failed }
}
wire! {
    pub struct OverlayRoute {
        pub local: bool,
        pub phone: bool,
    }
    pub struct UsernamePage {
        pub ids: Vec<i64>,
        pub next: Option<i64>,
    }
    pub struct UsernameSummary {
        pub date: i64,
        pub mine: bool,
        pub snippet: String,
        pub failed: bool,
    }
    pub struct DirectoryEntry {
        pub id: String,
        pub username: String,
        pub name: String,
        pub key: String,
        pub state: String,
        pub picture: String,
        pub at: i64,
    }
    pub struct DirectoryDevice<'a> {
        pub id: &'a str,
        pub username: &'a str,
        pub state: &'a str,
        pub at: i64,
    }
    pub struct PresentFriend {
        pub name: String,
        pub place: u32,
        pub others: Vec<String>,
    }
    pub struct DirectoryKey {
        pub id: String,
        pub username: String,
        pub state: String,
        pub key: String,
    }
    pub struct UsernamePeer {
        pub id: String,
        pub address: String,
        pub key: Vec<u8>,
    }
}

fn page(mut rows: Vec<&Chat>, offset: i64, limit: i64, pinned: bool) -> UsernamePage {
    rows.sort_by_key(|it| Reverse(it.last.as_ref().map_or(it.head.made, |r| r.at)));
    let start = usize::try_from(offset.max(0)).unwrap_or(usize::MAX).min(rows.len());
    let end = if limit <= 0 { rows.len() } else { start.saturating_add(usize::try_from(limit).unwrap_or(usize::MAX)).min(rows.len()) };
    let mut ids = rows[start..end].iter().map(|c| c.head.id).collect::<Vec<_>>();
    // Extra pins on the first page do not advance the cursor.
    if offset == 0 && pinned {
        ids.extend(rows[end..].iter().filter(|it| it.head.pinned).map(|it| it.head.id));
    }
    UsernamePage { ids, next: (end < rows.len()).then_some(end as i64) }
}

calls! {
    now {
        /// The overlay adds the username list only to the first page. A
        /// phone contact named like a username cannot own a username thread.
        pub fn username_overlay(method: &str, own: bool, address: Option<&str>, row: i64,
                                base: i64, offset: i64, texts_off: bool) -> OverlayRoute {
            let local = match method {
                "conversation" | "messages" | "people" | "markRead" | "archive" | "threadFlag"
                | "draft" | "setDraft" | "deleteThread" => own,
                "callNote" | "contact" | "e2e" | "friendSet" => address.is_some_and(|a| a.starts_with('@')),
                "deleteMessage" => row > base,
                "conversationsPage" => offset == 0,
                "conversations" | "archivedCount" | "e2eList" | "searchContacts" | "setOpenThread" => true,
                _ => false,
            };
            let phone = match method {
                "conversations" | "conversationsPage" | "archivedCount" => !texts_off,
                "e2eList" | "searchContacts" | "setOpenThread" => true,
                _ => !local,
            };
            OverlayRoute { local, phone }
        }

        pub fn username_summary(chat: ChatLine, now: i64) -> UsernameSummary {
            let last = chat.last.as_ref();
            UsernameSummary {
                date: last.map_or(chat.made, |r| r.at).min(now),
                mine: chat.address != NOTES && last.is_some_and(|r| r.out),
                snippet: last.map_or("", |r| message_line(&r.body)).into(),
                failed: last.is_some_and(|r| r.state == ChatState::Failed),
            }
        }

        pub fn username_delivery(empty: bool, sent: Option<bool>, attempt: i64, tries: i64) -> DeliveryStep {
            match sent {
                None if empty => DeliveryStep::Empty,
                None => DeliveryStep::Send,
                Some(true) => DeliveryStep::Sent,
                Some(false) if attempt < tries => DeliveryStep::Retry,
                Some(false) => DeliveryStep::Failed,
            }
        }

        pub fn username_contact(address: &str) -> Option<String> {
            address.strip_prefix('@').map(str::to_lowercase)
        }

        pub fn username_recipient(addresses: Vec<String>) -> Option<String> {
            (addresses.len() == 1).then(|| addresses.into_iter().next().unwrap())
        }

        /// Decode once using the same reader as the account. Omitted profile fields
        /// never get written back to the stored friends list by this adapter.
        pub fn username_directory_entries(kept: &str) -> Vec<DirectoryEntry> {
            friend::read_list(kept).into_iter().map(|b| DirectoryEntry {
                id: b.id, username: b.username, name: b.name, key: b.key, state: b.state,
                picture: b.picture, at: b.at,
            }).collect()
        }

        /// A request or a blocked device cannot supply another friend's display name.
        pub fn username_devices(devices: Vec<DirectoryDevice>) -> Vec<PresentFriend> {
            let mut ids = HashMap::<String,Vec<String>>::new();
            let yes = devices.iter().enumerate().filter(|(_,it)| it.state == friend::YES).collect::<Vec<_>>();
            let names = yes.iter().map(|(_,it)| {
                ids.entry(it.username.to_lowercase()).or_default().push(it.id.into());
                NamedSince { username: it.username.into(), at: it.at }
            }).collect();
            people::friends_shown(names).into_iter().map(|i| {
                let (place, it) = yes[i as usize];
                let name = it.username.to_lowercase();
                let mut others = ids.remove(&name).unwrap_or_default();
                others.retain(|id| id != it.id);
                PresentFriend { name, place: place as u32, others }
            }).collect()
        }
    }
    aside {
        /// Use the existing route implementation once per distinct verified key.
        /// Requests need a route but are not yet contacts.
        pub fn username_peers(own: &[u8], devices: Vec<DirectoryKey>) -> Vec<UsernamePeer> {
            if !crypto::key_fits(own) { return vec![]; }
            let mut keys = Vec::new();
            let mut places = HashMap::new();
            let mut rows = Vec::new();
            for it in devices {
                if !matches!(it.state.as_str(), friend::YES | friend::INVITED | friend::ASKED) { continue; }
                let Some(key) = base64::decode(&it.key) else { continue };
                if crypto::name_of(&key).as_deref() != Some(it.id.as_str()) { continue; }
                let at = *places.entry(it.id.clone()).or_insert_with(|| {
                    keys.push(key);
                    keys.len() - 1
                });
                let address = if it.state == friend::YES { format!("@{}", it.username) } else { String::new() };
                rows.push((it.id, address, at));
            }
            let routes = crypto::p256::route_keys(own, keys.iter().map(Vec::as_slice).collect());
            rows.into_iter().filter_map(|(id,address,i)| {
                Some(UsernamePeer { id, address, key: routes[i].clone()? })
            }).collect()
        }
    }
    turn {
        /// Split before removing anything. A just-deleted id must not become
        /// a request to delete a second conversation on the phone.
        pub fn username_delete(core: &mut Core, ids: Vec<i64>) -> Vec<i64> {
            let (ours, others) = ids.into_iter().partition(|id| core.chats.at(*id).is_some());
            super::chats_delete(core, ours);
            others
        }
        pub fn username_flag(core: &mut Core, name: &str, thread: i64, on: bool) {
            if matches!(name, "muted" | "pinned") && let Some(mark) = super::ChatMark::named(name) {
                super::chat_mark(core, thread, mark, on);
            }
        }

        /// Read the existing heads directly. No message bodies make a round trip to sort the list.
        pub fn username_page(core: &mut Core, archived: bool, offset: i64, limit: i64, pinned: bool) -> UsernamePage {
            let chats = &core.chats;
            let visible = chats.all.iter().filter(|it| {
                let h = &it.head;
                h.archived == archived && (it.last.is_some() || h.draft.is_some() || (chats.notes && h.address == NOTES))
            }).collect();
            page(visible, offset, limit, pinned)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn phone_and_username_rows_have_separate_owners() {
        let route = |method, offset, off| username_overlay(method, false, Some("@bee"), 81, 80, offset, off);
        assert_eq!(route("conversationsPage", 5, true), OverlayRoute { local: false, phone: false });
        assert_eq!(route("conversationsPage", 0, false), OverlayRoute { local: true, phone: true });
        assert_eq!(route("contact", 0, false), OverlayRoute { local: true, phone: false });
        assert_eq!(route("deleteMessage", 0, true), OverlayRoute { local: true, phone: false });
        assert_eq!(route("conversation", 0, false), OverlayRoute { local: false, phone: true });
    }
    #[test]
    fn requests_do_not_rename_a_friend() {
        let device = |id, state, at| DirectoryDevice { id, username: "Bee", state, at };
        let list = username_devices(vec![device("a", "yes", 1), device("b", "yes", 2), device("c", "asked", 3)]);
        assert_eq!(list.len(), 1);
        assert_eq!(list[0].place, 1);
        assert_eq!(list[0].others, ["a"]);
        assert_eq!(username_delivery(false, Some(false), 3, 4), DeliveryStep::Retry);
        assert_eq!(username_delivery(false, Some(false), 4, 4), DeliveryStep::Failed);
        assert_eq!(username_recipient(vec!["one".into(), "two".into()]), None);
    }
}
