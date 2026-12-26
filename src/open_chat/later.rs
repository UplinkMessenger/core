//! What a chat keeps for later: messages that go at a time that was set, chats and messages put away until one, drafts, who is
//! typing, and the reactions given most. It is told what happens and what time it is, says when it next wants to be woken
//! ([`Later::wake`]), and queues what is to be done ([`Do`]).
//!
//! What it keeps is kept under the names and in the forms the app always had, which its other devices read too.
use crate::json;
use crate::json::{Json, Map};
use crate::text::units;
use std::collections::{BTreeMap, HashMap, HashSet};

pub const PLANNED: &str = "scheduled_messages";
pub const SNOOZED: &str = "snoozed";
pub const GIVEN: &str = "reactions_used";

/// How often a message is tried by itself before it waits for the person, and how long after each time.
const TRIES: i64 = 3;
const TRIED_AGAIN: i64 = 15_000;
/// How long somebody is taken to be typing who said so once, how often it is said again, and how old by their clock what they
/// say may be.
const TYPING: i64 = 6_000;
const TYPING_SAID: i64 = 3_000;
const TYPING_LATE: u64 = 30_000;
/// No more people are remembered as typing at once.
const TYPERS: usize = 200;
/// How long after the last key a draft is kept.
const DRAFT: i64 = 500;
/// How many reactions are remembered: those given least are forgotten first.
const REACTIONS: usize = 40;
/// What parts them where they are kept, and the parts of one.
const NEXT: char = '\u{1f}';
const PART: char = '\u{1e}';

/// What is to be done, in order.
#[derive(Clone, Debug, PartialEq)]
pub enum Do {
    /// Keep this text under this name.
    Keep(&'static str, String),
    /// Send a message whose time came, as one [`super::going::Asks::Later`]. [`Later::went`] is told how it ended.
    Send { id: String, kind: String, target: String, words: String },
    /// A chat that was put away is back, or a message of it, by its id and words: the person is told.
    Woke { chat: String, message: Option<(String, String)>, title: String },
    /// Somebody else is typing in this chat, or nobody is any more.
    Typing(String),
    /// Tell the people of a chat that this person is typing, or stopped.
    Say { chat: String, on: bool },
    /// Keep a draft. An empty one is none.
    Draft { chat: String, words: String },
}

#[derive(Default)]
pub struct Later {
    /// The messages that wait, the soonest first, each as it is kept.
    planned: Vec<Map>,
    /// Those on their way, and how often each had failed.
    sending: HashMap<String, i64>,
    /// The one of them whose time came. Such ones go one after another.
    due: Option<String>,
    /// When those that failed are tried again.
    again: HashMap<String, i64>,
    made: u64,
    snoozed: Snoozed,
    given: Vec<Given>,
    /// The chat, who is typing in it, and until when, in the order they began.
    typing: Vec<(String, String, i64)>,
    /// Where this person is typing, and when that was last said.
    said: HashMap<String, i64>,
    drafts: BTreeMap<String, (i64, String)>,
    out: Vec<Do>,
}

/// What is put away, by its key: `text:` and the thread, or `space:` and the room, for a chat, and that with `#` and an id for
/// a message in it.
#[derive(Default)]
struct Snoozed {
    chats: Map,
    messages: Map,
    /// Messages that are back, and stand at the top of their chat until they are shown or put away.
    reminders: Map,
    /// Chats that are back and were not opened since.
    woken: Vec<String>,
    /// What another device of the account put away, which tells the person itself.
    mirrored: Vec<String>,
}

/// A reaction that was given, how often, and when last.
struct Given {
    emoji: String,
    count: i64,
    at: i64,
}

/// A message that is back, or put away: its key, its words, and since or until when.
#[derive(Clone, Debug, PartialEq)]
pub struct Reminder {
    pub key: String,
    pub words: String,
    pub at: i64,
}

fn text(of: &Map, key: &str) -> String {
    of.get(key).and_then(Json::text).unwrap_or_default().into_owned()
}
fn number(of: &Map, key: &str) -> i64 {
    of.get(key).and_then(Json::int).unwrap_or(0)
}
fn time(of: &Json) -> i64 {
    of.get("at").and_then(Json::int).unwrap_or(0)
}

/// The chat of a message's key; of a chat's, the key itself.
pub fn chat_of(key: &str) -> &str {
    key.split('#').next().unwrap_or(key)
}

impl Later {
    /// Out of what was kept under each name. What can't be read is left out.
    pub fn new(planned: &str, snoozed: &str, given: &str) -> Self {
        let whole = |it: &Map| {
            ["id", "k", "t", "x"].iter().all(|key| it.get(key).is_some_and(|it| it.text().is_some()))
                && it.get("at").is_some_and(|it| it.int().is_some())
        };
        let list = Json::read(planned).and_then(|it| Some(it.list()?.to_vec())).unwrap_or_default();
        let mut planned: Vec<Map> = list.into_iter().map(Json::into_map).filter(whole).collect();
        planned.sort_by_key(|it| number(it, "at"));
        Self { planned, snoozed: Snoozed::read(snoozed), given: read_given(given), ..Self::default() }
    }

