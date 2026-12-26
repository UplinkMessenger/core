//! Importing the old Notes to self conversation and keeping saves that have not reached another device.
#![allow(dead_code)] // until the app asks it
use crate::crypto::sha256;
use crate::files::hex;
use crate::json::{Json, Map};
use crate::text::{is_gap, units};
use crate::time::SECOND;
use std::collections::VecDeque;

fn paragraphs<'a>(messages: impl Iterator<Item = &'a str>) -> String {
    let mut out = String::new();
    for body in messages {
        let text = units::trim(body);
        if text.is_empty() {
            continue;
        }
        if !out.is_empty() {
            out.push_str("\n\n");
        }
        let file = units::trim_start(body).starts_with("📎 ");
        out.push_str(if file { text.split_once('\n').map_or(text, |(first, _)| first) } else { text });
    }
    out
}

enum Fold {
    Start { id: String, text: String },
    Append(String),
    Keep,
}

#[derive(Default)]
struct Note {
    history: Json,
    folded: Option<i64>,
    waiting: VecDeque<(u64, Json)>,
    next: u64,
    sending: Option<u64>,
    failed: u32,
    later: Option<i64>,
}

impl Note {
    fn open(raw: &str) -> Self {
        let kept = Json::read(raw).unwrap_or_default();
        let mut note = Self { folded: kept.get("folded").and_then(Json::int), ..Self::default() };
        if let Some(waiting) = kept.get("untold").and_then(Json::list) {
            for body in waiting.iter().filter(|item| item.map().is_some()) {
                note.next += 1;
                note.waiting.push_back((note.next, body.clone()));
            }
        }
        note.history = kept.get("history").cloned().unwrap_or(kept);
        note
    }

    fn save(&self) -> String {
        let mut out = Map::default();
        out.set("history", self.history.clone());
        if let Some(at) = self.folded {
            out.set("folded", at);
        }
        if !self.waiting.is_empty() {
            out.set("untold", self.waiting.iter().map(|(_, body)| body.clone()).collect::<Vec<_>>());
        }
        Json::Map(out).to_string()
    }

    /// A note already on another device has already seen the first import.
    fn fold(&mut self, current: Option<&str>, messages: &[(i64, &str)]) -> Fold {
        let since = self.folded;
        self.folded = Some(messages.iter().fold(since.unwrap_or(0), |at, (when, _)| at.max(*when)));
        let Some(current) = current else {
            let text = paragraphs(messages.iter().map(|&(_, body)| body));
            if text.is_empty() {
                return Fold::Keep;
            }
            let id = format!("f{}", &hex(&sha256(text.as_bytes()))[..24]);
            return Fold::Start { id, text };
        };
        let Some(since) = since else { return Fold::Keep };
        let extra = paragraphs(messages.iter().filter(|(at, _)| *at > since).map(|&(_, body)| body));
        if extra.is_empty() {
            Fold::Keep
        } else if units::trim(current).is_empty() {
            Fold::Append(extra)
        } else {
            Fold::Append(format!("{}\n\n{extra}", current.trim_end_matches(is_gap)))
        }
    }

    fn enqueue(&mut self, body: Json) {
        self.next = self.next.wrapping_add(1);
        self.waiting.push_back((self.next, body));
        if self.waiting.len() > 60 {
            self.waiting.pop_front();
        }
    }

    fn send(&mut self) -> Option<(u64, &Json)> {
        if self.sending.is_some() {
            return None;
        }
        let (id, body) = self.waiting.front()?;
        self.sending = Some(*id);
        self.later = None;
        Some((*id, body))
    }

    /// The oldest change may have fallen out of the queue before the answer came.
    fn sent(&mut self, id: u64, went: bool, now: i64) {
        if self.sending != Some(id) {
            return;
        }
        self.sending = None;
        if went {
            self.failed = 0;
            if self.waiting.front().is_some_and(|(first, _)| *first == id) {
                self.waiting.pop_front();
            }
        } else {
            self.later = Some(now.saturating_add(30 * SECOND * (1 << self.failed.min(4))));
            self.failed = self.failed.saturating_add(1);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::json;

    #[test]
    fn migration_folds_new_messages_once() {
        let cases = Json::read(include_str!("../vectors/small_v1.json")).unwrap();
        for row in cases.get("paragraphs").unwrap().list().unwrap() {
            let r = row.list().unwrap();
            let words = paragraphs(r[0].list().unwrap().iter().map(|m| m.str().unwrap()));
            assert_eq!(words, r[1].str().unwrap());
        }
        let mut note = Note::default();
        let Fold::Start { id, text } = note.fold(None, &[(30, "abc")]) else { panic!() };
        assert_eq!(text, "abc");
        assert_eq!(id, "fba7816bf8f01cfea414140de");
        let mut other = Note::open("{}");
        assert!(matches!(other.fold(Some("abc"), &[(30, "abc")]), Fold::Keep));
        let Fold::Append(text) = other.fold(Some("abc  "), &[(30, "abc"), (31, "d")]) else { panic!() };
        assert_eq!(text, "abc\n\nd");
        assert!(matches!(other.fold(Some(&text), &[(31, "d")]), Fold::Keep));
    }

    #[test]
    fn old_history_and_queued_saves_round_trip() {
        let mut note = Note::open(r#"{"head":"one"}"#);
        note.enqueue(json!({"id": 0}));
        assert_eq!(note.save(), r#"{"history":{"head":"one"},"untold":[{"id":0}]}"#);
        let mut note = Note::open(&note.save());
        let (id, _) = note.send().unwrap();
        for i in 1..=60_i64 {
            note.enqueue(json!({"id": i}));
        }
        assert!(note.send().is_none());
        note.sent(id, true, 0);
        assert_eq!(note.waiting.len(), 60);
        for delay in [30, 60, 120, 240, 480, 480] {
            let (id, first) = note.send().unwrap();
            assert_eq!(first.get("id").and_then(Json::int), Some(1));
            note.sent(id, false, 1000);
            assert_eq!(note.later, Some(1000 + delay * SECOND));
        }
        while let Some((id, _)) = note.send() {
            note.sent(id, true, 1000);
        }
        assert_eq!(note.save(), r#"{"history":{"head":"one"}}"#);
    }
}
