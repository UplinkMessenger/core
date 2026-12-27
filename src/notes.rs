//! Importing the old Notes to self conversation and keeping saves that have not reached another device.
mod history;
mod lines;

use crate::{calls, wire};
use history::{History, Heard};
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

wire! {
    pub struct NoteView {
        pub head: Option<String>,
        pub text: String,
        pub history: String,
    }
    pub struct NoteEdit {
        pub note: NoteView,
        pub tell: Option<String>,
        pub answer: Option<String>,
        pub ask: bool,
    }
    pub struct NoteWaiting {
        pub number: i64,
        pub body: String,
    }
    pub struct NoteOutbox {
        pub waiting: Vec<NoteWaiting>,
        pub next: i64,
        pub sending: Option<i64>,
        pub failed: u32,
    }
    pub struct NoteDelivery {
        pub outbox: NoteOutbox,
        pub send: Option<NoteWaiting>,
        pub retry: Option<i64>,
    }
    pub struct NoteOpened {
        pub note: NoteView,
        pub folded: Option<i64>,
        pub outbox: NoteOutbox,
    }
    pub struct NoteMessage {
        pub body: String,
        pub at: i64,
    }
    pub struct NoteImport {
        pub text: Option<String>,
        pub id: Option<String>,
        pub folded: Option<i64>,
    }
    pub struct NoteGreeting {
        pub device: String,
        pub head: Option<String>,
        pub at: i64,
    }
    pub struct NoteRequests {
        pub asked: Option<i64>,
        pub failed: u32,
        pub greeted: Vec<NoteGreeting>,
        pub waiting: bool,
    }
    pub struct NoteRequest {
        pub requests: NoteRequests,
        pub send: Option<String>,
        pub after: Option<i64>,
    }
}

fn view(history: &History) -> NoteView {
    NoteView { head: history.head.clone(), text: history.text().into(), history: history.kept().to_string() }
}

fn edited(mut history: History, heard: Heard) -> NoteEdit {
    history.trim();
    NoteEdit {
        note: view(&history), tell: heard.tell.map(|v| v.to_string()), answer: heard.answer.map(|v| v.to_string()), ask: heard.ask,
    }
}

impl Note {
    fn outbox(&self) -> NoteOutbox {
        NoteOutbox {
            waiting: self.waiting.iter().map(|(id, body)| NoteWaiting { number: *id as i64, body: body.to_string() }).collect(),
            next: self.next as i64, sending: self.sending.map(|n| n as i64), failed: self.failed,
        }
    }

    fn resume(boxed: NoteOutbox) -> Self {
        Self {
            waiting: boxed.waiting.into_iter().filter_map(|item| Some((item.number as u64, Json::read(&item.body)?))).collect(),
            next: boxed.next as u64, sending: boxed.sending.map(|n| n as u64), failed: boxed.failed, ..Self::default()
        }
    }
}

const ASK: i64 = 5 * SECOND;
const GAP: i64 = 30 * SECOND;

calls! {
    now {
        pub fn note_open(raw: &str) -> NoteOpened {
            let note = Note::open(raw);
            NoteOpened { note: view(&History::read(&note.history)), folded: note.folded, outbox: note.outbox() }
        }
        pub fn note_keep(history: &str, folded: Option<i64>, outbox: NoteOutbox) -> String {
            Note { history: Json::read(history).unwrap_or_default(), folded, ..Note::resume(outbox) }.save()
        }
        pub fn note_write(history: &str, text: &str, at: i64, id: &str) -> NoteEdit {
            let mut current = History::read(&Json::read(history).unwrap_or_default());
            let tell = current.write(text, at, id);
            edited(current, Heard { tell, ..Heard::default() })
        }
        pub fn note_receive(history: &str, message: &str) -> Option<NoteEdit> {
            let mut current = History::read(&Json::read(history)?);
            let heard = current.hear(&Json::read(message)?)?;
            Some(edited(current, heard))
        }
        pub fn note_paragraphs(messages: Vec<&str>) -> String {
            paragraphs(messages.into_iter())
        }
        pub fn note_fold(folded: Option<i64>, text: Option<&str>, messages: Vec<NoteMessage>) -> NoteImport {
            let mut note = Note { folded, ..Note::default() };
            let messages = messages.iter().map(|m| (m.at, m.body.as_str())).collect::<Vec<_>>();
            let (text, id) = match note.fold(text, &messages) {
                Fold::Start { id, text } => (Some(text), Some(id)),
                Fold::Append(text) => (Some(text), None),
                Fold::Keep => (None, None),
            };
            NoteImport { text, id, folded: note.folded }
        }
        pub fn note_send(outbox: NoteOutbox, body: Option<&str>, sent: Option<i64>, went: bool, now: i64) -> NoteDelivery {
            let mut note = Note::resume(outbox);
            if let Some(item) = body.and_then(Json::read) { note.enqueue(item); }
            if let Some(id) = sent { note.sent(id as u64, went, now); }
            let retry = note.later.map(|at| at.saturating_sub(now));
            let send = if retry.is_none() {
                note.send().map(|(id, body)| NoteWaiting { number: id as i64, body: body.to_string() })
            } else { None };
            NoteDelivery { outbox: note.outbox(), send, retry }
        }
        pub fn note_answer_key(body: &str) -> Option<String> {
            let answer = Json::read(body)?;
            let name = answer.get_str("i")?;
            let handover = answer.get("n").and_then(Json::bool) == Some(true);
            Some(if handover { format!("n{name}") } else { name.into() })
        }
        pub fn note_ask(requests: NoteRequests, head: Option<&str>, device: &str, went: Option<bool>, now: i64) -> NoteRequest {
            let mut state = requests;
            let mut send = None;
            let mut after = None;
            if let Some(ok) = went {
                if ok {
                    state.failed = 0;
                } else {
                    state.asked = None;
                    state.failed = state.failed.saturating_add(1);
                    if state.failed <= 24 { after = Some(ASK); }
                }
            } else {
                if !device.is_empty() {
                    state.greeted.retain(|g| now.saturating_sub(g.at) < GAP);
                    if state.greeted.iter().any(|g| g.device == device && g.head.as_deref() == head) {
                        return NoteRequest { requests: state, send, after };
                    }
                    if state.greeted.len() >= 64 { state.greeted.remove(0); }
                    state.greeted.push(NoteGreeting { device: device.into(), head: head.map(str::to_owned), at: now });
                    state.waiting = true;
                }
                let gap = if state.waiting { ASK } else { GAP };
                let wait = state.asked.map_or(0, |at| at.saturating_add(gap).saturating_sub(now));
                if wait > 0 {
                    after = Some(wait);
                } else {
                    state.waiting = false;
                    state.asked = Some(now);
                    send = Some(crate::json!({"k": "q"}).and("h", head).to_string());
                }
            }
            NoteRequest { requests: state, send, after }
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
