//! Tips on messages. A chat only says that a tip was made: a line in a chat by username, a packet in a space. It counts
//! once the relay says that it was paid, by the one who says so, to the one who wrote the message, for that message.
use super::relay::TIPS;
use crate::crypto::sha256;
use crate::files::{hex, is_hex};
use crate::json::Json;
use crate::text::{is_gap, units};
use crate::time::MINUTE;
use std::collections::{HashMap, HashSet};

/// How long what is to be asked about is gathered, how often a tip not known is asked about, and how far back a line's
/// message is looked for.
const GATHER: i64 = 400;
const TRIES: u32 = 3;
const BACK: usize = 400;

/// What the relay keeps a tip's receipt under, so that it learns nothing of the message: for one in a space, by its room
/// and id.
pub fn hash_in_space(room: &str, message: &str) -> String {
    hex(&sha256(format!("uplink-tip v1\nspace\n{room}\n{message}").as_bytes()))
}
/// For one in a chat of two, whichever of them asks. The two have no name for a message that is the same to both, so the
/// tip's stands in its place.
pub fn hash_in_chat(one: &str, other: &str, tip: &str) -> String {
    let (first, second) = if units::order(one, other).is_gt() { (other, one) } else { (one, other) };
    hex(&sha256(format!("uplink-tip v1\nchat\n{first}\n{second}\n{tip}").as_bytes()))
}

/// The line that tells a chat of a tip.
#[derive(Clone, Debug, PartialEq)]
pub struct Line {
    pub count: i64,
    /// The words of the message; none for a picture.
    pub quote: Option<String>,
    pub id: String,
}

impl Line {
    /// The line for a tip on a message that says `body`, which every app out there reads.
    pub fn write(count: i64, body: &str, id: &str) -> String {
        let body = units::trim(body);
        let quote = match units::length(body) {
            0 => "a picture".into(),
            1..=120 => format!("“{body}”"),
            _ => format!("“{}…”", units::start(body, 100).trim_end_matches(is_gap)),
        };
        format!("Tipped ✦{count} to {quote} · tip {id}")
    }
    pub fn read(text: &str) -> Option<Self> {
        let (rest, id) = units::trim(text).strip_prefix("Tipped ✦")?.rsplit_once(" · tip ")?;
        let (count, quote) = rest.split_once(" to ")?;
        let good = (1..=7).contains(&count.len()) && count.bytes().all(|c| c.is_ascii_digit()) && is_hex(id, 32) && !quote.is_empty();
        let count = count.parse().ok().filter(|count| good && *count > 0)?;
        let quote = match units::trim(quote) {
            "a picture" => None,
            quote => Some(quote.strip_prefix(['"', '“'])?.strip_suffix(['"', '”'])?.into()),
        };
        Some(Self { count, quote, id: id.into() })
    }
}

/// A message of a chat, as far as tips look at it.
pub struct Message<'a> {
    pub body: &'a str,
    /// Empty for this account.
    pub by: &'a str,
    pub has_files: bool,
}

/// That a tip was made, as a chat says.
#[derive(Clone, Debug, PartialEq)]
pub struct Said {
    pub id: String,
    pub by: String,
    pub count: i64,
}

/// A line that found its message: it is not shown, and what it says hangs there.
#[derive(Clone, Debug, PartialEq)]
pub struct Folded {
    pub line: usize,
    pub message: usize,
    /// None where another line said so before: a tip counts on one message.
    pub tip: Option<Said>,
}

/// Finds the message of each tip line, the nearest before it with the words it quotes. `messages`: the oldest first.
/// `quotes`: whether a quote is of a text, as it is for reactions. A line that finds none stays a message.
pub fn fold(messages: &[Message], quotes: impl Fn(&str, &str) -> bool) -> Vec<Folded> {
    let lines: Vec<_> = messages.iter().map(|it| Line::read(it.body)).collect();
    let mut seen = HashSet::new();
    let mut folded = Vec::new();
    for (at, line) in lines.iter().enumerate().filter(|(at, _)| !messages[*at].has_files) {
        let Some(line) = line else { continue };
        let names = |it: &usize| match &line.quote {
            _ if lines[*it].is_some() => false,
            None => messages[*it].has_files,
            Some(quote) => quotes(quote, messages[*it].body),
        };
        if let Some(message) = (at.saturating_sub(BACK)..at).rev().find(names) {
            let said = || Said { id: line.id.clone(), by: messages[at].by.into(), count: line.count };
            folded.push(Folded { line: at, message, tip: seen.insert(&line.id).then(said) });
        }
    }
    folded
}

