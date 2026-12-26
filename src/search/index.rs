//! Finds messages among all that this device holds: by what they say, who wrote them, where and when.
//!
//! Whoever has messages makes each of its chats known here ([`Index::chat`]) and says what comes, changes and goes in them.
//! What was there before is read some at a time ([`Index::to_read`]), from the beginning again where nothing is kept. A chat
//! that may not be found any more, as one that was hidden, locked or deleted, is let go of whole ([`Index::forget`]), and
//! whatever still comes from it is not taken.
use super::query::{Field, Filter, Today, folded, id, words};
use super::rows::Asked;
use super::saved::Library;
use super::shelf::{About, Chat, Memory, Person, Row, Shelf};
use crate::json;
use crate::strangers::sign_in_code;
use crate::text::{is_gap, units};
use memchr::memmem::Finder;
use std::cmp::{Ordering, Reverse};
use std::collections::{HashMap, HashSet};

/// How many messages from before are read in a turn, and how long the app then has for other things.
pub const SOME: usize = 300;
const PAUSE: i64 = 30;

/// A message as its source has it.
#[derive(Clone, Copy, Default)]
pub struct Message<'a> {
    /// What its source knows it by. It is put again under this where it changes.
    pub key: &'a str,
    pub at: i64,
    /// The address of who wrote it: `self` for the person, empty where it is not known. And the name they have there.
    pub who: &'a str,
    pub name: &'a str,
    pub text: &'a str,
    /// The names of its files, with a gap between them.
    pub files: &'a str,
    pub has_file: bool,
    pub has_image: bool,
    pub is_draft: bool,
    /// Whether it is none that a saved search may take: one that was not sent, or tells of someone who joined.
    pub is_apart: bool,
}

/// What is so of a message, each in a bit of its own. The last two depend on how far its chat was read.
const FILE: u8 = 1;
const IMAGE: u8 = 2;
const LINK: u8 = 4;
const DRAFT: u8 = 8;
const OWN: u8 = 16;
const APART: u8 = 32;
const READ: u8 = 64;
const UNREAD: u8 = 128;

/// The filters that go by one of them.
const MARKED: [(Field, &str, u8); 6] = [
    (Field::Has, "file", FILE),
    (Field::Has, "image", IMAGE),
    (Field::Has, "link", LINK),
    (Field::Status, "draft", DRAFT),
    (Field::Status, "read", READ),
    (Field::Status, "unread", UNREAD),
];

pub struct Index {
    shelf: Box<dyn Shelf>,
    chats: Vec<Chat>,
    /// When messages from before were last read.
    read_at: i64,
}

impl Index {
    #[cfg(not(target_family = "wasm"))]
    pub fn in_database(database: crate::database::Database) -> Self {
        Self::over(super::database::Shelved(database))
    }
    pub fn in_memory() -> Self {
        Self::over(Memory::default())
    }
    fn over(mut shelf: impl Shelf + 'static) -> Self {
        let mut chats = shelf.chats();
        chats.sort_by_key(|it| it.id);
        Self { shelf: Box::new(shelf), chats, read_at: 0 }
    }

    fn known(&self, source: i64, name: &str) -> Option<&Chat> {
        self.chats.iter().find(|it| it.source == source && it.name == name)
    }

    /// Makes a chat known, or says what is so of it now. Its messages from before are then to be read.
    pub fn chat(&mut self, source: i64, name: &str, about: About) {
        match self.chats.iter_mut().find(|it| it.source == source && it.name == name) {
            Some(it) if it.about == about => {}
            Some(it) => {
                it.about = about;
                self.shelf.change(it);
            }
            None => {
                let mut it = Chat { id: 0, source, name: name.into(), about, next: Some(String::new()) };
                it.id = self.shelf.add(&it);
                self.chats.push(it);
            }
        }
    }
    /// Every chat that is known of a source, for it to let go of those it has no more.
    pub fn chats(&self, source: i64) -> impl Iterator<Item = &str> {
        self.chats.iter().filter(move |it| it.source == source).map(|it| &*it.name)
    }
    pub fn forget(&mut self, source: i64, name: &str) {
        if let Some(at) = self.chats.iter().position(|it| it.source == source && it.name == name) {
            self.shelf.forget(self.chats.remove(at).id);
        }
    }

