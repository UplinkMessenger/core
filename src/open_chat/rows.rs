//! The rows of a chat, out of its messages. A text that corrects, tips or reacts to another message is put on that message
//! and has no row of its own; where the message is not found it stays a row, so nothing is hidden that is not shown
//! elsewhere. What changed is told ([`Rows::change`]), and only the rows that it touches are made again.
use super::words::{CORRECTION, Effect, Forms, Quote, read_reaction, read_tip, sent_with};
use crate::names;
use crate::text::units;
use crate::time::MINUTE;
use std::borrow::Cow;
use std::cell::OnceCell;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::ops::Bound::{Excluded, Unbounded};
use std::ops::RangeBounds;

/// How far back the message is looked for that a text is about.
const LOOK_BACK: usize = 400;
/// How long a message is shown as on its way that never comes back as sent, and one with files.
const SENDING: i64 = 2 * MINUTE;
const SENDING_FILES: i64 = 5 * MINUTE;
/// How much earlier than it was written here a message may be dated that was sent.
const CLOCKS: i64 = MINUTE;
/// A reaction plays its effect when it is no older than this.
const JUST_NOW: u64 = 45_000;

names! {
    pub enum Kind {
        /// Texts, and groups.
        Texts,
        /// A friend by username, who can be tipped.
        Friend,
        /// Chats of linked networks, of one or more of them.
        Network,
        /// The answers under a message of a linked network.
        Thread,
        Space,
    }
    /// How far a message is. `Came` is somebody else's.
    pub enum Stage { Came, Sending, Waiting, Sent, Delivered, Read, Failed }
    /// What stands under a row: when it was written, how far it is beside that, that it waits for the phone, or that it was
    /// not sent.
    pub enum Status { Time, Stage, Waiting, Failed }
}

/// A reaction on a message. `by` is empty for the person's own, and `?` where nobody says whose it is.
#[derive(Clone, Debug, PartialEq)]
pub struct Reaction {
    pub emoji: String,
    pub by: String,
    pub at: i64,
    pub count: u32,
}

/// A tip a chat says was given. Whether it was paid is the relay's to say.
#[derive(Clone, Debug, PartialEq)]
pub struct Tip {
    pub id: String,
    pub by: String,
    pub amount: u32,
}

/// A message, of any chat, or a line about something that is none.
#[derive(Clone, Debug, PartialEq)]
pub struct Said {
    /// What it is known by, in this chat.
    pub key: String,
    pub at: i64,
    /// The day it was written on by the calendar here, which is the caller's to say.
    pub day: i32,
    pub who: String,
    /// Which of the chats it came by, where more than one is shown together.
    pub via: String,
    /// Drawn as a line under a name, and not in a bubble.
    pub flat: bool,
    pub stage: Stage,
    pub words: String,
    pub files: bool,
    /// It is no message: a call, a key, a change to the group.
    pub line: bool,
    pub read: bool,
    pub edited: bool,
    /// The reactions that are kept with it, and not sent as texts.
    pub reactions: Vec<Reaction>,
}

impl Said {
    fn mine(&self) -> bool {
        self.stage != Stage::Came
    }
    /// Whose a reaction or a tip said by it is.
    fn by(&self) -> &str {
        if self.mine() { "" } else { &self.who }
    }
    fn corrects(&self) -> Option<&str> {
        self.words.strip_prefix(CORRECTION).filter(|_| self.mine()).map(units::trim)
    }
    /// Whether it counts where corrections are put on what they correct.
    fn edits(&self) -> bool {
        self.mine() && (self.edited || self.corrects().is_some())
    }
    /// Whether it is about the same message, and found by the same words, as `other`.
    fn as_before(&self, other: &Self) -> bool {
        (&self.words, &self.who, self.files, self.edited, self.mine()) == (&other.words, &other.who, other.files, other.edited, other.mine())
    }
    /// How long it is shown as on its way.
    fn until(&self) -> i64 {
        self.at.saturating_add(if self.files { SENDING_FILES } else { SENDING })
    }
}

