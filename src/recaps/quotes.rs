//! The durable format of a followed quote and the live facts needed before it can be named.
#![expect(clippy::too_many_arguments, reason = "topic_linked_message and topic_space_visible receive named values from separate network and space adapters")]
use super::topics::{Place, Ref, Said, Topic, Topics, may_be_in};
use crate::json::Json;
use crate::{calls, wire};
use std::collections::{HashMap, HashSet};

wire! {
    pub struct TopicCorrection {
        pub earlier: String,
        pub later: String,
    }
    pub struct TopicDetails {
        pub name: String,
        pub refs: Vec<Ref>,
        pub change: Option<TopicCorrection>,
        pub suggest: bool,
        pub dismissed: Vec<String>,
    }
    pub struct TopicSaved {
        pub readable: bool,
        pub topics: Vec<TopicDetails>,
    }
    pub struct TopicImport {
        pub name: String,
        pub refs: Vec<Ref>,
    }
    pub struct TopicPreference {
        pub name: String,
        pub suggest: bool,
    }
    pub struct TopicOwner {
        pub key: String,
        pub digest: String,
    }
    pub struct TopicMessage<'a> {
        pub chat: &'a str,
        pub message: &'a str,
        pub at: i64,
        pub sender: &'a str,
        pub mine: bool,
        pub words: &'a str,
        pub edited: bool,
    }
    pub struct TopicThread {
        pub chat: String,
        pub id: i64,
        pub messages: Vec<String>,
    }
    pub struct TopicLocation {
        pub network: String,
        pub chat: String,
    }
    pub struct TopicLookups {
        pub texts: Vec<TopicThread>,
        pub chats: Vec<TopicLocation>,
    }
}

impl From<Topic> for TopicDetails {
    fn from(it: Topic) -> Self {
        Self {
            name: it.name, refs: it.refs, change: it.change.map(|(earlier, later)| TopicCorrection { earlier, later }),
            suggest: it.suggests, dismissed: it.dismissed,
        }
    }
}

impl From<TopicDetails> for Topic {
    fn from(it: TopicDetails) -> Self {
        Self {
            name: it.name, refs: it.refs, change: it.change.map(|c| (c.earlier, c.later)),
            suggests: it.suggest, dismissed: it.dismissed,
        }
    }
}

impl TopicMessage<'_> {
    fn said(&self) -> Said<'_> {
        Said { chat: self.chat, id: self.message, at: self.at, from: self.sender, mine: self.mine,
            words: self.words, edited: self.edited.into() }
    }
}

