//! What has been read, on every device of the account. A mark is the time of the newest message read, and only ever moves
//! forward; so marks can come in any order and any number of times, and every device ends at the same.
use super::outside::{NetSent, Way, envelope, number, to_own, written};
use super::{READ, resend_after, watch};
use crate::chats::chat_read_up_to;
use crate::json;
use crate::json::Json;
use crate::packets::envelope::Envelope;
use crate::running::{Core, friend_notice_gone, space_read, spaces_read_marks};
use crate::time::DAY;
use std::collections::{BTreeMap, HashMap, HashSet};

pub const MARKS: &str = "mine-read";
const OUT: &str = "read_out";
/// The most marks in one envelope, and how long they are gathered: all that is marked read at once goes together.
const MOST: usize = 400;
const GATHERED: i64 = 400;
/// How often marks go again while no device answers, until one does.
const TRIES: i64 = 5;
/// How far ahead of this device's clock a mark may be. It is the time a friend's device wrote on their message, whose
/// clock may be hours out.
const AHEAD: i64 = 2 * DAY;
/// For how many conversations it is remembered what the other devices said.
const HEARD: usize = 10_000;

/// Up to when each conversation has been read, by the friend's address, or `s:` and a space's seed.
type Read = BTreeMap<String, i64>;

#[derive(Default)]
pub struct Marks {
    /// Those the other devices are still to be told.
    waiting: Read,
    /// Which of them were read here. They are kept for the devices that are away or on another relay too.
    fresh: HashSet<String>,
    told: Vec<Told>,
    tries: i64,
    /// How far the other devices said each conversation has been read.
    heard: HashMap<String, i64>,
}

/// Marks that went, and that no device has said it has.
struct Told {
    id: String,
    marks: Read,
    fresh: bool,
    /// When a route took them; none before that.
    at: Option<i64>,
}

fn put(marks: &mut Read, key: &str, at: i64) -> bool {
    let had = marks.entry(key.into()).or_default();
    let moved = at > *had;
    *had = at.max(*had);
    moved
}

impl Marks {
    pub fn heard(&self, address: &str) -> i64 {
        self.heard.get(address).copied().unwrap_or(0)
    }
    pub fn due(&self) -> Option<i64> {
        self.told.iter().filter_map(|it| it.at).map(|at| at + resend_after(self.tries + 1)).min()
    }
    fn put_back(&mut self, told: Told) {
        for (key, at) in told.marks {
            put(&mut self.waiting, &key, at);
            if told.fresh {
                self.fresh.insert(key);
            }
        }
    }
}

/// The person has read a conversation or a space here. Where that is before friends are begun it waits for them.
pub fn read_here(core: &mut Core, key: &str, at: i64) {
    note(core, key, at, false);
}

/// What was read and not told before the app was closed. Which of it was read here is not kept, and is said so twice at
/// worst.
pub fn load(core: &mut Core) {
    if let Some(Json::Map(kept)) = Json::read(core.kept(OUT)) {
        for (key, at) in kept.0.into_iter().take(MOST) {
            if let Some(at) = number(Some(&at)) {
                note(core, &key, at, false);
            }
        }
    }
    if !core.friends.marks.waiting.is_empty() {
        keep(core);
        core.later(READ, GATHERED, send);
    }
}

fn keep(core: &mut Core) {
    let marks = &core.friends.marks;
    let mut all = marks.waiting.clone();
    for (key, at) in marks.told.iter().flat_map(|it| &it.marks) {
        put(&mut all, key, *at);
    }
    core.keep(OUT, if all.is_empty() { String::new() } else { written(&all).to_string() });
}

/// One has been read up to `at`, here or, where that is `passed_on`, on another device: the rest are told in a moment.
fn note(core: &mut Core, key: &str, at: i64, passed_on: bool) {
    if at <= 0 || !(key.starts_with('@') || key.starts_with("s:")) {
        return;
    }
    let marks = &mut core.friends.marks;
    if !put(&mut marks.waiting, key, at) {
        return;
    }
    if !passed_on {
        marks.fresh.insert(key.into());
    }
    if core.friends.open {
        keep(core);
        core.later(READ, GATHERED, send);
    }
}