    pub fn todo(&mut self) -> Vec<Do> {
        std::mem::take(&mut self.out)
    }

    /// When [`Later::tick`] is next of use.
    pub fn wake(&self) -> Option<i64> {
        let planned = self.waiting().map(|it| self.due_at(it)).min().filter(|_| self.due.is_none());
        let typing = self.typing.iter().map(|it| it.2);
        planned.into_iter().chain(typing).chain(self.drafts.values().map(|it| it.0)).chain(self.snoozed.away().map(|it| time(&it.1))).min()
    }

    /// Does all that is due.
    pub fn tick(&mut self, now: i64) {
        let stopped: Vec<String> = self.typing.extract_if(.., |it| it.2 <= now).map(|it| it.0).collect();
        self.out.extend(stopped.into_iter().map(Do::Typing));
        if self.snoozed.wake(now, &mut self.out) {
            self.keep_snoozed();
        }
        let drafts: Vec<String> = self.drafts.iter().filter(|it| it.1.0 <= now).map(|it| it.0.clone()).collect();
        for chat in drafts {
            self.keep_draft(&chat);
        }
        self.send_due(now);
    }

    // --- messages that go later

    /// The messages that wait, the soonest first: `id`, `k` and `t` for where it goes, `x` its words, `at`, `w` who that is, `n`
    /// how often it failed and `p` why.
    pub fn planned(&self) -> &[Map] {
        &self.planned
    }

    /// Keeps a message to go at a time, and answers what it is known by.
    pub fn plan(&mut self, (kind, target, who): (&str, &str, &str), words: &str, at: i64, now: i64) -> String {
        let id = self.name(now);
        let mut one = json!({"id": id.as_str(), "k": kind, "t": target, "x": words, "at": at}).into_map();
        if !who.is_empty() {
            one.set("w", who);
        }
        self.planned.push(one);
        self.keep_planned();
        id
    }

    pub fn cancel(&mut self, id: &str) {
        self.planned.retain(|it| text(it, "id") != id);
        self.keep_planned();
    }

    /// Sets another time for one, under another name, so that nothing under way with the old one touches it. False where it is
    /// being sent, or is no longer there.
    pub fn move_to(&mut self, id: &str, at: i64, now: i64) -> bool {
        let Some(found) = self.planned.iter().position(|it| text(it, "id") == id).filter(|_| !self.sending.contains_key(id)) else {
            return false;
        };
        let name = self.name(now);
        let mut one = self.planned.remove(found);
        one.set("id", name);
        one.set("at", at);
        one.remove("n");
        one.remove("p");
        self.planned.push(one);
        self.keep_planned();
        true
    }

    /// Sends one now, however often it failed. False where it is being sent, or is no longer there.
    pub fn send_now(&mut self, id: &str) -> bool {
        let Some(one) = self.planned.iter().find(|it| text(it, "id") == id).filter(|_| !self.sending.contains_key(id)) else {
            return false;
        };
        let send = as_send(one);
        self.sending.insert(id.into(), 0);
        self.out.push(send);
        true
    }

    /// One that was being sent went, or did not, and why. Where it was cancelled meanwhile it stays gone.
    pub fn went(&mut self, id: &str, failed: Option<&str>, now: i64) {
        let Some(tries) = self.sending.remove(id) else { return };
        if self.due.as_deref() == Some(id) {
            self.due = None;
        }
        self.again.remove(id);
        if let Some(at) = self.planned.iter().position(|it| text(it, "id") == id) {
            match failed {
                None => drop(self.planned.remove(at)),
                Some(why) => {
                    self.planned[at].set("n", tries + 1);
                    self.planned[at].set("p", why);
                    self.again.insert(id.into(), now + TRIED_AGAIN);
                }
            }
            self.keep_planned();
        }
        self.send_due(now);
    }