    /// Takes messages that came or were changed. One that says nothing and has no file is taken out.
    pub fn put(&mut self, source: i64, chat: &str, messages: &[Message], library: &Library) {
        let Some(chat) = self.chats.iter().find(|it| it.source == source && it.name == chat) else { return };
        let mut people = HashMap::new();
        for it in messages {
            if units::trim(it.text).is_empty() && !it.has_file {
                self.shelf.take_out(chat.id, it.key);
                continue;
            }
            let mut person = || self.shelf.person(chat.id, it.who, it.name);
            let who = if it.name.is_empty() { 0 } else { *people.entry((it.who, it.name)).or_insert_with(&mut person) };
            let known = (!library.is_empty()).then(|| chat.id_of(it.key, it.text, it.at)).filter(|id| library.has(id));
            let (said, files) = (&*folded(it.text), &*folded(it.files));
            self.shelf.put(chat.id, &Row { key: it.key, at: it.at, who, marks: it.marks(said), said, files, known: known.as_deref() });
        }
    }
    pub fn take_out(&mut self, source: i64, chat: &str, key: &str) {
        if let Some(chat) = self.known(source, chat).map(|it| it.id) {
            self.shelf.take_out(chat, key);
        }
    }
    /// Gives everyone at an address in a chat the name they have now.
    pub fn rename(&mut self, source: i64, chat: &str, who: &str, name: &str) {
        if let Some(chat) = self.known(source, chat).map(|it| it.id) {
            self.shelf.rename(chat, who, name);
        }
    }
    /// Says what a message is known by in the library, where that has just taken it.
    pub fn know(&mut self, source: i64, chat: &str, key: &str, id: Option<&str>) {
        if let Some(chat) = self.known(source, chat).map(|it| it.id) {
            self.shelf.know(chat, key, id);
        }
    }

    /// The first chat with messages from before that are not here, by its source and name, and where its source is to go on:
    /// from the beginning where that is empty. [`SOME`] of them are then given to [`Index::read`].
    pub fn to_read(&self) -> Option<(i64, &str, &str)> {
        self.chats.iter().find_map(|it| Some((it.source, &*it.name, it.next.as_deref()?)))
    }
    /// When to go on with that.
    pub fn wake(&self) -> Option<i64> {
        self.to_read().map(|_| self.read_at + PAUSE)
    }
    /// Takes some of them, and where the source goes on. None after the last.
    pub fn read(&mut self, source: i64, chat: &str, messages: &[Message], next: Option<&str>, library: &Library, now: i64) {
        self.put(source, chat, messages, library);
        self.read_at = now;
        if let Some(it) = self.chats.iter_mut().find(|it| it.source == source && it.name == chat) {
            // A source that comes no further is at its end.
            it.next = next.filter(|next| it.next.as_deref() != Some(next)).map(Into::into);
            self.shelf.change(it);
        }
    }

    /// What a message that was found is known by in the library, given what it says as its source has it.
    pub fn id_of(&self, found: &Found, text: &str) -> Option<String> {
        self.known(found.source, &found.chat).map(|chat| chat.id_of(&found.key, text, found.at))
    }

    /// Begins to look for messages, of which the `most` best are given.
    pub fn find(&self, wanted: &Wanted, library: &Library, today: &Today, most: usize) -> Look {
        self.look(wanted, None, library, today, most)
    }
    /// Begins to count what a search would find with each value of a field, instead of those asked for of that field.
    pub fn count(&self, wanted: &Wanted, field: Field, library: &Library, today: &Today) -> Look {
        self.look(wanted, Some(field), library, today, 0)
    }
    fn look(&self, wanted: &Wanted, counting: Option<Field>, library: &Library, today: &Today, most: usize) -> Look {
        Look {
            text: folded(units::trim(wanted.text)),
            only: Only::new(wanted, counting, library, today),
            counting,
            today: *today,
            most,
            chats: self.chats.iter().rev().map(|it| it.id).collect(),
            after: String::new(),
            writers: None,
            must: Vec::new(),
            found: Vec::new(),
            floor: (0, i64::MIN),
            total: 0,
            counts: HashMap::new(),
        }
    }