/// Tells the other devices what was gathered.
pub fn send(core: &mut Core) {
    core.not_later(READ);
    let marks = &mut core.friends.marks;
    let mut waiting = std::mem::take(&mut marks.waiting).into_iter().peekable();
    let fresh = std::mem::take(&mut marks.fresh);
    let mut going = Vec::new();
    while waiting.peek().is_some() {
        let some: Read = waiting.by_ref().take(MOST).collect();
        going.push((some.keys().any(|key| fresh.contains(key)), some));
    }
    for (fresh, some) in going {
        let said = envelope(core, MARKS, json!({"r": written(&some)}));
        core.friends.marks.told.push(Told { id: said.id.clone(), marks: some, fresh, at: None });
        let id = said.id.clone();
        to_own(core, said, false, if fresh { Way::KEPT } else { Way::HERE }, move |core, sent| went(core, &id, &sent));
    }
}

fn went(core: &mut Core, id: &str, sent: &NetSent) {
    let now = core.now;
    let marks = &mut core.friends.marks;
    let Some(at) = marks.told.iter().position(|it| it.id == id) else { return };
    if sent.is_safe() {
        marks.tries = 0;
        marks.told.remove(at);
    } else if !sent.sent {
        // For the next mark, or until a route is up.
        let told = marks.told.remove(at);
        marks.put_back(told);
    } else if marks.tries < TRIES {
        marks.told[at].at = Some(now);
    } else {
        marks.told.remove(at);
    }
    keep(core);
    watch(core);
}

/// A device has those that went under that name.
pub fn came(core: &mut Core, id: &str) {
    let marks = &mut core.friends.marks;
    if let Some(at) = marks.told.iter().position(|it| it.id == id) {
        marks.told.remove(at);
        marks.tries = 0;
        keep(core);
    }
}

/// Says again what a route took and nobody answered for long enough, or `all` of it.
pub fn send_again(core: &mut Core, all: bool) {
    let now = core.now;
    let marks = &mut core.friends.marks;
    let wait = resend_after(marks.tries + 1);
    let due: Vec<_> = marks.told.extract_if(.., |it| it.at.is_some_and(|at| all || now - at >= wait)).collect();
    if !due.is_empty() {
        marks.tries += 1;
        due.into_iter().for_each(|told| marks.put_back(told));
        send(core);
    }
}

/// Marks from another device of the account. One that moves this device's is passed on.
pub fn take(core: &mut Core, envelope: &Envelope) {
    let Some(said) = envelope.body.get("r").and_then(Json::map) else { return };
    let last = core.now + AHEAD;
    let said: Vec<_> = said.0.iter().take(MOST).filter_map(|(key, at)| Some((key, number(Some(at)).filter(|at| (1..=last).contains(at))?))).collect();
    let heard = &mut core.friends.marks.heard;
    for (key, at) in &said {
        if key.starts_with('@') && (heard.len() < HEARD || heard.contains_key(*key)) {
            let had = heard.entry((*key).clone()).or_default();
            *had = (*had).max(*at);
        }
    }
    for (key, at) in said {
        if let Some(seed) = key.strip_prefix("s:") {
            if core.space_list.ready {
                if crate::spaces::list::read_up_to(core, seed, at) && core.friends.open {
                    note(core, key, at, true);
                }
                continue;
            }
            let key = key.clone();
            space_read(core, seed, at, move |core, moved| {
                if moved == Some(true) && core.friends.open {
                    note(core, &key, at, true);
                }
            });
        } else if chat_read_up_to(core, key, at) {
            note(core, key, at, true);
            if let Some((thread, false)) = core.chats.stands_unread(key) {
                friend_notice_gone(core, thread);
            }
        }
    }
}

/// Gives a device that is catching up every mark there is here, the newest first, however long ago it was read.
pub fn send_all(core: &mut Core, way: Way) {
    let send = move |core: &mut Core, spaces: Option<Vec<super::outside::SpaceRead>>| {
        if !core.friends.open {
            return;
        }
        let spaces = spaces.unwrap_or_default().into_iter().filter(|it| it.at > 0).map(|it| (format!("s:{}", it.seed), it.at));
        let mut all: Vec<_> = core.chats.read_marks().map(|(address, at)| (address.to_owned(), at)).chain(spaces).collect();
        all.sort_unstable_by_key(|(_, at)| std::cmp::Reverse(*at));
        all.truncate(MOST);
        if !all.is_empty() {
            let said = envelope(core, MARKS, json!({"r": written(&all.into_iter().collect())}));
            to_own(core, said, false, way, |_, _| {});
        }
    };
    if core.space_list.ready {
        let rows = core.space_list.marks().iter().map(|m| super::outside::SpaceRead { seed: m.seed.clone(), at: m.at }).collect();
        send(core, Some(rows));
    } else {
        spaces_read_marks(core, send);
    }
}