    fn name(&mut self, now: i64) -> String {
        self.made += 1;
        format!("{}-{}", now.saturating_mul(1000), self.made)
    }

    /// Those that go by themselves when their time comes.
    fn waiting(&self) -> impl Iterator<Item = &Map> {
        self.planned.iter().filter(|it| number(it, "n") < TRIES && !self.sending.contains_key(&text(it, "id")))
    }

    fn due_at(&self, one: &Map) -> i64 {
        number(one, "at").max(self.again.get(&text(one, "id")).copied().unwrap_or(i64::MIN))
    }

    fn send_due(&mut self, now: i64) {
        if self.due.is_some() {
            return;
        }
        let Some(one) = self.waiting().find(|it| self.due_at(it) <= now) else { return };
        let (id, tries, send) = (text(one, "id"), number(one, "n"), as_send(one));
        self.sending.insert(id.clone(), tries);
        self.due = Some(id);
        self.out.push(send);
    }

    fn keep_planned(&mut self) {
        self.planned.sort_by_key(|it| number(it, "at"));
        self.out.push(Do::Keep(PLANNED, Json::from(self.planned.clone()).to_string()));
    }

    // --- what is put away

    /// Puts a chat away until a time, or by the key of one of its messages, that message with its words.
    pub fn snooze(&mut self, key: &str, until: i64, title: &str, words: &str) {
        let it = &mut self.snoozed;
        it.mirrored.retain(|one| one != key);
        it.put(key, until, title, words);
        self.keep_snoozed();
    }

    /// Brings one back now, and nobody is told.
    pub fn unsnooze(&mut self, key: &str) {
        let it = &mut self.snoozed;
        it.mirrored.retain(|one| one != key);
        if it.chats.remove(key).or(it.messages.remove(key)).is_some() {
            self.keep_snoozed();
        }
    }

    /// A chat was opened: it goes back to its place.
    pub fn opened(&mut self, chat: &str) {
        let before = self.snoozed.woken.len();
        self.snoozed.woken.retain(|it| it != chat);
        if self.snoozed.woken.len() < before {
            self.keep_snoozed();
        }
    }

    /// A message that is back was shown, or put away for good.
    pub fn dismiss(&mut self, key: &str) {
        if self.snoozed.reminders.remove(key).is_some() {
            self.keep_snoozed();
        }
    }

    /// Takes over what another device of the account has put away in spaces, and until when: all of it, so what it had before
    /// and no longer has is back.
    pub fn mirror(&mut self, away: &[(String, i64)], now: i64) {
        let it = &mut self.snoozed;
        let gone: Vec<String> = it.mirrored.extract_if(.., |key| away.iter().all(|one| one.0 != *key)).collect();
        for key in &gone {
            it.chats.remove(key);
            it.messages.remove(key);
        }
        let mut changed = !gone.is_empty();
        for (key, until) in away {
            let had = it.chats.get(key).or(it.messages.get(key)).map(time);
            let same = had == Some(*until) && it.mirrored.contains(key);
            if !key.starts_with("space:") || *until <= now || same {
                continue;
            }
            if !it.mirrored.contains(key) {
                it.mirrored.push(key.clone());
            }
            it.put(key, *until, "", "");
            it.woken.retain(|one| one != chat_of(key));
            changed = true;
        }
        if changed {
            self.keep_snoozed();
        }
    }

    /// What is put away in spaces, for the account's other devices.
    pub fn space_timers(&self) -> Vec<(String, i64)> {
        self.snoozed.away().filter(|it| it.0.starts_with("space:")).map(|(key, it)| (key.clone(), time(it))).collect()
    }

    /// Whether a chat is out of the list now, and whether it came back and was not opened since.
    pub fn is_away(&self, chat: &str) -> bool {
        self.snoozed.chats.get(chat).is_some()
    }
    pub fn is_woken(&self, chat: &str) -> bool {
        self.snoozed.woken.iter().any(|it| it == chat)
    }

