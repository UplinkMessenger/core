//! Requests and replies about devices. The screen keeps an immediate copy of the questions waiting for an answer.
use super::access::EntryDevice;
use super::devices::{self, Asking, Check, Device, Kind, SignIns, Standing};
use super::strangers::Strangers;
use super::words::Words;
use crate::json;
use crate::json::Json;
use crate::signed::tidy_username;
use crate::{calls, names, wire};

names! {
    pub enum RosterRequest { List, Add, Remove, WasNotMe, Delete, Leave, Seed }
    pub enum RosterState { Listed, ListAgain, AskAgain, Moved, Removed, Off, Unknown }
}
wire! {
    pub struct RosterReply {
        pub state: RosterState,
        pub value: String,
    }
    pub struct RosterDevice {
        pub id: String, pub name: String, pub platform: String, pub since: String, pub seen: String, pub hub: String, pub here: bool,
    }
    pub struct EntryAsk {
        pub request: String, pub by: String, pub name: String, pub platform: String, pub at: i64, pub until: Option<i64>,
    }
    pub struct EntryAnswer {
        pub request: String, pub yes: bool,
    }
    pub struct EntryWaiting {
        pub asks: Vec<EntryAsk>, pub answered: Vec<EntryAnswer>,
    }
    pub struct SiblingHeard {
        pub hub: String, pub made: i64,
    }
    pub struct SiblingsSeen {
        pub kept: String, pub linked: Option<String>, pub warned: Vec<String>, pub warnings: Vec<String>, pub wants_list: bool,
    }
}

impl EntryAsk {
    fn asking(self) -> Asking {
        Asking { request: self.request, by: self.by, name: self.name, platform: self.platform, at: self.at, until: self.until }
    }
    fn of(it: &Asking) -> Self {
        Self { request: it.request.clone(), by: it.by.clone(), name: it.name.clone(), platform: it.platform.clone(), at: it.at, until: it.until }
    }
}

calls! {
    now {
        pub fn entry_code(request: &str, by: &str) -> String { super::entry::code_of(request, by) }
        pub fn entry_text(username: &str, number: &str) -> String {
            json!({"dir": "acct-text", "name": tidy_username(username), "number": number}).to_string()
        }
        pub fn entry_waiting(was: EntryWaiting, said: Option<&str>, address: Option<&str>, over: Option<&str>, now: i64) -> EntryWaiting {
            let mut it = SignIns {
                asking: was.asks.into_iter().map(EntryAsk::asking).collect(),
                answered: was.answered.into_iter().map(|one| (one.request, one.yes)).collect(),
            };
            if let Some(said) = said.and_then(Json::read) { it.heard(&said, address, now); }
            if let Some(over) = over { it.over(over); }
            let asks = it.waiting(now).map(EntryAsk::of).collect();
            let answered = it.answered.into_iter().map(|(request, yes)| EntryAnswer { request, yes }).collect();
            EntryWaiting { asks, answered }
        }
        pub fn entry_approve(ask: EntryAsk, address: &str, yes: bool, at: i64) -> String {
            ask.asking().words_to_answer(address, yes, at)
        }
        pub fn entry_answer(ask: EntryAsk, address: &str, yes: bool, at: i64, signature: &[u8]) -> String {
            ask.asking().answer(address, yes, at, signature).to_string()
        }
        pub fn roster_number() -> String { devices::new_number() }
        pub fn roster_hello(address: &str, number: &str, hub: &str) -> String { devices::hello(address, number, hub).to_string() }
        pub fn roster_vouched(said: &str) -> Option<String> { devices::vouched(&Json::read(said)?) }
        pub fn roster_removed(proof: &str, address: &str, number: &str, joined: i64) -> bool {
            Json::read(proof).is_some_and(|it| devices::is_removed(&it, address, number, joined))
        }
        pub fn roster_list(said: &str, mine: &str) -> Vec<RosterDevice> {
            Device::read_list(&Json::read(said).unwrap_or_default()).into_iter().map(|it| RosterDevice {
                here: it.number == mine, id: it.number, name: it.name, platform: it.platform, since: it.since, seen: it.seen, hub: it.hub
            }).collect()
        }
        /// Decides whether this device is still listed, including a number from a start over cut short.
        pub fn roster_check(said: &str, address: &str, number: &str, hub: &str, joined: i64, browser: bool, standalone: bool, recovery: Option<&str>) -> RosterReply {
            use RosterState::*;
            let kind = if browser { Kind::Browser } else if standalone { Kind::Own } else { Kind::Phone };
            let before = recovery.and_then(|text| super::afresh::number_before(text, address));
            let mut check = Check { kind, address: address.into(), number: number.into(), hub: hub.into(), joined, before };
            let (state, value) = match check.heard(&Json::read(said).unwrap_or_default()) {
                Err(ask) => (AskAgain, ask.to_string()),
                Ok(Standing::In { list: Some(number) }) => (ListAgain, number),
                Ok(Standing::In { list: None }) => (Listed, String::new()),
                Ok(Standing::Moved(moved)) => (Moved, moved.to_string()),
                Ok(Standing::Removed) => (Removed, String::new()),
                Ok(Standing::Off) => (Off, String::new()),
                Ok(Standing::Unknown) => (Unknown, String::new()),
            };
            RosterReply { state, value }
        }

        /// An observation of the account's other devices, by their hub names. None for a list means it was not read.
        pub fn siblings_seen(here: &str, kept: &str, linked: &str, now: i64, heard: Vec<SiblingHeard>, listed: Vec<String>, look: bool, mine: Option<&str>, paired: Option<&str>) -> SiblingsSeen {
            let mut it = Strangers::new(here, kept, linked, now);
            let linked = paired.and_then(|hub| it.linked(hub, now));
            if let Some(hub) = mine { it.is_mine(hub); }
            let heard: Vec<_> = heard.into_iter().map(|it| (it.hub, it.made)).collect();
            let listed = listed.into_iter().map(|hub| Device { hub, ..Device::default() }).collect();
            it.listed(listed, now.saturating_sub(crate::time::HOUR));
            let wants_list = it.wants_list(&heard, now);
            let warnings = if look { it.look(&heard, now) } else { vec![] };
            let warned = it.warned().into_iter().map(Into::into).collect();
            SiblingsSeen { kept: it.seen(), linked, warned, warnings, wants_list }
        }
    }
    aside {
        /// A signed request by a device that is still in this account. Leave is also possible without its words.
        pub fn roster_ask(what: RosterRequest, device: EntryDevice, words: Option<&str>, address: &str, number: &str, now: i64) -> Option<String> {
            use RosterRequest::*;
            if what == Leave && words.is_none() { return Some(devices::leave(address, number).to_string()); }
            let keys = Words::read(words?)?.keys();
            if keys.address() != address { return None; }
            let me = device.me();
            let ask = match what {
                List => devices::list(&keys, &me.by, now),
                Add => devices::add(&keys, &me, number, now),
                Remove | Leave => devices::remove(&keys, &me.by, number, now),
                WasNotMe => devices::was_not_me(&keys, &me.by, number, now),
                Delete => devices::delete(&keys, &me.by, now),
                Seed => keys.ask("acct-seed", "seed", &me.by, Default::default(), now),
            };
            Some(ask.to_string())
        }
    }
}
