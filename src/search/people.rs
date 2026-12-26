//! Finds people: in the contacts of the phone and of every network, put together so that each is there once, and among
//! those who can be mentioned in a chat.
use super::query::{folded, words};
use crate::text::{is_gap, units};
use std::cmp::Reverse;
use std::collections::{HashMap, HashSet};

/// Someone in the phone's contacts, or a friend, whose address may be an `@username`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Phoned {
    pub address: String,
    pub name: Option<String>,
    pub photo: Option<String>,
    /// What the phone calls the number, as Mobile.
    pub label: Option<String>,
    pub is_friend: bool,
}

/// Someone in the contacts of a network.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Contact {
    pub network: String,
    pub id: String,
    pub name: String,
    pub number: Option<String>,
    pub handle: Option<String>,
    pub photo: Option<String>,
}

/// One person, with every way to write to them.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Someone<'a> {
    pub name: &'a str,
    /// What is shown under the name: a number, or an `@username`.
    pub number: Option<&'a str>,
    pub photo: Option<&'a str>,
    pub is_friend: bool,
    pub phoned: Option<&'a Phoned>,
    /// One on a network at most.
    pub contacts: Vec<&'a Contact>,
}

impl<'a> Someone<'a> {
    fn of(phoned: Option<&'a Phoned>, contacts: Vec<&'a Contact>) -> Self {
        let address = phoned.map(|it| &*it.address).filter(|it| !it.is_empty());
        let number = address.or_else(|| contacts.iter().find_map(|on| on.number.as_deref()));
        let photo = phoned.and_then(|it| it.photo.as_deref()).or_else(|| contacts.iter().find_map(|on| on.photo.as_deref()));
        let name = name_on_phone(phoned).or_else(|| contacts.iter().map(|on| &*on.name).find(|name| !units::trim(name).is_empty()));
        let name = name.or(number).unwrap_or("Someone");
        Self { name, number, photo, is_friend: phoned.is_some_and(|it| it.is_friend), phoned, contacts }
    }

    /// Where a text goes to them: any number of theirs, or the username of a friend.
    pub fn texted_at(&self) -> Option<&'a str> {
        self.number.filter(|number| !last_ten(number).is_empty() || self.is_friend && number.starts_with('@'))
    }
}

fn name_on_phone(phoned: Option<&Phoned>) -> Option<&str> {
    phoned.and_then(|it| it.name.as_deref()).map(units::trim).filter(|name| !name.is_empty())
}

fn digits(text: &str) -> String {
    text.chars().filter(char::is_ascii_digit).collect()
}

/// The last ten digits of a number, in which two ways to write it agree. Empty for what is too short to be one.
pub fn last_ten(number: &str) -> String {
    let digits = digits(number);
    if digits.len() < 7 { String::new() } else { digits[digits.len().saturating_sub(10)..].into() }
}

/// What was typed, where it is one whole international number, which a network can be asked for.
pub fn whole_number(typed: &str) -> Option<String> {
    let number: String = units::trim(typed).chars().filter(|&c| !is_gap(c) && !"().-".contains(c)).collect();
    let digits = number.strip_prefix('+').filter(|it| !it.starts_with('0') && (7..=15).contains(&it.len()))?;
    digits.bytes().all(|it| it.is_ascii_digit()).then_some(number)
}

/// A name as two ways to write it agree.
fn plain(name: &str) -> String {
    words(&folded(name)).collect::<Vec<_>>().join(" ")
}

/// What names are sorted by: their small letters, as Dart orders them.
fn placed(name: &str) -> Vec<u16> {
    folded(name).encode_utf16().collect()
}

/// Everyone in the contacts, once each: those of the phone as they came, then the rest by name. Two contacts are one person
/// where their numbers agree, or their names, where these are of two words or more and nobody else's. Two on one network
/// never are, nor two whose numbers differ.
pub fn gather<'a>(phone: &'a [Phoned], contacts: &'a [Contact]) -> Vec<Someone<'a>> {
    let mut people: Vec<Someone> = phone.iter().map(|it| Someone::of(Some(it), Vec::new())).collect();
    let mut by_number: HashMap<String, usize> = HashMap::new();
    let mut by_name = Names::default();
    for (at, it) in phone.iter().enumerate() {
        by_number.entry(last_ten(&it.address)).or_insert(at);
        by_name.add(people[at].name, at);
    }
    let mut same: HashMap<(&str, String), u32> = HashMap::new();
    for it in contacts {
        *same.entry((&it.network, plain(&it.name))).or_default() += 1;
    }
    for it in contacts {
        let number = last_ten(it.number.as_deref().unwrap_or_default());
        let numbered = by_number.get(&number).filter(|_| !number.is_empty()).copied();
        let found = numbered.or_else(|| {
            let name = plain(&it.name);
            let at = by_name.0.get(&name).copied().flatten()?;
            let theirs = last_ten(people[at].number.unwrap_or_default());
            let agree = number.is_empty() || theirs.is_empty() || theirs == number;
            (agree && same[&(&*it.network, name)] == 1).then_some(at)
        });
        let at = found.filter(|&at| people[at].contacts.iter().all(|on| on.network != it.network)).unwrap_or(people.len());
        if at == people.len() {
            people.push(Someone::default());
        }
        let Someone { phoned, contacts: mut on, .. } = std::mem::take(&mut people[at]);
        let had_name = !on.is_empty() || name_on_phone(phoned).is_some();
        on.push(it);
        people[at] = Someone::of(phoned, on);
        if !had_name {
            by_name.add(people[at].name, at);
        }
        by_number.entry(number).or_insert(at);
    }
    people[phone.len()..].sort_by_cached_key(|it| placed(it.name));
    for it in &mut people {
        it.contacts.sort_by_key(|on| ["telegram", "signal"].iter().position(|network| *network == on.network).unwrap_or(2));
    }
    people
}