    /// The messages of a chat that are back, the first to come back before the others.
    pub fn reminders(&self, chat: &str) -> Vec<Reminder> {
        let mut all: Vec<_> = self.snoozed.reminders.0.iter().filter(|it| it.0.contains('#') && chat_of(&it.0) == chat).map(as_reminder).collect();
        all.sort_by_key(|it| it.at);
        all
    }

    /// Every message that is put away or back.
    pub fn follow_ups(&self) -> impl Iterator<Item = Reminder> {
        self.snoozed.messages.0.iter().chain(&self.snoozed.reminders.0).filter(|it| it.0.contains('#')).map(as_reminder)
    }

    fn keep_snoozed(&mut self) {
        self.out.push(Do::Keep(SNOOZED, self.snoozed.kept().to_string()));
    }

    // --- reactions

    /// A reaction was given. Taking one off counts for nothing.
    pub fn gave(&mut self, emoji: &str, now: i64) {
        if units::trim(emoji).is_empty() || emoji.contains([NEXT, PART]) {
            return;
        }
        match self.given.iter_mut().find(|it| it.emoji == emoji) {
            Some(it) => (it.count, it.at) = (it.count.saturating_add(1), now),
            None => self.given.push(Given { emoji: emoji.into(), count: 1, at: now }),
        }
        sort_given(&mut self.given);
        self.given.truncate(REACTIONS);
        let kept: Vec<String> = self.given.iter().map(|it| format!("{}{PART}{}{PART}{}", it.emoji, it.count, it.at)).collect();
        self.out.push(Do::Keep(GIVEN, kept.join(&NEXT.to_string())));
    }

    /// The reactions to offer, as many as `base`: those given most before the others of `base`. Where not `any` can be given,
    /// only those of `base`.
    pub fn offered<'a>(&'a self, base: &[&'a str], any: bool) -> Vec<&'a str> {
        let given = self.given.iter().map(|it| it.emoji.as_str()).filter(|it| any || base.contains(it));
        let mut all: Vec<&str> = Vec::new();
        for it in given.take(base.len()).chain(base.iter().copied()) {
            if all.len() < base.len() && !all.contains(&it) {
                all.push(it);
            }
        }
        all
    }

    // --- typing and drafts

    /// Somebody said that they are typing in a chat, or stopped, and when by their own clock where that is known.
    pub fn heard(&mut self, chat: &str, who: &str, on: bool, said: Option<i64>, now: i64) {
        if on && said.is_some_and(|it| it.abs_diff(now) > TYPING_LATE) {
            return;
        }
        let had = self.typing.iter().position(|it| (it.0.as_str(), it.1.as_str()) == (chat, who));
        match had {
            Some(at) if on => self.typing[at].2 = now + TYPING,
            Some(at) => drop(self.typing.remove(at)),
            None if on && self.typing.len() < TYPERS => self.typing.push((chat.into(), who.into(), now + TYPING)),
            None => return,
        }
        if had.is_some() != on {
            self.out.push(Do::Typing(chat.into()));
        }
    }

    /// Who is typing in a chat, in the order they began.
    pub fn typing(&self, chat: &str, now: i64) -> impl Iterator<Item = &str> {
        self.typing.iter().filter(move |it| it.0 == chat && it.2 > now).map(|it| it.1.as_str())
    }

    /// What is in the box of a chat now that a key was pressed in it. A message that is edited there is no draft, and nobody is
    /// told of it.
    pub fn wrote(&mut self, chat: &str, words: &str, edits: bool, now: i64) {
        let on = !edits && !units::trim(words).is_empty();
        if on && self.said.get(chat).is_none_or(|it| now - it >= TYPING_SAID) {
            self.said.insert(chat.into(), now);
            self.out.push(Do::Say { chat: chat.into(), on });
        } else if !on {
            self.stopped(chat);
        }
        if !edits {
            self.drafts.insert(chat.into(), (now + DRAFT, words.into()));
        }
    }

    /// The box was sent, or its message set to go later: it is empty, and no draft stays.
    pub fn emptied(&mut self, chat: &str) {
        self.stopped(chat);
        self.drafts.insert(chat.into(), (0, String::new()));
        self.keep_draft(chat);
    }

    /// The chat is left: what is in its box is kept at once.
    pub fn left(&mut self, chat: &str) {
        self.stopped(chat);
        self.keep_draft(chat);
    }

    fn stopped(&mut self, chat: &str) {
        if self.said.remove(chat).is_some() {
            self.out.push(Do::Say { chat: chat.into(), on: false });
        }
    }

    fn keep_draft(&mut self, chat: &str) {
        if let Some((_, words)) = self.drafts.remove(chat) {
            self.out.push(Do::Draft { chat: chat.into(), words });
        }
    }
}

fn as_send(one: &Map) -> Do {
    Do::Send { id: text(one, "id"), kind: text(one, "k"), target: text(one, "t"), words: text(one, "x") }
}

fn as_reminder((key, it): &(String, Json)) -> Reminder {
    Reminder { key: key.clone(), words: it.get_text("x").unwrap_or_default(), at: time(it) }
}

impl Snoozed {
    fn read(kept: &str) -> Self {
        let kept = Json::read(kept).unwrap_or(Json::Null);
        let timed = |key| {
            let all = kept.get(key).map_or(&[][..], Json::members).iter();
            Map(all.filter(|it| it.1.get("at").is_some_and(|it| it.int().is_some())).cloned().collect())
        };
        let names = |key| {
            let mut all: Vec<String> =
                kept.get(key).and_then(Json::list).unwrap_or_default().iter().filter_map(|it| Some(it.str()?.into())).collect();
            let mut seen = HashSet::new();
            all.retain(|it| seen.insert(it.clone()));
            all
        };
        Self { chats: timed("u"), messages: timed("m"), reminders: timed("r"), woken: names("w"), mirrored: names("mirrored") }
    }

