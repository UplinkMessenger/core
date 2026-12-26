//! Chats marked as one person's, across networks. Every change is an entry of its own in one text, which each device of
//! the account joins with its own: the newest entry about a chat or a person is what counts, on whichever device it was
//! written. So taking a chat out is an entry too.
use crate::text::units;
use std::collections::HashMap;

/// Between two entries, and between the parts of one.
const ENTRY: char = '\u{1f}';
const PART: char = '\u{1e}';

#[derive(Clone, Default)]
pub struct Links {
    /// What each thing stands at, by when it was written in microseconds. In the order they were first written.
    all: Vec<Entry>,
}

#[derive(Clone, PartialEq)]
struct Entry {
    at: i64,
    /// `m:` and a chat's address, whose person it says; `v:` and a person, whose chosen chat it says.
    what: String,
    /// Empty for none.
    value: String,
}

impl Links {
    pub fn read(text: &str) -> Self {
        let mut it = Self::default();
        let mut places: HashMap<&str, usize> = HashMap::new();
        for entry in text.split(ENTRY) {
            let mut parts = entry.split(PART);
            let (Some(at), Some(what), Some(value), None) = (parts.next(), parts.next(), parts.next(), parts.next()) else { continue };
            let Ok(at) = units::trim(at).parse() else { continue };
            let entry = Entry { at, what: what.into(), value: value.into() };
            let place = *places.entry(what).or_insert(it.all.len());
            match it.all.get_mut(place) {
                // Of two written at one moment the larger value counts, so that every device settles on the same.
                Some(had) if (at, units::order(value, &had.value)) > (had.at, std::cmp::Ordering::Equal) => *had = entry,
                Some(_) => {}
                None => it.all.push(entry),
            }
        }
        it
    }

    /// The text of this and of what another device has, the same on both.
    pub fn joined(ours: &str, theirs: &str) -> String {
        let mut it = Self::read(&format!("{ours}{ENTRY}{theirs}"));
        it.all.sort_by(|a, b| a.at.cmp(&b.at).then_with(|| units::order(&a.what, &b.what)));
        it.text()
    }

    pub fn text(&self) -> String {
        let entries: Vec<_> = self.all.iter().map(|it| format!("{}{PART}{}{PART}{}", it.at, it.what, it.value)).collect();
        entries.join(&ENTRY.to_string())
    }

    fn at(&self, what: &str) -> Option<&Entry> {
        self.all.iter().find(|it| it.what == what && !it.value.is_empty())
    }

    /// The person a chat is linked to.
    pub fn person_of(&self, address: &str) -> Option<&str> {
        self.at(&format!("m:{address}")).map(|it| it.value.as_str())
    }

    /// Every person with a chat linked and their chats, in the order they were linked.
    pub fn people(&self) -> Vec<(&str, Vec<&str>)> {
        let mut linked: Vec<_> = self.all.iter().filter_map(|it| Some((it.at, it.what.strip_prefix("m:")?, it.value.as_str()))).collect();
        linked.sort_by_key(|it| it.0);
        let mut people: Vec<(&str, Vec<&str>)> = Vec::new();
        for (_, address, person) in linked.into_iter().filter(|it| !it.2.is_empty()) {
            match people.iter_mut().find(|it| it.0 == person) {
                Some(it) => it.1.push(address),
                None => people.push((person, vec![address])),
            }
        }
        people
    }

    pub fn members_of(&self, person: &str) -> Vec<&str> {
        self.people().into_iter().find(|it| it.0 == person).map(|it| it.1).unwrap_or_default()
    }

    /// The chat a person was last chosen to be written to on, and when that was.
    pub fn chosen(&self, person: &str) -> Option<(&str, i64)> {
        self.at(&format!("v:{person}")).map(|it| (it.value.as_str(), it.at))
    }

    /// Makes two chats one person's, with every chat that either was linked to. `new` is their name where neither was.
    /// Gives the person's.
    pub fn link(&mut self, address: &str, other: &str, new: &str, now: i64) -> String {
        let (one, two) = (self.person_of(address).map(str::to_owned), self.person_of(other).map(str::to_owned));
        let person = one.clone().or_else(|| two.clone()).unwrap_or_else(|| new.into());
        let mut moving: Vec<String> = Vec::new();
        for (address, had) in [(address, &one), (other, &two)] {
            moving.extend((had.as_ref() != Some(&person)).then(|| address.into()));
        }
        moving.extend(two.iter().filter(|two| **two != person).flat_map(|two| self.members_of(two)).map(str::to_owned));
        let mut written: Vec<(String, &str)> = Vec::new();
        for address in moving {
            let what = format!("m:{address}");
            if written.iter().all(|had| had.0 != what) {
                written.push((what, &person));
            }
        }
        self.write(written, now);
        person
    }

    /// Takes a chat from the person it is linked to. A person left with one chat is nobody else, so that is let go too.
    pub fn unlink(&mut self, address: &str, now: i64) {
        let Some(person) = self.person_of(address) else { return };
        let rest: Vec<_> = self.members_of(person).into_iter().filter(|it| *it != address).collect();
        let mut written = vec![(format!("m:{address}"), "")];
        if rest.len() < 2 {
            written.extend(rest.iter().map(|it| (format!("m:{it}"), "")));
            written.push((format!("v:{person}"), ""));
        }
        self.write(written, now);
    }

    /// Every chat of a person on its own again.
    pub fn separate(&mut self, person: &str, now: i64) {
        let written = self.members_of(person).into_iter().map(|it| format!("m:{it}")).chain([format!("v:{person}")]);
        self.write(written.map(|what| (what, "")).collect(), now);
    }

    /// The person is written to on this chat from now on. Written anew though it was the last choice too: a newer message
    /// in another chat outdoes a choice made before it.
    pub fn choose(&mut self, person: &str, address: &str, now: i64) {
        self.write(vec![(format!("v:{person}"), address)], now);
    }

    /// Each entry has a later time than every one before it, whatever the clock says: the first chat linked gives the
    /// person their name and picture on every device.
    fn write(&mut self, changes: Vec<(String, &str)>, now: i64) {
        let last = self.all.iter().map(|it| it.at).max().unwrap_or(i64::MIN);
        let mut at = now.max(last.saturating_add(1));
        for (what, value) in changes {
            let entry = Entry { at, what, value: value.into() };
            match self.all.iter_mut().find(|had| had.what == entry.what) {
                Some(had) => *had = entry,
                None => self.all.push(entry),
            }
            at = at.saturating_add(1);
        }
    }
}