    /// Goes on with it through no more than `most` messages, and says whether that was all.
    pub fn go_on(&mut self, look: &mut Look, most: usize) -> bool {
        let text = look.text.clone();
        let asked = Asked::new(&text, words(&text));
        let mut left = most;
        while let Some(id) = look.chats.last() {
            // They are in the order of their ids: a new one has the highest.
            let chat = self.chats.binary_search_by_key(id, |it| it.id).ok().map(|at| &self.chats[at]);
            if let Some(chat) = chat.filter(|chat| look.writers.is_some() || look.enter(chat, &asked, || self.shelf.people(chat.id))) {
                let must: Vec<_> = look.must.iter().map(|at| &asked.words()[*at]).collect();
                let may = |said: &[u8], files: &[u8]| must.iter().all(|word| word.find(said).is_some() || word.find(files).is_some());
                let after = std::mem::take(&mut look.after);
                let (seen, last) = self.shelf.each(chat.id, &after, left, &may, &mut |row| look.see(chat, &asked, row));
                if seen == left {
                    look.after = last;
                    return false;
                }
                left -= seen;
            }
            look.chats.pop();
            look.writers = None;
        }
        true
    }

    pub fn commit(&mut self) {
        self.shelf.commit();
    }
}

impl Chat {
    /// What a message of it is known by in the library.
    fn id_of(&self, key: &str, text: &str, at: i64) -> String {
        id(json!([&*self.about.place, "message", if self.about.by_words { text } else { key }, at]))
    }
}

impl Message<'_> {
    fn marks(&self, said: &str) -> u8 {
        let marks = [
            (self.has_file, FILE),
            (self.has_image, IMAGE),
            (has_link(said), LINK),
            (self.is_draft, DRAFT),
            (self.who == "self", OWN),
            // A code to sign in with is not for keeping.
            (self.is_apart || sign_in_code(self.text).is_some(), APART),
        ];
        marks.iter().filter(|it| it.0).map(|it| it.1).sum()
    }
}

fn has_link(said: &str) -> bool {
    let goes_on = |start: &str| said.match_indices(start).any(|(at, _)| said[at + start.len()..].starts_with(|c| !is_gap(c)));
    ["http://", "https://", "www."].into_iter().any(goes_on)
}

/// What is looked for.
#[derive(Clone, Copy, Default)]
pub struct Wanted<'a> {
    pub text: &'a str,
    /// A message has any of the values of a field, and of every field.
    pub filters: &'a [Filter],
    /// The one place to look in.
    pub scope: Option<&'a str>,
    /// What came before, or then, is not looked for.
    pub after: Option<i64>,
    /// Only messages the library knows by these.
    pub among: Option<&'a HashSet<String>>,
}

/// A message that was found.
#[derive(Clone, Debug, PartialEq)]
pub struct Found {
    pub source: i64,
    pub chat: String,
    pub key: String,
    pub at: i64,
    /// Who wrote it, by their address.
    pub who: String,
    pub is_apart: bool,
    /// What the library knows it by, where it has it or had it once.
    pub known: Option<String>,
    /// How well it answers, as [`super::rows::Matching::Ranked`] has it.
    pub score: u8,
    /// What else decides between two.
    said: String,
    place: i64,
}

impl Found {
    fn before(&self, other: &Self) -> Ordering {
        let by_words = || units::order(&self.said, &other.said);
        let newest = (Reverse(self.score), Reverse(self.at)).cmp(&(Reverse(other.score), Reverse(other.at)));
        newest.then_with(by_words).then_with(|| (self.place, &self.key).cmp(&(other.place, &other.key)))
    }
}

/// How many messages have a value.
#[derive(Clone, Debug, Default)]
pub struct Count {
    /// What a filter has for the value, and what it is called where that is not the app's own word.
    pub id: String,
    pub label: String,
    pub count: usize,
    /// The newest of them, four at most.
    pub newest: Vec<Found>,
}

/// A search on its way through the messages.
pub struct Look {
    text: String,
    only: Only,
    counting: Option<Field>,
    today: Today,
    most: usize,
    /// The chats that are left, the next one last. How far that was gone through, and who wrote in it.
    chats: Vec<i64>,
    after: String,
    writers: Option<HashMap<i64, Writer>>,
    /// The words typed that none of these names has, by their places. A message there must have them itself.
    must: Vec<usize>,
    found: Vec<Found>,
    /// What a message must answer as well as, to be among the best.
    floor: (u8, i64),
    total: usize,
    counts: HashMap<String, Count>,
}

/// What a search is narrowed to.
struct Only {
    ids: HashMap<Field, Vec<String>>,
    has: Option<u8>,
    status: Option<u8>,
    /// When it was written, from and to.
    from: i64,
    to: i64,
    scope: Option<String>,
    among: Option<HashSet<String>>,
    /// The person's own tags on a message, by what the library knows it by.
    tags: HashMap<String, Vec<Filter>>,
}

