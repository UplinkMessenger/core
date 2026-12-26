//! The lists Uplink itself keeps of a network's chats: archived, deleted, blocked, pinned, and the messages deleted in
//! one chat. Each is one text among the app's choices, which the person's other devices read too, so its form and its
//! name stay as they are.
use super::said;
use super::shown::{LinkedChat, LinkedMessage};
use crate::json::{Json, Map};
use std::collections::HashSet;

/// What stands between the things in a list.
const GAP: char = '\u{1f}';

/// What a list is kept under. `what` is "archived", "deleted", "blocked", "pinned", or "deleted_msg_" and a chat.
pub fn list_key(network: &str, what: &str) -> String {
    format!("inbox_{network}_{what}")
}

/// What is in a list, in the order it was put there.
pub fn listed(kept: &str) -> Vec<&str> {
    let mut seen = HashSet::new();
    kept.split(GAP).filter(|it| !it.is_empty() && seen.insert(*it)).collect()
}

/// The list with one thing in it, or without it.
pub fn list_with(kept: &str, item: &str, is_in: bool) -> String {
    let mut all = listed(kept);
    if !is_in {
        all.retain(|it| *it != item);
    } else if !item.is_empty() && !item.contains(GAP) && !all.contains(&item) {
        all.push(item);
    }
    joined(&all)
}

fn joined(all: &[impl AsRef<str>]) -> String {
    all.iter().map(AsRef::as_ref).collect::<Vec<_>>().join("\u{1f}")
}

/// The rows of the list without the chats in these lists, and without those the Human check holds back.
pub fn shown_chats(mut rows: Vec<LinkedChat>, lists: &[&str], is_held: impl Fn(&str) -> bool) -> Vec<LinkedChat> {
    let gone: HashSet<_> = lists.iter().flat_map(|kept| listed(kept)).collect();
    rows.retain(|it| !gone.contains(it.id.as_str()) && !is_held(&it.id));
    rows
}

/// A chat's messages without those that were deleted here.
pub fn shown_messages(mut all: Vec<LinkedMessage>, deleted: &str) -> Vec<LinkedMessage> {
    let gone: HashSet<_> = listed(deleted).into_iter().collect();
    all.retain(|it| !gone.contains(it.id.as_str()));
    all
}

/// Who is blocked, by the chat with them. It is kept in three texts: who (the list "blocked"), what they are called
/// ("blocked_names"), and whom the network itself was seen to have blocked ("blocked_seen", this device's own).
pub struct Blocked {
    who: Vec<String>,
    names: Map,
    seen: Vec<String>,
}

impl Blocked {
    pub fn read(who: &str, names: &str, seen: &str) -> Self {
        let all = |kept| listed(kept).into_iter().map(Into::into).collect();
        let names = if let Some(Json::Map(names)) = Json::read(names) { names.0 } else { Vec::new() };
        let names = names.into_iter().map(|(chat, name)| (chat, said(&name).into())).collect();
        Self { who: all(who), names: Map(names), seen: all(seen) }
    }
    /// The three texts again.
    pub fn texts(&self) -> [String; 3] {
        [joined(&self.who), Json::Map(self.names.clone()).to_string(), joined(&self.seen)]
    }

    pub fn has(&self, chat: &str) -> bool {
        self.who.iter().any(|it| it == chat)
    }
    pub fn block(&mut self, chat: &str, name: &str) {
        if chat.is_empty() || chat.contains(GAP) {
            return;
        }
        if !name.is_empty() {
            self.names.set(chat, name);
        }
        if !self.has(chat) {
            self.who.push(chat.into());
        }
    }
    pub fn unblock(&mut self, chat: &str) {
        self.names.remove(chat);
        self.who.retain(|it| it != chat);
    }

    /// Whom the network has blocked now, and whether that is everyone. Who isn't among them is unblocked only where this
    /// device saw the network have them before: one that has just signed in may be told of nobody yet, and the list is
    /// the person's on all their devices.
    pub fn take(&mut self, there: &[(String, String)], is_whole: bool) {
        if is_whole {
            let still: HashSet<_> = there.iter().map(|it| &it.0).collect();
            let gone: Vec<_> = self.who.iter().filter(|it| !still.contains(it) && self.seen.contains(it)).cloned().collect();
            gone.iter().for_each(|it| self.unblock(it));
            self.seen.clear();
        }
        for (chat, name) in there {
            self.block(chat, name);
            if !self.seen.contains(chat) {
                self.seen.push(chat.clone());
            }
        }
    }

    /// Everyone who is blocked, with what they are called, by name.
    pub fn people(&self) -> Vec<(String, String)> {
        let name = |chat: &String| self.names.get(chat).map_or(chat.clone(), said);
        let mut all: Vec<_> = self.who.iter().map(|chat| (chat.clone(), name(chat))).collect();
        all.sort_by_key(|it| it.1.to_lowercase());
        all
    }
}