calls! {
    now {
        pub fn topic_can_draft(mine: bool, direct: bool, workspace: Option<bool>) -> bool {
            mine && direct && workspace.unwrap_or(true)
        }
        pub fn topic_destination_refs(raw: &str, name: &str, change: TopicCorrection, to: Ref) -> Option<Vec<Ref>> {
            let topics = Topics::read(raw)?;
            let topic = topics.named(name)?;
            let (earlier, later) = topic.change.as_ref()?;
            if *earlier != change.earlier || *later != change.later {
                return None;
            }
            let versions = topic.refs.iter().filter(|r| r.version == *earlier || r.version == *later);
            Some(std::iter::once(to).chain(versions.cloned()).collect())
        }

        pub fn topic_owner(id: Option<&str>, address: Option<&str>, locked: bool) -> Option<TopicOwner> {
            let id = id.filter(|it| !it.is_empty() && !locked)?;
            let key = Topics::key(id, address);
            Some(TopicOwner { digest: key["local_topics_v1_".len()..].into(), key })
        }

        pub fn topic_saved(raw: &str) -> TopicSaved {
            let topics: Vec<_> = Topics::read(raw).unwrap_or_default().0.into_iter().map(TopicDetails::from).collect();
            TopicSaved { readable: raw == "[]" || !topics.is_empty(), topics }
        }

        pub fn topic_write_details(topic: TopicDetails) -> String {
            Topic::from(topic).written().to_string()
        }

        pub fn topic_read_ref(raw: &str) -> Option<Ref> {
            Ref::read(&Json::read(raw)?)
        }

        pub fn topic_write_ref(source: Ref) -> String {
            source.written().to_string()
        }

        /// The account adapter resolves tombstones. Import in its order, keeping local-only quotes.
        pub fn topic_take(raw: &str, more: Vec<TopicImport>, choices: Vec<TopicPreference>, removed: Vec<TopicImport>) -> Option<String> {
            let mut topics = Topics::read(raw).unwrap_or_default();
            let before = topics.written();
            let mut gone = HashSet::new();
            for group in removed {
                for it in group.refs { gone.insert((group.name.clone(), it.id)); }
            }
            let choices: HashMap<_, _> = choices.into_iter().map(|it| (it.name, it.suggest)).collect();
            topics.join(more.into_iter().map(|it| (it.name, it.refs)).collect(), &|name| choices.get(name).copied(),
                &|name, it| gone.contains(&(name.to_owned(), it.id.clone())));
            let after = topics.written();
            (after != before).then_some(after)
        }

        pub fn topic_text_limit() -> u32 { 1500 }

        pub fn topic_eligible_text(kind: &str, notice: bool, missing: bool, state: &str, outgoing: bool, blocked: bool, words: &str) -> bool {
            kind != "pending" && !notice && !missing
                && !matches!(state, "failed" | "waiting" | "sending" | "pending" | "queued" | "pending_download" | "downloading")
                && (outgoing || !blocked) && may_be_in(words)
        }

        pub fn topic_conversation(archived: bool, ignored: bool, snoozed: bool) -> bool {
            !archived && !ignored && !snoozed
        }

        pub fn topic_direct(group: bool, people: u32, username: bool) -> bool {
            !group && people == 1 && username
        }

        pub fn topic_text_ref(message: TopicMessage, group: bool, group_id: Option<&str>, people: Vec<&str>, friend: Option<&str>, contested: bool) -> Option<Ref> {
            if contested { return None; }
            let people = if group { Vec::new() } else { people };
            Some(Ref::of(Place::Text { group: group_id, people, friend }, &message.said()))
        }

        pub fn topic_linked_message(merged: bool, ready: bool, event: bool, id: &str, threaded: bool, state: &str,
            words: &str, mine: bool, sender: &str, blocked: bool) -> bool {
            !merged && ready && !event && !id.is_empty() && !threaded && !matches!(state, "sending" | "failed")
                && may_be_in(words) && (mine || sender.is_empty() || !blocked)
        }

        pub fn topic_linked_chat(service: bool, muted: bool, blocked: bool, scam: bool) -> bool {
            !(service || muted || blocked || scam)
        }

        pub fn topic_linked_ref(message: TopicMessage, network: &str, account: Option<&str>, versions: u32, permitted: bool) -> Option<Ref> {
            let account = account.filter(|it| !it.is_empty() && permitted)?;
            Some(Ref::of(Place::Linked { network, account, versions: versions as usize }, &message.said()))
        }

        pub fn topic_space_visible(signed_in: bool, archived: bool, snoozed: bool, excluded: bool, outside: bool,
            circle: bool, present: bool, removed: bool, kicked: bool, admins: bool, admin: bool, paid: bool, broken: bool) -> bool {
            signed_in && !(archived || snoozed || excluded || outside)
                && (!circle || (present && !removed && !kicked && (!admins || admin) && !paid && !broken))
        }

        pub fn topic_space_message(hangout: bool, editable: bool, words: &str, blocked: bool, excluded: bool) -> bool {
            hangout && editable && !blocked && !excluded && may_be_in(words)
        }

        pub fn topic_space_ref(room: &str, chat: &str, message: &str, at: i64, sender: &str, words: &str, edited: Option<i64>) -> Ref {
            Ref::of(Place::Space { room }, &Said { chat, id: message, at, from: sender, mine: false, words, edited: edited.into() })
        }

        pub fn topic_transcript(seed: &str, people: bool, blocked: bool, exists: bool) -> bool {
            !seed.is_empty() && people && !blocked && exists
        }

        pub fn topic_call_ref(room: &str, recording: &str, start: i64, end: i64, at: i64, speaker: &str, words: &str) -> Option<Ref> {
            if !may_be_in(words) { return None; }
            let range = format!("{start}:{end}");
            Some(Ref::of(Place::Call { room }, &Said { chat: recording, id: &range, at, from: speaker, mine: false, words, edited: Json::Null }))
        }

        /// Text lookups are grouped by thread before linked sources are checked.
        pub fn topic_lookups(refs: Vec<Ref>) -> TopicLookups {
            let mut texts = Vec::<TopicThread>::new();
            let mut chats = Vec::new();
            let mut seen = HashSet::new();
            for it in refs {
                if it.provider == "text" && let Ok(id) = it.chat.trim().parse::<i64>() {
                    if let Some(thread) = texts.iter_mut().find(|t| t.chat == it.chat) {
                        if !thread.messages.contains(&it.message) { thread.messages.push(it.message); }
                    } else {
                        texts.push(TopicThread { chat: it.chat.clone(), id, messages: vec![it.message] });
                    }
                }
                if seen.insert((it.provider.clone(), it.chat.clone())) {
                    chats.push(TopicLocation { network: it.provider, chat: it.chat });
                }
            }
            TopicLookups { texts, chats }
        }
    }
}

#[cfg(test)]
mod destination_examples {
    use super::*;
    #[test]
    fn draft_requires_live_approval() {
        assert!(topic_can_draft(true, true, None));
        assert!(!topic_can_draft(true, true, Some(false)));
        assert!(!topic_can_draft(false, true, Some(true)));
        assert!(!topic_can_draft(true, false, None));
    }
}