/// Someone who wrote in the chat that is looked through.
struct Writer {
    who: String,
    /// What a filter has for them, and what they are called.
    id: String,
    name: String,
    is_wanted: bool,
    /// The words typed that neither their name nor the chat's has, by their places.
    missing: Vec<usize>,
}

impl Only {
    fn new(wanted: &Wanted, counting: Option<Field>, library: &Library, today: &Today) -> Self {
        let mut ids: HashMap<_, Vec<String>> = HashMap::new();
        for it in wanted.filters.iter().filter(|it| Some(it.field) != counting) {
            ids.entry(it.field).or_default().push(it.id.clone());
        }
        let marks = |field| {
            let of = MARKED.iter().filter(|it| it.0 == field);
            ids.get(&field).map(|ids| of.filter(|it| ids.iter().any(|id| id == it.1)).map(|it| it.2).sum())
        };
        // Between them these have no gap: yesterday ends where today begins, and all others go on to its end.
        let days = ids.get(&Field::When).map(|ids| ids.iter().filter_map(|id| today.range(id)).collect::<Vec<_>>());
        let from = days.as_ref().map_or(i64::MIN, |days| days.iter().map(|it| it.0).min().unwrap_or(i64::MAX));
        let to = days.map_or(i64::MAX, |days| days.iter().map(|it| it.1).max().unwrap_or(i64::MIN));
        let by_tag = counting == Some(Field::Tag) || ids.contains_key(&Field::Tag);
        let tagged = by_tag.then(|| library.tags.in_order()).into_iter().flatten();
        Self {
            has: marks(Field::Has),
            status: marks(Field::Status),
            from: from.max(wanted.after.map_or(i64::MIN, |after| after.saturating_add(1))),
            to,
            scope: wanted.scope.map(Into::into),
            among: wanted.among.cloned(),
            tags: tagged.map(|(id, labels)| (id.into(), labels.iter().map(|it| Filter::own_tag(it)).collect())).collect(),
            ids,
        }
    }

    fn has(&self, field: Field, id: &str) -> bool {
        self.ids.get(&field).is_none_or(|ids| ids.iter().any(|it| it == id))
    }
}

impl Look {
    /// Comes to a chat, unless nothing in it can be looked for.
    fn enter(&mut self, chat: &Chat, asked: &Asked, people: impl FnOnce() -> Vec<Person>) -> bool {
        let it = &chat.about;
        let (only, counting) = (&self.only, self.counting);
        let is_open =
            only.has(Field::Network, &it.network) && only.has(Field::Place, &it.place) && only.scope.as_ref().is_none_or(|at| *at == it.place);
        if !is_open && counting.is_none() {
            return false;
        }
        let by_writer = counting == Some(Field::From) || only.ids.contains_key(&Field::From);
        let nobody = Person { id: 0, who: String::new(), name: String::new() };
        let writer = |Person { id: number, who, name }| {
            let id = match &*who {
                "" | "self" => who.clone(),
                _ if by_writer => id(json!([&*it.network, it.account.clone(), &*who])),
                _ => String::new(),
            };
            let about = if name.is_empty() || name == it.title { folded(&it.title) } else { folded(&format!("{name} · {}", it.title)) };
            let missing = asked.words().iter().enumerate().filter(|(_, word)| word.find(about.as_bytes()).is_none()).map(|it| it.0);
            (number, Writer { is_wanted: only.has(Field::From, &id), missing: missing.collect(), who, id, name })
        };
        let writers: HashMap<_, _> = [nobody].into_iter().chain(people()).map(writer).collect();
        // A value that nothing is found with can be asked for too.
        let values: Vec<(&str, &str)> = match counting {
            Some(Field::Network) => vec![(&it.network, "")],
            Some(Field::Place) => vec![(&it.place, &it.title)],
            Some(Field::Tag) => it.tag.iter().map(|tag| (&**tag, "")).collect(),
            Some(Field::From) => writers.values().filter(|it| !it.id.is_empty()).map(|it| (&*it.id, &*it.name)).collect(),
            _ => Vec::new(),
        };
        for (id, label) in values {
            count_of(&mut self.counts, id, label);
        }
        self.must = (0..asked.words().len()).filter(|at| writers.values().all(|it| it.missing.contains(at))).collect();
        self.writers = Some(writers);
        is_open
    }