/// A message as it is drawn.
#[derive(Clone, Debug, PartialEq)]
pub struct Row {
    /// What the row is known by: it stays that of the message on its way when that was sent.
    pub key: String,
    /// Greater whenever something in the row changed, so what changed since a number is each row with a greater one.
    pub rev: u64,
    pub said: Said,
    pub look: Look,
}

/// What a row has by the others round it and by what was put on it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Look {
    /// The first of its day.
    pub day: bool,
    /// The first and the last that one person said in one go.
    pub first: bool,
    pub last: bool,
    /// The new messages begin with it.
    pub new: bool,
    pub status: Option<Status>,
    /// A correction was sent after it was edited.
    pub corrected: bool,
    pub reactions: Vec<Reaction>,
    pub tips: Vec<Tip>,
}

/// What came of a change besides its rows.
#[derive(Debug, Default, PartialEq)]
pub struct News {
    /// The messages that are no longer on their way: they were sent, or nothing was heard of them.
    pub settled: Vec<String>,
    /// The row that just came, whose bubble comes with its effect.
    pub fresh: Option<String>,
    /// The effects to play over the chat, with the words they play on.
    pub play: Vec<(Effect, String)>,
}

/// Where a message stands: those on their way after all others, then by when each was written, and as they came.
type Place = (bool, i64, u64);
const START: Place = (false, i64::MIN, 0);
const SENDS: Place = (true, i64::MIN, 0);
const END: Place = (true, i64::MAX, u64::MAX);

/// What a text is, once read.
enum Reads {
    Words,
    /// It corrects an edited message.
    Correction,
    Tip {
        id: String,
        amount: u32,
        quote: Option<Quote>,
    },
    Reaction {
        emoji: String,
        quote: Option<Quote>,
        removed: bool,
    },
}

struct Held {
    row: Row,
    reads: Reads,
    forms: OnceCell<Forms>,
    /// The message this one is put on. It has no row of its own then.
    on: Option<Place>,
    /// What is put on this one.
    under: BTreeSet<Place>,
}

/// What a change leaves to be done: the messages it touched, and the first from where on it is looked for again what each
/// text is about.
#[derive(Default)]
struct Work {
    touched: BTreeSet<Place>,
    from: Option<Place>,
    edits: bool,
}

impl Work {
    fn again_from(&mut self, place: Place) {
        self.from = Some(self.from.map_or(place, |it| it.min(place)));
    }
}

pub struct Rows {
    kind: Kind,
    /// Reactions and tips are put on their messages, as the person has it set.
    folds: bool,
    all: BTreeMap<Place, Held>,
    places: HashMap<String, Place>,
    /// The first text that says each tip: one paid tip counts on one message.
    tips: HashMap<String, Place>,
    /// The newest message of the person's.
    newest_mine: Option<Place>,
    /// Where the new messages begin, once it was looked at.
    new: Option<Option<String>>,
    /// The reactions whose effect had its turn.
    played: HashSet<(String, String, String)>,
    opened: bool,
    count: u64,
    rev: u64,
}

impl Rows {
    pub fn new(kind: Kind, folds: bool) -> Self {
        Self {
            kind,
            folds,
            all: BTreeMap::new(),
            places: HashMap::new(),
            tips: HashMap::new(),
            newest_mine: None,
            new: None,
            played: HashSet::new(),
            opened: false,
            count: 0,
            rev: 0,
        }
    }

    /// The rows, the newest first.
    pub fn rows(&self) -> impl Iterator<Item = &Row> {
        self.shown(..).rev().map(|it| &it.1.row)
    }

    /// Takes in messages that came or are not as they were, and leaves out those that are gone, by their keys. The first of
    /// these is the chat as it is opened. Messages of one moment stand as they are handed over.
    pub fn change(&mut self, put: Vec<Said>, gone: &[&str], now: i64) -> News {
        let mut work = Work::default();
        let mut news = News::default();
        for key in gone {
            if let Some(place) = self.places.get(*key).copied() {
                self.take(place, &mut work);
            }
        }
        let mut came = Vec::new();
        for said in put {
            self.put(said, &mut came, &mut work);
        }
        self.settle(&came, now, &mut work, &mut news);
        self.fold(&mut work);
        self.remake(&work.touched);
        self.play(&work.touched, &came, now, &mut news);
        self.opened = true;
        news
    }

