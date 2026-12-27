//! History for the palette, from accounts in this core and those on the device. Reading a preview never opens a chat.
use super::{SearchMessage, SearchPerson, rules, shelf::Source, sources};
use crate::linked::{LinkedMessage, LinkedService, MediaKind, linked_messages};
use crate::running::Core;
use crate::text::units;
use crate::{calls, wire};
use std::collections::HashSet;

wire! {
    pub struct SearchPhoneRow {
        pub key: String,
        pub at: i64,
        pub address: String,
        pub outgoing: bool,
        pub read: bool,
        pub text: String,
        pub files: Vec<String>,
        pub has_image: bool,
        pub notice: bool,
        pub missing: bool,
    }
    pub struct SearchHandoff {
        pub read: bool,
        pub clear: bool,
    }
    pub struct SearchScan {
        pub deep: bool,
        pub newest: u32,
    }
    pub struct SearchInbox {
        pub id: String,
        pub title: String,
        pub group: bool,
        pub unread: i64,
        pub at: i64,
        pub snippet: String,
        pub mine: bool,
    }
    pub struct SearchInboxFile {
        pub kind: String,
        pub name: String,
    }
    pub struct SearchInboxRow {
        pub key: String,
        pub at: i64,
        pub text: String,
        pub sender: String,
        pub name: String,
        pub mine: bool,
        pub event: bool,
        pub state: String,
        pub media: Vec<SearchInboxFile>,
    }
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

fn most(deep: bool) -> usize {
    if deep { 200 } else { 30 }
}

fn sender(mine: bool, group: bool, chat: &str, title: &str, from: &str, name: &str) -> (String, String) {
    if mine {
        return ("self".into(), String::new());
    }
    ((if from.is_empty() && !group { chat } else { from }).into(), (if name.is_empty() && !group { title } else { name }).into())
}

fn preview(key: &str, at: i64, text: String, who: String, name: String, unread: bool) -> Option<SearchMessage> {
    (!units::trim(&text).is_empty()).then(|| SearchMessage {
        key: key.into(),
        at,
        text,
        who,
        name,
        unread,
        files: vec![],
        has_image: false,
        is_apart: false,
        is_file: false,
    })
}

fn display(text: String, files: &[String], file: &str) -> Option<String> {
    if !units::trim(&text).is_empty() {
        return Some(text);
    }
    if files.is_empty() {
        return None;
    }
    let names = files.join(" ");
    let names = units::trim(&names);
    Some(if names.is_empty() { file.into() } else { names.into() })
}

fn inbox(chat: SearchInbox, rows: Vec<SearchInboxRow>, deep: bool, file: &str) -> Vec<SearchMessage> {
    let author = |mine, from: &str, name: &str| sender(mine, chat.group, &chat.id, &chat.title, from, name);
    if rows.is_empty() {
        let (who, name) = author(chat.mine, "", "");
        return preview("latest", chat.at, chat.snippet, who, name, chat.unread > 0).into_iter().collect();
    }
    let mut left = chat.unread;
    // The cap applies before blank rows are skipped. Only incoming rows that will be shown spend an unread slot.
    rows.into_iter()
        .rev()
        .take(most(deep))
        .filter_map(|m| {
            let has_image = m.media.iter().any(|a| matches!(a.kind.as_str(), "photo" | "sticker"));
            let files: Vec<_> = m.media.into_iter().map(|a| a.name).collect();
            let text = display(m.text, &files, file)?;
            let (who, name) = author(m.mine, &m.sender, &m.name);
            let unread = !m.mine && left > 0;
            if unread {
                left -= 1;
            }
            Some(SearchMessage {
                key: m.key,
                at: m.at,
                text,
                who,
                name,
                unread,
                files,
                has_image,
                is_apart: m.event || matches!(m.state.as_str(), "failed" | "sending"),
                is_file: false,
            })
        })
        .collect()
}

calls! {
    now {
        /// A scoped chat gets the full history limit even in a shallow search.
        pub fn palette_scan(deep: bool, scope: Option<&str>, place: &str) -> SearchScan {
            let deep = deep || scope == Some(place);
            SearchScan { deep, newest: most(deep) as u32 }
        }
        /// Milliseconds to yield to the UI, or zero if this batch can grow.
        pub fn palette_pause(linked: u32, micros: i64) -> u32 {
            if linked < 12 && micros < 2600 { 0 } else { 4 }
        }
        /// Empty rows retract earlier results. Never send an initial empty set or reread the same revision.
        pub fn palette_hand(previous: bool, same: bool) -> SearchHandoff {
            SearchHandoff { read: !same, clear: previous && !same }
        }
        /// Bound the data crossing the device boundary, including chats with years of messages.
        pub fn palette_history_start(count: u32, deep: bool) -> u32 {
            count.saturating_sub(most(deep) as u32)
        }
        /// Histories from device providers arrive oldest first, unlike the order used by the search index.
        pub fn palette_history(chat: SearchInbox, rows: Vec<SearchInboxRow>, deep: bool, file: &str) -> Vec<SearchMessage> {
            inbox(chat, rows, deep, file)
        }
        pub fn palette_texts(group: bool, people: Vec<SearchPerson>, rows: Vec<SearchPhoneRow>, file: &str) -> Vec<SearchMessage> {
            rows.into_iter().filter_map(|m| {
                let text = display(m.text, &m.files, file)?;
                let person = if group { people.iter().find(|p| p.address == m.address) } else { people.first() };
                let (who, name) = if m.outgoing {
                    ("self".into(), String::new())
                } else if let Some(p) = person {
                    (p.address.clone(), p.name.clone())
                } else {
                    (m.address.clone(), m.address)
                };
                Some(SearchMessage {
                    key: m.key, at: m.at, who, name, text, files: m.files, has_image: m.has_image,
                    unread: !m.read && !m.outgoing, is_apart: m.notice || m.missing, is_file: false,
                })
            }).collect()
        }
        pub fn palette_snippets(at: i64, text: Option<String>, draft: Option<String>, unread: bool, group: bool, person: Option<SearchPerson>) -> Vec<SearchMessage> {
            let (who, name) = person.filter(|_| unread && !group).map(|p| (p.address, p.name)).unwrap_or_default();
            let latest = text.and_then(|text| preview("latest", at, text, who, name, unread));
            let draft = draft.and_then(|text| preview("draft", at, text, String::new(), String::new(), false));
            latest.into_iter().chain(draft).collect()
        }
    }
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
    let from = if network == LinkedService::Telegram && m.from.starts_with('-') { "" } else { &m.from };
    let name = if network == LinkedService::Matrix && m.name.is_empty() { &m.from } else { &m.name };
    sender(m.mine, group, chat, title, from, name)
}

pub(crate) fn messages(core: &mut Core, mut it: SearchLinked, title: &str, group: bool, locked: &str) -> Vec<SearchMessage> {
    let most = most(it.deep);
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

#[cfg(test)]
mod history_tests {
    use super::*;
    use crate::json::Json;

    fn recorded() -> Json {
        Json::read(include_str!("../../vectors/search_history_v1.json")).unwrap()
    }

    fn shown(m: &SearchMessage) -> Json {
        Json::List(vec![
            m.key.clone().into(),
            m.at.into(),
            m.who.clone().into(),
            m.name.clone().into(),
            m.text.clone().into(),
            m.files.clone().into(),
            m.has_image.into(),
            m.unread.into(),
            m.is_apart.into(),
            m.is_file.into(),
        ])
    }

    #[test]
    fn scan_and_replacement_boundaries() {
        let data = recorded();
        let limits = data.get("limits").unwrap().list().unwrap();
        for deep in [false, true] {
            let plan = palette_scan(deep, Some("another"), "here");
            assert_eq!(i64::from(plan.newest), limits[usize::from(deep)].int().unwrap());
            assert!(palette_scan(deep, Some("here"), "here").deep);
        }
        for test in data.get("pause").unwrap().list().unwrap() {
            let [n, elapsed, want] = test.list().unwrap() else { panic!() };
            assert_eq!(i64::from(palette_pause(n.int().unwrap() as u32, elapsed.int().unwrap())), want.int().unwrap());
        }
        for test in data.get("handoff").unwrap().list().unwrap() {
            let [previous, empty, want] = test.list().unwrap() else { panic!() };
            let plan = palette_hand(previous.bool().unwrap(), false);
            assert_eq!(plan.read && (!empty.bool().unwrap() || plan.clear), want.bool().unwrap());
        }
        assert!(!palette_hand(true, true).read);
    }

    fn message(i: i64) -> SearchInboxRow {
        let media = if i % 8 == 0 {
            vec![SearchInboxFile { kind: "photo".into(), name: String::new() }]
        } else if i % 16 == 4 {
            vec![SearchInboxFile { kind: "sticker".into(), name: "Leaf.png".into() }]
        } else {
            vec![]
        };
        SearchInboxRow {
            key: format!("m{i}"),
            at: i,
            sender: if i % 2 == 0 { "" } else { "p" }.into(),
            name: if i % 3 == 0 { "Maya" } else { "" }.into(),
            text: if i % 4 == 0 { "  ".into() } else { format!("text {i}") },
            mine: i % 6 == 1,
            state: if i % 5 == 0 {
                "sending"
            } else if i % 7 == 0 {
                "failed"
            } else {
                "sent"
            }
            .into(),
            event: i % 11 == 0,
            media,
        }
    }

    #[test]
    fn inbox_order_sender_fallbacks_and_unread_match_dart() {
        let data = recorded();
        for test in data.get("history").unwrap().list().unwrap() {
            let [size, group, mine, deep, count, first, last] = test.list().unwrap() else { panic!() };
            let deep = deep.bool().unwrap();
            let chat = SearchInbox {
                id: "room".into(),
                title: "Dinner".into(),
                group: group.bool().unwrap(),
                unread: 2,
                at: 1000,
                snippet: if deep { "  " } else { "check" }.into(),
                mine: mine.bool().unwrap(),
            };
            let size = size.int().unwrap();
            let start = i64::from(palette_history_start(size as u32, deep));
            let rows = palette_history(chat.clone(), (start..size).map(message).collect(), deep, "File");
            assert_eq!(rows, palette_history(chat, (0..size).map(message).collect(), deep, "File"));
            assert_eq!(rows.len() as i64, count.int().unwrap());
            assert_eq!(Json::List(rows.iter().take(8).map(shown).collect()), *first);
            assert_eq!(rows.last().map(|m| m.key.as_str()), last.str());
        }
    }

    #[test]
    fn phone_history_and_drafts_match_dart() {
        let data = recorded();
        let jo = SearchPerson { address: "123".into(), name: "Jo".into() };
        for test in data.get("phone").unwrap().list().unwrap() {
            let [unread, group, text, draft, want] = test.list().unwrap() else { panic!() };
            let rows = palette_snippets(
                1000,
                text.str().map(Into::into),
                draft.str().map(Into::into),
                unread.bool().unwrap(),
                group.bool().unwrap(),
                Some(jo.clone()),
            );
            assert_eq!(Json::List(rows.iter().map(shown).collect()), *want);
        }
        for test in data.get("texts").unwrap().list().unwrap() {
            let [group, outgoing, address, want] = test.list().unwrap() else { panic!() };
            let people = vec![jo.clone(), SearchPerson { address: "789".into(), name: "Mo".into() }];
            let m = SearchPhoneRow {
                key: "m".into(),
                address: address.str().unwrap().into(),
                at: 1000,
                text: " ".into(),
                files: vec![" one ".into(), "two".into()],
                has_image: true,
                outgoing: outgoing.bool().unwrap(),
                read: false,
                notice: false,
                missing: true,
            };
            let rows = palette_texts(group.bool().unwrap(), people, vec![m], "File");
            assert_eq!(shown(&rows[0]), *want);
        }
    }
}
