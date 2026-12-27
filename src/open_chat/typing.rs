//! Who is typing, in the order they began. An indication is never kept.
use crate::running::Core;
use crate::time::SECOND;
use crate::{calls, wire};
use std::collections::HashMap;

const STALE: u64 = (30 * SECOND) as u64;
const WAKE: &str = "chat typing";

#[derive(Default)]
pub(super) struct Typing(HashMap<String, Vec<WhoTypes>>);

wire! {
    pub struct WhoTypes {
        pub who: String,
        pub until: i64,
    }
    pub struct TypingSignal {
        pub who: String,
        pub on: bool,
        pub at: Option<i64>,
    }
}

calls! {
    now {
        /// A chat handed over by a host that reads the typing line synchronously.
        /// Without a new signal this just lets elapsed indications expire.
        pub fn typing_active(people: Vec<WhoTypes>, signal: Option<TypingSignal>, now: i64, life: i64) -> Vec<WhoTypes> {
            let mut people = people;
            heard(&mut people, signal, now, life);
            people
        }
        /// Whether the typing indicator in a composer is due again.
        pub fn typing_say(has_words: bool, last_on: Option<i64>, now: i64) -> Option<bool> {
            match (has_words, last_on) {
                (true, Some(at)) if now.saturating_sub(at) < 3 * SECOND => None,
                (false, None) => None,
                _ => Some(has_words),
            }
        }
    }
    turn {
        /// Someone began or stopped typing, or said again that they still are.
        pub fn typing_heard(core: &mut Core, chat: &str, who: &str, on: bool, at: Option<i64>) {
            let people = core.open_chats.typing.0.entry(chat.to_owned()).or_default();
            heard(people, Some(TypingSignal {who: who.to_owned(), on, at}), core.now, 6 * SECOND);
            expire(core);
        }
        /// The account or device changed.
        pub fn typing_clear(core: &mut Core) {
            core.open_chats.typing.0.clear();
            core.not_later(WAKE);
        }
    }
    watch {
        /// Those whose indication has not expired.
        pub fn typing_in(core: &Core, chat: &str) -> Vec<String> {
            core.open_chats.typing.0.get(chat).into_iter().flatten().map(|person| person.who.clone()).collect()
        }
    }
}

fn heard(people: &mut Vec<WhoTypes>, signal: Option<TypingSignal>, now: i64, life: i64) {
    people.retain(|person| person.until > now);
    if let Some(TypingSignal { who, on, at }) = signal {
        if !on {
            people.retain(|person| person.who != who);
        } else if !at.is_some_and(|at| now.abs_diff(at) > STALE) && life > 0 {
            let until = now.saturating_add(life);
            if let Some(person) = people.iter_mut().find(|person| person.who == who) {
                person.until = until;
            } else {
                people.push(WhoTypes { who, until });
            }
        }
    }
}

fn expire(core: &mut Core) {
    let now = core.now;
    let mut wake = None;
    core.open_chats.typing.0.retain(|_, people| {
        people.retain(|person| person.until > now);
        wake = people.iter().map(|person| person.until).chain(wake).min();
        !people.is_empty()
    });
    match wake {
        Some(at) => core.later(WAKE, at.saturating_sub(now), expire),
        None => core.not_later(WAKE),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::running::tests::Device;
    #[test]
    fn repeated_signals_keep_the_order_and_expire() {
        let mut device = Device::new([]);
        device.now = 100_000;
        device.turn(|core| {
            typing_heard(core, "a", "late", true, Some(60_000));
            typing_heard(core, "a", "first", true, None);
            typing_heard(core, "a", "second", true, None);
        });
        device.now += 3 * SECOND;
        device.turn(|core| typing_heard(core, "a", "first", true, None));
        assert_eq!(typing_in(&device.core, "a"), ["first", "second"]);
        device.now += 3 * SECOND;
        device.turn(|_| ());
        assert_eq!(typing_in(&device.core, "a"), ["first"]);
        device.turn(typing_clear);
        assert!(typing_in(&device.core, "a").is_empty());
    }
}