    /// Shows a message that is on its way, until it comes as sent or is not heard of.
    pub fn send(&mut self, said: Said) {
        let mut work = Work::default();
        if let Some(place) = self.places.get(&said.key).copied() {
            self.take(place, &mut work);
        }
        let place = (true, said.at, self.next());
        self.insert(place, said.key.clone(), said, &mut work);
        self.remake(&work.touched);
    }

    /// When one that is on its way is no longer shown: [`Rows::change`] is asked then, with nothing.
    pub fn wake(&self) -> Option<i64> {
        self.on_the_way().map(|it| it.1.row.said.until().saturating_add(1)).min()
    }

    /// The chat is in front, and what is in it read. Where the new messages begin is noted the first time, before they are
    /// told read: the answer is whether there is anything to tell.
    pub fn read(&mut self) -> bool {
        if self.new.is_none() {
            let new = self.shown(..).find(|(_, it)| !it.row.said.line && !it.row.said.mine() && !it.row.said.read);
            let (place, key) = new.map(|(place, it)| (*place, it.row.said.key.clone())).unzip();
            self.new = Some(key);
            self.remake(&place.into_iter().collect());
        }
        self.all.values().any(|it| !it.row.said.mine())
    }

    fn next(&mut self) -> u64 {
        self.count += 1;
        self.count
    }

    fn on_the_way(&self) -> impl Iterator<Item = (&Place, &Held)> {
        self.all.range(SENDS..)
    }

    /// The rows between two places, the oldest first.
    fn shown(&self, range: impl RangeBounds<Place>) -> impl DoubleEndedIterator<Item = (&Place, &Held)> {
        self.all.range(range).filter(|(_, it)| it.on.is_none())
    }

    /// Takes in one message, and notes its place where it was not here.
    fn put(&mut self, said: Said, came: &mut Vec<Place>, work: &mut Work) {
        let Some(place) = self.places.get(&said.key).copied() else {
            let place = (false, said.at, self.next());
            came.push(place);
            return self.insert(place, said.key.clone(), said, work);
        };
        let Some(held) = self.all.get_mut(&place).filter(|it| it.row.said != said) else { return };
        let same_time = held.row.said.at == said.at;
        if same_time && held.row.said.as_before(&said) {
            held.row.said = said;
            held.row.rev = 0;
            work.touched.insert(place);
            return;
        }
        let Some(row) = self.take(place, work) else { return };
        let moved = if same_time { place } else { (false, said.at, self.next()) };
        came.iter_mut().filter(|it| **it == place).for_each(|it| *it = moved);
        self.insert(moved, row.key, said, work);
    }

    fn insert(&mut self, place: Place, key: String, said: Said, work: &mut Work) {
        let reads = if place.0 { Reads::Words } else { self.read_as(&said) };
        work.edits |= said.edits();
        work.touched.insert(place);
        work.again_from(place);
        self.places.insert(said.key.clone(), place);
        let row = Row { key, rev: 0, said, look: Look::default() };
        self.all.insert(place, Held { row, reads, forms: OnceCell::new(), on: None, under: BTreeSet::new() });
    }

    fn take(&mut self, place: Place, work: &mut Work) -> Option<Row> {
        self.unhook(place, work);
        let held = self.all.remove(&place)?;
        for one in &held.under {
            if let Some(it) = self.all.get_mut(one) {
                it.on = None;
            }
            work.touched.insert(*one);
        }
        self.places.remove(&held.row.said.key);
        work.edits |= held.row.said.edits();
        work.touched.insert(place);
        work.again_from(place);
        Some(held.row)
    }