/// A tip that the relay says was paid.
#[derive(Clone, Debug, PartialEq)]
pub struct Paid {
    pub from: String,
    pub to: String,
    pub count: i64,
    /// The hash of what it is for.
    pub of: Option<String>,
}

/// What a message shows: how much in all, and from how many.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Tally {
    pub count: i64,
    pub people: usize,
}

/// The tips that are known to be paid, while the app runs.
#[derive(Default)]
pub struct Book {
    paid: HashMap<String, Paid>,
    /// Those that the relay didn't know: how often it was asked, and when last.
    unknown: HashMap<String, (u32, i64)>,
    wanted: Vec<String>,
    asking: HashSet<String>,
    pub(super) ask_at: Option<i64>,
}

impl Book {
    /// This account's own, once it is final.
    pub fn made(&mut self, id: String, paid: Paid) {
        self.paid.insert(id, paid);
    }

    /// What was `said` of a message comes to, by what is known. The rest is asked about. `hash_of`: what a tip must have been
    /// paid for. `same`: whether two ids are of one person; `me` is this account's.
    pub fn tally(
        &mut self,
        said: &[Said],
        author: &str,
        me: &str,
        hash_of: impl Fn(&str) -> String,
        same: impl Fn(&str, &str) -> bool,
        now: i64,
    ) -> Tally {
        for one in said.iter().filter(|one| !self.paid.contains_key(&one.id)).collect::<Vec<_>>() {
            self.want(&one.id, now);
        }
        let (mut count, mut people) = (0i64, HashSet::new());
        for one in said {
            let Some(paid) = self.paid.get(&one.id) else { continue };
            let by = if one.by.is_empty() { me } else { &one.by };
            if same(&paid.from, by) && same(&paid.to, author) && paid.of == Some(hash_of(&one.id)) {
                count = count.saturating_add(paid.count);
                people.insert(&paid.from);
            }
        }
        Tally { count, people: people.len() }
    }
    fn want(&mut self, id: &str, now: i64) {
        let rests = self.unknown.get(id).is_some_and(|(tries, at)| *tries >= TRIES || now.saturating_sub(*at) < MINUTE);
        if !rests && !self.asking.contains(id) && !self.wanted.iter().any(|one| one == id) {
            self.wanted.push(id.into());
            self.ask_at = self.ask_at.or(Some(now.saturating_add(GATHER)));
        }
    }

    /// What the relay is to be asked about now.
    pub(super) fn take_wanted(&mut self) -> Vec<String> {
        let some: Vec<_> = self.wanted.drain(..self.wanted.len().min(TIPS)).collect();
        self.asking.extend(some.iter().cloned());
        if self.wanted.is_empty() {
            self.ask_at = None;
        }
        some
    }
    /// What it said of those; none where it wasn't reached. Whether that is news.
    pub(super) fn hear(&mut self, ids: &[String], said: Option<&Json>, now: i64) -> bool {
        let mut is_new = false;
        for id in ids {
            self.asking.remove(id);
            let Some(said) = said else { continue };
            let paid = said.get("byId").and_then(|all| {
                let one = all.get(id)?;
                let text = |key| Some(one.get_str(key)?.to_owned());
                Some(Paid { from: text("from")?, to: text("to")?, count: one.get("n")?.int()?, of: text("m") })
            });
            match paid {
                Some(paid) => {
                    is_new = true;
                    self.unknown.remove(id);
                    self.paid.insert(id.clone(), paid);
                }
                None => {
                    let tries = self.unknown.get(id).map_or(0, |it| it.0) + 1;
                    self.unknown.insert(id.clone(), (tries, now));
                }
            }
        }
        is_new
    }
}