/// Who has each name of two words or more. None for one that two have.
#[derive(Default)]
struct Names(HashMap<String, Option<usize>>);

impl Names {
    fn add(&mut self, name: &str, at: usize) {
        let name = plain(name);
        if name.contains(' ') {
            self.0.entry(name).and_modify(|had| *had = None).or_insert(Some(at));
        }
    }
}

/// Whether someone is among those a list is narrowed to: `all`, those of the `phone`, `friends`, or those of a network.
pub fn is_among(it: &Someone, whom: &str) -> bool {
    match whom {
        "all" => true,
        "phone" => it.phoned.is_some() && !it.number.is_some_and(|number| number.starts_with('@')),
        "friends" => it.is_friend,
        network => it.contacts.iter().any(|on| on.network == network),
    }
}

/// Friends by name, then everyone else as they came.
pub fn friends_first(people: &mut [Someone]) {
    people.sort_by_cached_key(|it| if it.is_friend { (false, placed(it.name)) } else { (true, Vec::new()) });
}

/// What was typed to find someone by.
pub struct Sought {
    query: String,
    digits: String,
}

impl Sought {
    pub fn new(typed: &str) -> Self {
        let query = folded(units::trim(typed));
        Self { digits: digits(&query), query }
    }

    /// By name, by three digits of a number or more, or by username. With `on_networks`, by all that a network knows them
    /// by too, which the name on the phone may hide.
    pub fn finds(&self, it: &Someone, on_networks: bool) -> bool {
        let named = |name: &str| folded(name).contains(&self.query);
        named(it.name)
            || it.number.is_some_and(|number| self.is_in(number) || number.starts_with('@') && named(number))
            || on_networks && it.contacts.iter().any(|on| self.finds_contact(on))
    }

    /// By name, by handle with its `@` or without, or by three digits of a number or more. Nothing typed finds nobody.
    pub fn finds_contact(&self, it: &Contact) -> bool {
        let handle = self.query.strip_prefix('@').unwrap_or(&self.query);
        !self.query.is_empty()
            && (folded(&it.name).contains(&self.query)
                || !handle.is_empty() && it.handle.as_ref().is_some_and(|it| folded(it).contains(handle))
                || it.number.as_ref().is_some_and(|it| self.is_in(it)))
    }

    fn is_in(&self, number: &str) -> bool {
        self.digits.len() >= 3 && digits(number).contains(&self.digits)
    }
}

/// The contacts as their page lists them. `friends` are those by username, who are added where nobody listed has theirs.
/// `on_phone` are the numbers the phone itself found for what was typed.
pub fn page<'a>(phone: &'a [Phoned], contacts: &'a [Contact], friends: &'a [Phoned], whom: &str, typed: &str, on_phone: &[&str]) -> Vec<Someone<'a>> {
    let mut people = gather(phone, contacts);
    let mut listed: HashSet<String> = people.iter().filter_map(|it| it.number).map(folded).collect();
    let more = friends.iter().filter(|it| listed.insert(folded(&it.address)));
    people.extend(more.map(|it| Someone { phoned: None, ..Someone::of(Some(it), Vec::new()) }));
    let sought = Sought::new(typed);
    people.retain(|it| {
        let found = match whom {
            _ if sought.query.is_empty() => true,
            "all" | "phone" | "friends" => {
                let by_phone = it.phoned.is_some() && it.number.is_some_and(|number| on_phone.contains(&number));
                by_phone || sought.finds(it, whom == "all")
            }
            network => it.contacts.iter().any(|on| on.network == network && sought.finds_contact(on)),
        };
        found && is_among(it, whom)
    });
    friends_first(&mut people);
    people
}

/// Someone who can be mentioned in a chat.
pub struct Member<'a> {
    pub id: &'a str,
    pub name: &'a str,
    pub username: &'a str,
    pub is_here: bool,
    /// When they last wrote in it, or 0.
    pub last: i64,
}

/// The places of the `most` that what is written after an `@` finds: those whose name begins with it, then those of whom
/// another word of the name or the username does, then, from two letters on, those that have it anywhere. Among these those
/// who are here, then who wrote last, then by name.
pub fn members(written: &str, among: &[Member], most: usize) -> Vec<usize> {
    let query = folded(written);
    let how = |it: &Member| {
        let (name, username) = (folded(it.name), folded(it.username));
        if name.is_empty() {
            None
        } else if name.starts_with(&query) {
            Some(0)
        } else if username.starts_with(&query) || name.split(' ').skip(1).any(|word| word.starts_with(&query)) {
            Some(1)
        } else {
            (units::length(&query) >= 2 && (name.contains(&query) || username.contains(&query))).then_some(2)
        }
    };
    let found = among.iter().enumerate().filter_map(|(at, it)| Some(((how(it)?, !it.is_here, Reverse(it.last), placed(it.name), it.id), at)));
    let mut found: Vec<_> = found.collect();
    found.sort();
    found.into_iter().take(most).map(|it| it.1).collect()
}