    fn kept(&self) -> Json {
        let mut all = json!({"u": self.chats.clone(), "w": self.woken.clone()}).into_map();
        if !self.mirrored.is_empty() {
            all.set("mirrored", self.mirrored.clone());
        }
        for (key, one) in [("m", &self.messages), ("r", &self.reminders)] {
            if !one.0.is_empty() {
                all.set(key, one.clone());
            }
        }
        Json::Map(all)
    }

    /// All that is put away, chats before messages.
    fn away(&self) -> impl Iterator<Item = &(String, Json)> {
        self.chats.0.iter().chain(&self.messages.0)
    }

    fn put(&mut self, key: &str, until: i64, title: &str, words: &str) {
        let chat = chat_of(key);
        if chat == key {
            self.chats.set(key, json!({"at": until, "t": title}));
            self.woken.retain(|it| it != key);
        } else {
            self.messages.set(key, json!({"at": until, "t": title, "x": words}));
            self.reminders.remove(key);
        }
    }

    /// Ends what is over, and answers whether anything was. A message comes back to the top of its chat, and that to the top of
    /// the list.
    fn wake(&mut self, now: i64, out: &mut Vec<Do>) -> bool {
        let chats: Vec<_> = self.chats.0.extract_if(.., |it| time(&it.1) <= now).collect();
        let messages: Vec<_> = self.messages.0.extract_if(.., |it| time(&it.1) <= now).collect();
        let any = !chats.is_empty() || !messages.is_empty();
        for (key, it) in chats.into_iter().chain(messages) {
            let chat = chat_of(&key).to_string();
            let message = key.get(chat.len() + 1..).map(|id| (id.to_string(), it.get_text("x").unwrap_or_default()));
            let title = it.get_text("t").unwrap_or_default();
            if message.is_some() {
                let mut back = it.into_map();
                back.set("at", now);
                self.reminders.set(&key, back);
            }
            if !self.woken.contains(&chat) {
                self.woken.push(chat.clone());
            }
            let mirrored = self.mirrored.iter().position(|it| *it == key).map(|at| self.mirrored.remove(at));
            if mirrored.is_none() {
                out.push(Do::Woke { chat, message, title });
            }
        }
        any
    }
}

fn read_given(kept: &str) -> Vec<Given> {
    let mut all: Vec<Given> = Vec::new();
    for one in kept.split(NEXT) {
        let [emoji, count, at] = one.split(PART).collect::<Vec<_>>()[..] else { continue };
        let (Ok(count), Ok(at)) = (count.parse(), at.parse()) else { continue };
        if !emoji.is_empty() && count > 0 {
            all.push(Given { emoji: emoji.into(), count, at });
        }
    }
    sort_given(&mut all);
    all.truncate(REACTIONS);
    all
}

/// Those given most first, and of two given as often the one that was given last.
fn sort_given(all: &mut [Given]) {
    all.sort_by_key(|it| std::cmp::Reverse((it.count, it.at)));
}
