//! Where what messages are found by stands: over a database ([`super::database`]), or over memory in a browser, where it is
//! made again each time the app starts.
use std::collections::{BTreeMap, HashMap};
use std::ops::Bound::{Excluded, Unbounded};

/// A chat whose messages can be found.
#[derive(Clone, Debug, PartialEq)]
pub struct Chat {
    pub id: i64,
    /// What has its messages, and what it is called there.
    pub source: i64,
    pub name: String,
    pub about: About,
    /// Where its source goes on to read those from before, from the beginning where that is empty. None once all were read.
    pub next: Option<String>,
}

/// What a chat is found by, and what a search is narrowed to it by.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct About {
    pub title: String,
    /// What a filter has for it.
    pub place: String,
    pub network: String,
    /// Which account there, where the network has any.
    pub account: Option<String>,
    /// The part of the chat list that it is in, where a search can be narrowed to that.
    pub tag: Option<String>,
    /// When the last message that was read was written.
    pub read_to: i64,
    /// Whether its messages are told apart by what they say, for want of keys that every source of them has.
    pub by_words: bool,
}

/// Someone who wrote in a chat, under a name.
pub struct Person {
    pub id: i64,
    /// Their address there. `self` for the person whose device it is, empty where it is not known.
    pub who: String,
    pub name: String,
}

/// What a message is found by.
#[derive(Clone, Copy)]
pub struct Row<'a> {
    pub key: &'a str,
    pub at: i64,
    /// The [`Person`] who wrote it, or 0.
    pub who: i64,
    pub marks: u8,
    /// What it says, and the names of its files, each in small letters.
    pub said: &'a str,
    pub files: &'a str,
    /// What it is known by in the library, where that has it.
    pub known: Option<&'a str>,
}

/// A quick look at the text of a message and the names of its files, before all else is read.
pub type May<'a> = &'a dyn Fn(&[u8], &[u8]) -> bool;

pub trait Shelf: Send {
    fn chats(&mut self) -> Vec<Chat>;
    /// Keeps a chat that is new, and gives the id it has from then on.
    fn add(&mut self, chat: &Chat) -> i64;
    fn change(&mut self, chat: &Chat);
    /// Lets go of a chat with all that is in it.
    fn forget(&mut self, chat: i64);

    fn people(&mut self, chat: i64) -> Vec<Person>;
    /// The id of someone under a name, given now where they have none.
    fn person(&mut self, chat: i64, who: &str, name: &str) -> i64;
    fn rename(&mut self, chat: i64, who: &str, name: &str);

    /// Keeps a message, in place of the one with its key.
    fn put(&mut self, chat: i64, row: &Row);
    fn take_out(&mut self, chat: i64, key: &str);
    fn know(&mut self, chat: i64, key: &str, known: Option<&str>);
    /// Goes through the messages of a chat whose keys come after one, `most` of them, and shows those whose text and files
    /// `may` be what is looked for. How many it went through, and the key of the last where these are `most`.
    fn each(&mut self, chat: i64, after: &str, most: usize, may: May, see: &mut dyn FnMut(&Row)) -> (usize, String);

    /// What was done since the last time is kept, all of it or none.
    fn commit(&mut self);
}

#[derive(Default)]
pub struct Memory {
    chats: HashMap<i64, Held>,
}

struct Held {
    chat: Chat,
    people: Vec<Person>,
    messages: BTreeMap<String, Message>,
}

struct Message {
    at: i64,
    who: i64,
    marks: u8,
    said: String,
    files: String,
    known: Option<String>,
}

impl Shelf for Memory {
    fn chats(&mut self) -> Vec<Chat> {
        self.chats.values().map(|it| it.chat.clone()).collect()
    }
    fn add(&mut self, chat: &Chat) -> i64 {
        let id = self.chats.keys().max().unwrap_or(&0) + 1;
        let chat = Chat { id, ..chat.clone() };
        self.chats.insert(id, Held { chat, people: Vec::new(), messages: BTreeMap::new() });
        id
    }
    fn change(&mut self, chat: &Chat) {
        if let Some(held) = self.chats.get_mut(&chat.id) {
            held.chat = chat.clone();
        }
    }
    fn forget(&mut self, chat: i64) {
        self.chats.remove(&chat);
    }

    fn people(&mut self, chat: i64) -> Vec<Person> {
        let people = self.chats.get(&chat).map_or(&[][..], |held| &held.people);
        people.iter().map(|it| Person { id: it.id, who: it.who.clone(), name: it.name.clone() }).collect()
    }
    fn person(&mut self, chat: i64, who: &str, name: &str) -> i64 {
        let Some(held) = self.chats.get_mut(&chat) else { return 0 };
        if let Some(had) = held.people.iter().find(|it| it.who == who && it.name == name) {
            return had.id;
        }
        let id = held.people.len() as i64 + 1;
        held.people.push(Person { id, who: who.into(), name: name.into() });
        id
    }
    fn rename(&mut self, chat: i64, who: &str, name: &str) {
        let people = self.chats.get_mut(&chat).map(|held| &mut held.people);
        people.into_iter().flatten().filter(|it| it.who == who).for_each(|it| it.name = name.into());
    }

    fn put(&mut self, chat: i64, row: &Row) {
        let Some(held) = self.chats.get_mut(&chat) else { return };
        let (said, files, known) = (row.said.into(), row.files.into(), row.known.map(Into::into));
        held.messages.insert(row.key.into(), Message { at: row.at, who: row.who, marks: row.marks, said, files, known });
    }
    fn take_out(&mut self, chat: i64, key: &str) {
        self.chats.get_mut(&chat).and_then(|held| held.messages.remove(key));
    }
    fn know(&mut self, chat: i64, key: &str, known: Option<&str>) {
        if let Some(message) = self.chats.get_mut(&chat).and_then(|held| held.messages.get_mut(key)) {
            message.known = known.map(Into::into);
        }
    }
    fn each(&mut self, chat: i64, after: &str, most: usize, may: May, see: &mut dyn FnMut(&Row)) -> (usize, String) {
        let messages = self.chats.get(&chat).map(|held| held.messages.range::<str, _>((Excluded(after), Unbounded)));
        let (mut seen, mut last) = (0, String::new());
        for (key, it) in messages.into_iter().flatten().take(most) {
            seen += 1;
            if seen == most {
                last.clone_from(key);
            }
            if may(it.said.as_bytes(), it.files.as_bytes()) {
                let (said, files, known) = (&*it.said, &*it.files, it.known.as_deref());
                see(&Row { key, at: it.at, who: it.who, marks: it.marks, said, files, known });
            }
        }
        (seen, last)
    }

    fn commit(&mut self) {}
}