    /// Looks at a message, and keeps it or counts it where it answers.
    fn see(&mut self, chat: &Chat, asked: &Asked, row: &Row) {
        let (only, about) = (&self.only, &chat.about);
        let Some(writer) = self.writers.as_ref().and_then(|all| all.get(&row.who).or(all.get(&0))) else { return };
        let marks = row.marks
            | match row.marks {
                it if it & DRAFT != 0 => 0,
                it if it & OWN != 0 || row.at <= about.read_to => READ,
                _ => UNREAD,
            };
        let tags = row.known.and_then(|id| only.tags.get(id)).map_or(&[][..], |tags| tags);
        let is_wanted = writer.is_wanted
            && (only.from..only.to).contains(&row.at)
            && only.has.is_none_or(|it| it & marks != 0)
            && only.status.is_none_or(|it| it & marks != 0)
            && only.among.as_ref().is_none_or(|among| row.known.is_some_and(|id| among.contains(id)))
            && (tags.iter().any(|it| only.has(Field::Tag, &it.id)) || only.has(Field::Tag, about.tag.as_deref().unwrap_or_default()));
        if !is_wanted {
            return;
        }
        let words = asked.words();
        let in_text = |word: &Finder| word.find(row.files.as_bytes()).is_some() || words.len() > 1 && word.find(row.said.as_bytes()).is_some();
        let score = asked.score_in(row.said.as_bytes()).or_else(|| writer.missing.iter().all(|at| in_text(&words[*at])).then_some(1));
        let Some(score) = score else { return };
        self.total += 1;
        let found = || Found {
            source: chat.source,
            chat: chat.name.clone(),
            key: row.key.into(),
            at: row.at,
            who: writer.who.clone(),
            is_apart: marks & APART != 0,
            known: row.known.map(Into::into),
            score,
            said: row.said.into(),
            place: chat.id,
        };
        let Some(field) = self.counting else {
            if (score, row.at) >= self.floor {
                self.found.push(found());
                if self.found.len() >= self.most.saturating_mul(2) {
                    self.keep_best();
                }
            }
            return;
        };
        let values: Vec<(&str, &str)> = match field {
            Field::From => vec![(&writer.id, &writer.name)],
            Field::Place => vec![(&about.place, &about.title)],
            Field::Network => vec![(&about.network, "")],
            Field::Tag => about.tag.iter().map(|it| (&**it, "")).chain(tags.iter().map(|it| (&*it.id, &*it.label))).collect(),
            Field::When => self.today.found_by(row.at).map(|id| (id, "")).collect(),
            Field::Has | Field::Status => MARKED.iter().filter(|it| it.0 == field && it.2 & marks != 0).map(|it| (it.1, "")).collect(),
        };
        for (id, label) in values.into_iter().filter(|it| !it.0.is_empty()) {
            let count = count_of(&mut self.counts, id, label);
            count.count += 1;
            let place = count.newest.partition_point(|it| it.at >= row.at);
            if place < 4 {
                count.newest.insert(place, found());
                count.newest.truncate(4);
            }
        }
    }

    fn keep_best(&mut self) {
        if self.found.len() > self.most {
            self.found.select_nth_unstable_by(self.most, Found::before);
            self.found.truncate(self.most);
            self.floor = self.found.iter().map(|it| (it.score, it.at)).min().unwrap_or(self.floor);
        }
    }

    /// How many there are, and the best of them in order.
    pub fn found(mut self) -> (usize, Vec<Found>) {
        self.keep_best();
        self.found.sort_unstable_by(Found::before);
        (self.total, self.found)
    }

    /// Every value of the field that was counted, those that most messages have first.
    pub fn counts(self) -> Vec<Count> {
        let mut counts: Vec<_> = self.counts.into_values().collect();
        counts.sort_unstable_by(|a, b| b.count.cmp(&a.count).then_with(|| units::order(&a.label, &b.label)).then_with(|| a.id.cmp(&b.id)));
        counts
    }
}

/// The count of a value, begun where there is none yet.
fn count_of<'a>(counts: &'a mut HashMap<String, Count>, id: &str, label: &str) -> &'a mut Count {
    counts.entry(id.into()).or_insert_with(|| Count { id: id.into(), label: label.into(), ..Count::default() })
}