    fn read_as(&self, said: &Said) -> Reads {
        let texts = matches!(self.kind, Kind::Texts | Kind::Friend);
        if texts && said.corrects().is_some() {
            return Reads::Correction;
        }
        if !texts || !self.folds || said.files {
            return Reads::Words;
        }
        if let Some(it) = read_tip(&said.words).filter(|_| self.kind == Kind::Friend) {
            return Reads::Tip { id: it.id.into(), amount: it.amount, quote: it.quote.map(Quote::of) };
        }
        match read_reaction(&said.words) {
            Some(it) => Reads::Reaction { emoji: it.emoji.into(), quote: it.quote.map(Quote::of), removed: it.removed },
            None => Reads::Words,
        }
    }

    /// Finds the messages that were on their way among those that came, the oldest first, so that two of the same words each
    /// keep their row; and gives up those not heard of for too long.
    fn settle(&mut self, came: &[Place], now: i64, work: &mut Work, news: &mut News) {
        let sent = |it: &&Place| self.all.get(it).is_some_and(|it| it.row.said.mine());
        let mut sent: Vec<Place> = came.iter().filter(sent).copied().collect();
        sent.sort_unstable();
        let on_the_way: Vec<Place> = self.on_the_way().map(|it| *it.0).collect();
        for place in on_the_way {
            let one = &self.all[&place].row.said;
            let is_it =
                |it: &Said| units::trim(&it.words) == units::trim(&one.words) && (it.files || !one.files) && it.at >= one.at.saturating_sub(CLOCKS);
            let found = sent.iter().position(|it| self.all.get(it).is_some_and(|it| is_it(&it.row.said)));
            if found.is_none() && now <= one.until() {
                continue;
            }
            let Some(row) = self.take(place, work) else { continue };
            if let Some(held) = found.and_then(|at| self.all.get_mut(&sent.remove(at))) {
                held.row.key = row.key;
            }
            news.settled.push(row.said.key);
        }
    }

    /// Puts each correction, tip and reaction on its message, in that order.
    fn fold(&mut self, work: &mut Work) {
        if work.edits {
            self.fold_corrections(work);
        }
        let Some(from) = work.from else { return };
        self.tips.retain(|_, place| *place < from);
        let about = |it: &Held| matches!(it.reads, Reads::Tip { .. } | Reads::Reaction { .. });
        let texts: Vec<Place> = self.all.range(from..).filter(|(_, it)| about(it)).map(|it| *it.0).collect();
        for place in texts {
            self.unhook(place, work);
            let Some(target) = self.target(place) else { continue };
            if let Reads::Tip { id, .. } = &self.all[&place].reads {
                self.tips.entry(id.clone()).or_insert(place);
            }
            self.hook(place, target, work);
        }
    }

    /// Each correction, the newest first, belongs to the nearest edited message before it that says the same and has none
    /// yet. One of a message that was edited again stays a row, for the other person still has it.
    fn fold_corrections(&mut self, work: &mut Work) {
        let mine: Vec<Place> = self.all.iter().rev().filter(|(place, it)| !place.0 && it.row.said.edits()).map(|it| *it.0).collect();
        let mut taken = HashSet::new();
        for (i, place) in mine.iter().enumerate() {
            let held = &self.all[place];
            let says = |other: &Said, words| units::trim(&other.words) == words || units::trim(sent_with(&other.words).0) == words;
            let corrected = |it: &&Place| {
                let other = &self.all[it].row.said;
                other.edited && !taken.contains(*it) && held.row.said.corrects().is_some_and(|words| says(other, words))
            };
            let target = Some(&held.reads).filter(|it| matches!(it, Reads::Correction)).and_then(|_| mine[i + 1..].iter().find(corrected)).copied();
            taken.extend(target);
            if held.on != target {
                self.unhook(*place, work);
                if let Some(target) = target {
                    self.hook(*place, target, work);
                }
                work.again_from(*place);
            }
        }
    }

