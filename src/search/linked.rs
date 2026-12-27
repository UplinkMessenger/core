//! Searches the linked accounts in this core, including chats that have never been opened on screen.
use super::{SearchMessage, rules, shelf::Source, sources};
use crate::linked::{LinkedMessage, LinkedService, MediaKind, linked_messages};
use crate::running::Core;
use crate::text::units;
use crate::{calls, wire};
use std::collections::HashSet;

wire! {
    pub struct SearchLinked {
        pub place: String,
        pub network: LinkedService,
        pub chat: String,
        pub unread: u32,
        pub deep: bool,
        /// Messages deleted on this device alone.
        pub deleted: Vec<String>,
        /// The preview while there is no history.
        pub latest: Option<SearchMessage>,
    }
}

calls! {
    turn {
        /// Reads one batch from the same store as the chat, without adding its messages to any screen's feed.
        pub fn search_linked(core: &mut Core, chats: Vec<SearchLinked>, locked: &str) {
            for it in chats {
                let Some(place) = core.search.places.get(&it.place) else { continue };
                if place.network != it.network.id() {
                    continue;
                }
                let (title, group) = (place.title.clone(), place.is_group);
                let name = it.place.clone();
                let found = messages(core, it, &title, group, locked);
                if sources::hand(&mut core.search, Source::Handed, &name, found) {
                    rules::is_other(core, &name);
                }
            }
        }
    }
}

fn author(m: &LinkedMessage, network: LinkedService, group: bool, chat: &str, title: &str) -> (String, String) {
    if m.mine {
        return ("self".into(), String::new());
    }
    let from = if network == LinkedService::Telegram && m.from.starts_with('-') { "" } else { &m.from };
    let name = if network == LinkedService::Matrix && m.name.is_empty() { &m.from } else { &m.name };
    ((if from.is_empty() && !group { chat } else { from }).into(), (if name.is_empty() && !group { title } else { name }).into())
}

pub(crate) fn messages(core: &mut Core, mut it: SearchLinked, title: &str, group: bool, locked: &str) -> Vec<SearchMessage> {
    let most: usize = if it.deep { 200 } else { 30 };
    let count = most.saturating_add(it.deleted.len()).min(u32::MAX as usize);
    let history = linked_messages(core, it.network, &it.chat, count as u32);
    let deleted: HashSet<_> = it.deleted.into_iter().collect();
    let mut rows = history.into_iter().rev().filter(|m| !deleted.contains(&m.id)).take(most).peekable();
    if rows.peek().is_none() {
        it.latest.into_iter().collect()
    } else {
        rows.filter_map(|m| {
            let text = if m.cards_only && !m.cards.is_empty() {
                ""
            } else if m.locked {
                locked
            } else {
                &m.text
            };
            if units::trim(text).is_empty() && m.media.is_empty() {
                return None;
            }
            let (who, name) = author(&m, it.network, group, &it.chat, title);
            let unread = !m.mine && it.unread > 0;
            if unread {
                it.unread -= 1;
            }
            Some(SearchMessage {
                key: m.id,
                at: m.at,
                text: text.into(),
                who,
                name,
                unread,
                has_image: m.media.iter().any(|a| matches!(a.kind, MediaKind::Photo | MediaKind::Sticker)),
                files: m.media.into_iter().map(|a| a.name.unwrap_or_default()).collect(),
                is_apart: m.event || m.failed || m.sending,
                is_file: false,
            })
        })
        .collect()
    }
}