    /// The message that a tip or a reaction is about: the nearest before it with the words it quotes, or with a file where it
    /// is to a picture. What is itself put on another is none, nor is a tip to a tip.
    fn target(&self, place: Place) -> Option<Place> {
        let (Reads::Tip { quote, .. } | Reads::Reaction { quote, .. }) = &self.all[&place].reads else { return None };
        let tip = matches!(self.all[&place].reads, Reads::Tip { .. });
        let named = |it: &Held| match quote {
            None => it.row.said.files,
            Some(quote) => {
                let forms = it.forms.get_or_init(|| Forms::of(&it.row.said.words));
                if tip { forms.named_by(quote) } else { forms.said_by(quote) }
            }
        };
        let open = |it: &Held| it.on.is_none() && !(tip && matches!(it.reads, Reads::Tip { .. }));
        self.all.range(..place).rev().take(LOOK_BACK).find(|(_, it)| open(it) && named(it)).map(|it| *it.0)
    }

    fn hook(&mut self, place: Place, target: Place, work: &mut Work) {
        if let Some(it) = self.all.get_mut(&place) {
            it.on = Some(target);
        }
        if let Some(it) = self.all.get_mut(&target) {
            it.under.insert(place);
        }
        work.touched.extend([place, target]);
    }

    fn unhook(&mut self, place: Place, work: &mut Work) {
        let Some(target) = self.all.get_mut(&place).and_then(|it| it.on.take()) else { return };
        if let Some(it) = self.all.get_mut(&target) {
            it.under.remove(&place);
        }
        work.touched.extend([place, target]);
    }

    /// Makes the rows again of what was touched, and of those next to it.
    fn remake(&mut self, touched: &BTreeSet<Place>) {
        let newest = self.shown(..).rfind(|(_, it)| it.row.said.mine() && !it.row.said.line).map(|it| *it.0);
        let had = std::mem::replace(&mut self.newest_mine, newest);
        let mut again: BTreeSet<Place> = had.into_iter().chain(newest).filter(|_| had != newest).collect();
        // Up to where the rows next to those before were looked for: however many without a row lie together, none is passed
        // twice.
        let mut upto = START;
        for place in touched.iter().copied() {
            if upto > place {
                continue;
            }
            again.extend(self.shown(upto..place).next_back().map(|it| *it.0));
            again.insert(place);
            upto = self.shown((Excluded(place), Unbounded)).next().map_or(END, |it| *it.0);
            again.insert(upto);
        }
        for place in again {
            let Some(held) = self.all.get(&place).filter(|it| it.on.is_none()) else { continue };
            let look = self.look(place, held);
            if look == held.row.look && held.row.rev > 0 {
                continue;
            }
            self.rev += 1;
            if let Some(held) = self.all.get_mut(&place) {
                held.row.look = look;
                held.row.rev = self.rev;
            }
        }
    }

    fn look(&self, place: Place, held: &Held) -> Look {
        let said = &held.row.said;
        let older = self.shown(..place).next_back().map(|it| &it.1.row.said);
        let newer = self.shown((Excluded(place), Unbounded)).next().map(|it| &it.1.row.said);
        let last = !said.line && !newer.is_some_and(|it| self.goes_on(said, it));
        let under = || held.under.iter().filter_map(|it| self.all.get_key_value(it));
        let tip = |(place, it): (&Place, &Held)| match &it.reads {
            Reads::Tip { id, amount, .. } if self.tips.get(id) == Some(place) => {
                Some(Tip { id: id.clone(), by: it.row.said.by().into(), amount: *amount })
            }
            _ => None,
        };
        Look {
            day: older.is_none_or(|it| it.day != said.day),
            first: !said.line && !older.is_some_and(|it| self.goes_on(it, said)),
            last,
            new: self.is_new(said),
            status: self.status(place, said, last),
            corrected: under().any(|(_, it)| matches!(it.reads, Reads::Correction)),
            reactions: reactions(said, under().map(|it| it.1)),
            tips: under().filter_map(tip).collect(),
        }
    }

    fn is_new(&self, said: &Said) -> bool {
        self.new.as_ref().is_some_and(|it| it.as_ref() == Some(&said.key))
    }

    /// Whether `next` goes on where the same person left off with `said`. How long after it may be differs by how the chat
    /// is drawn.
    fn goes_on(&self, said: &Said, next: &Said) -> bool {
        let (within, one_day) = match self.kind {
            Kind::Texts | Kind::Friend => (3 * MINUTE - 1, true),
            Kind::Network if !next.flat => (11 * MINUTE - 1, false),
            Kind::Network | Kind::Space => (5 * MINUTE, true),
            Kind::Thread => (5 * MINUTE - 1, false),
        };
        let same = (said.mine(), &said.via, said.flat) == (next.mine(), &next.via, next.flat) && (said.mine() || said.who == next.who);
        let split = one_day && said.day != next.day || self.kind == Kind::Network && next.flat && self.is_new(next);
        same && !split && !said.line && !next.line && said.at.abs_diff(next.at) <= within.unsigned_abs()
    }

    fn status(&self, place: Place, said: &Said, last: bool) -> Option<Status> {
        let newest = self.newest_mine == Some(place) && matches!(self.kind, Kind::Texts | Kind::Friend);
        match said.stage {
            _ if said.line => None,
            Stage::Failed => Some(Status::Failed),
            Stage::Waiting => Some(Status::Waiting),
            Stage::Sending if newest => Some(Status::Time),
            Stage::Sent | Stage::Delivered | Stage::Read if newest => Some(Status::Stage),
            _ => (last && !said.flat).then_some(Status::Time),
        }
    }

    /// What plays: the latest reaction that is an effect and just came, and then the newest message, where that just came.
    fn play(&mut self, touched: &BTreeSet<Place>, came: &[Place], now: i64, news: &mut News) {
        let mut latest: Option<(i64, Effect, &str)> = None;
        for held in touched.iter().filter_map(|it| self.all.get(it)).filter(|it| it.on.is_none()) {
            let said = &held.row.said;
            for it in &held.row.look.reactions {
                let Some(effect) = Effect::of_reaction(&it.emoji) else { continue };
                let first = self.played.insert((said.key.clone(), it.by.clone(), it.emoji.clone()));
                if first && it.at.abs_diff(now) <= JUST_NOW && latest.is_none_or(|had| had.0 <= it.at) {
                    latest = Some((it.at, effect, &said.words));
                }
            }
        }
        news.play.extend(latest.map(|(_, effect, words)| (effect, sent_with(words).0.into())));
        let newest = self.shown(..SENDS).next_back().filter(|(place, _)| self.opened && came.contains(place));
        if let Some((_, held)) = newest.filter(|(_, it)| !it.row.said.line && it.row.said.stage != Stage::Failed) {
            let words = &held.row.said.words;
            news.fresh = Some(held.row.key.clone());
            news.play.extend(Effect::of_message(words).map(|effect| (effect, sent_with(words).0.into())));
        }
    }
}

/// The reactions on a message, as they were given: those sent as texts, one of each kind from one person, and those kept
/// with the message that are not among them.
fn reactions<'a>(said: &Said, texts: impl Iterator<Item = &'a Held>) -> Vec<Reaction> {
    let mut all = Vec::new();
    let mut given = HashMap::new();
    for one in texts {
        let Reads::Reaction { emoji, removed, .. } = &one.reads else { continue };
        let by = one.row.said.by();
        if let Some(at) = given.remove(&(person(by), emoji)) {
            all[at] = None;
        }
        if !removed {
            given.insert((person(by), emoji), all.len());
            all.push(Some(Reaction { emoji: emoji.clone(), by: by.into(), at: one.row.said.at, count: 1 }));
        }
    }
    let mut all: Vec<Reaction> = all.into_iter().flatten().collect();
    for kept in &said.reactions {
        if !all.iter().any(|it| it.emoji == kept.emoji && (kept.by == "?" || kept.by == it.by)) {
            all.push(kept.clone());
        }
    }
    all
}

/// Who that is: a number by its last ten digits, so that one written without its country is the same.
fn person(who: &str) -> Cow<'_, str> {
    let digits: String = who.chars().filter(char::is_ascii_digit).collect();
    if digits.is_empty() || who.chars().any(char::is_alphabetic) {
        return who.into();
    }
    digits[digits.len().saturating_sub(10)..].to_string().into()
}
