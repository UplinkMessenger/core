//! The phone's list, also used by a paired computer which has no identity of its own.
//! Displaying a wallet or a home record here never verifies it. Only the signed records
//! in the account's list can be used for payments or forwarding.
use super::friend::{ASKED, BLOCKED, CONTESTED, Friend, INVITED, YES};
use super::introductions::{IntroRole, IntroRow};
use super::list::{self, Gone};
use crate::account::profile::links::Link;
use crate::files::hex;
use crate::json::{Json, Map};
use crate::running::{Core, Kept};
use crate::signed::{is_username, tidy_username};
use crate::text::units;
use crate::{calls, json, wire};
use std::collections::{BTreeMap, HashSet};

wire! {
    pub struct BuddyCard {
        pub username: String,
        pub id: String,
        pub key: String,
        pub name: String,
        pub bio: String,
        pub state: String,
        pub at: i64,
        pub picture: String,
        pub status: String,
        pub links: Vec<Kept>,
        pub cosmetics: String,
        pub home: Option<String>,
        pub check: String,
        pub banner: String,
        pub own: Vec<Kept>,
        pub was: Vec<String>,
        pub wallet: Option<String>,
        pub pay: String,
    }
    pub struct BuddyIndexEntry {
        pub username: String,
        pub state: String,
        pub at: i64,
        pub beyond: bool,
    }
    pub struct BuddyName {
        pub username: String,
        pub standing: Option<u32>,
        pub blocked: Option<u32>,
        pub address: Option<u32>,
        pub blocked_address: bool,
    }
    pub struct BuddyIndex {
        pub friends: Vec<u32>,
        pub invited: Vec<u32>,
        pub asked: Vec<u32>,
        pub blocked: Vec<u32>,
        pub contested: Vec<u32>,
        pub shown: Vec<u32>,
        pub rooms: Vec<u32>,
        pub names: Vec<BuddyName>,
    }
    pub struct PairedIntroductions {
        pub owner: String,
        pub mine: String,
        pub items: Vec<IntroRow>,
    }
    pub struct BuddyHandover {
        pub device: Option<String>,
        pub buddies: Option<String>,
        pub gone: String,
        pub whole: bool,
        pub have: Option<String>,
    }
    pub struct BuddyOwner {
        pub address: Option<String>,
        pub account_name: String,
        pub mine: Option<Vec<u8>>,
        pub lists: String,
        pub username: String,
        pub name: String,
        pub bio: String,
        pub id: Option<String>,
    }
    pub struct DirectoryShare {
        pub index: u32,
        pub of: u32,
    }
}

/// The old reader interpolated non-string values for fields displayed as text.
fn text(j: &Json, key: &str) -> String {
    fn printed(it: &Json) -> String {
        match it {
            Json::List(all) => format!("[{}]", all.iter().map(printed).collect::<Vec<_>>().join(", ")),
            Json::Map(map) => format!("{{{}}}", map.0.iter().map(|(k, v)| format!("{k}: {}", printed(v))).collect::<Vec<_>>().join(", ")),
            _ => it.text().map_or_else(|| it.to_string(), |t| t.into_owned()),
        }
    }
    j.get(key).filter(|v| !v.is_null()).map(printed).unwrap_or_default()
}

impl BuddyCard {
    fn read(j: &Json) -> Option<Self> {
        let f = Friend::read(j)?;
        let map = |name| j.get(name).filter(|it| it.map().is_some()).map(ToString::to_string);
        Some(Self {
            username: f.username,
            id: f.id,
            key: f.key,
            name: text(j, "n"),
            bio: text(j, "b"),
            state: if j.get("s").is_none_or(Json::is_null) { f.state } else { text(j, "s") },
            at: f.at,
            // The legacy desktop copy accepts any short text for a picture. Incoming
            // profile updates and the durable list still check that it is base64.
            picture: j.get_str("p").filter(|p| units::length(p) <= super::friend::PICTURE_MOST).unwrap_or_default().into(),
            status: text(j, "st"),
            links: f.links.into_iter().map(|l| Kept { name: l.network, value: l.handle }).collect(),
            cosmetics: Json::Map(f.cosmetics).to_string(),
            home: map("h"),
            check: f.check,
            banner: f.banner,
            own: j.get("ol").and_then(Link::read_all).unwrap_or_default().into_iter().map(|l| Kept { name: l.name, value: l.address }).collect(),
            was: f.was,
            wallet: map("sw"),
            pay: f.pay,
        })
    }

    /// Maintain the key order of the old paired-desktop response. Its stamp covers the exact bytes.
    fn write(self, undated: bool) -> Json {
        let mut out = json!({"u":self.username,"i":self.id,"k":self.key,"n":self.name,"b":self.bio,"s":self.state}).into_map();
        if !undated {
            out.set("a", self.at);
        }
        if !self.picture.is_empty() {
            out.set("p", self.picture);
        }
        if !self.status.is_empty() {
            out.set("st", self.status);
        }
        if !self.links.is_empty() {
            out.set("l", Map(self.links.into_iter().map(|it| (it.name, it.value.into())).collect()));
        }
        if let Some(cx) = Json::read(&self.cosmetics).filter(|j| !j.members().is_empty()) {
            out.set("cx", cx);
        }
        if let Some(home) = self.home.as_deref().and_then(Json::read) {
            out.set("h", home);
        }
        if !self.check.is_empty() {
            out.set("ck", self.check);
        }
        if !self.banner.is_empty() {
            out.set("bp", self.banner);
        }
        if !self.own.is_empty() {
            out.set("ol", self.own.into_iter().map(|l| json!({"l":l.name,"u":l.value})).collect::<Vec<_>>());
        }
        if !self.was.is_empty() {
            out.set("w", self.was);
        }
        if let Some(wallet) = self.wallet.as_deref().and_then(Json::read) {
            out.set("sw", wallet);
        }
        if !self.pay.is_empty() {
            out.set("py", self.pay);
        }
        Json::Map(out)
    }
}

fn introduction(j: &Json) -> Option<IntroRow> {
    let role = match j.get_str("role")? {
        "mutual" => IntroRole::Mutual,
        "guest" => IntroRole::Guest,
        _ => IntroRole::Asker,
    };
    Some(IntroRow {
        id: j.get_text("id")?,
        at: j.get("at")?.int()?,
        role,
        question: j.get_text("q")?,
        friend: j.get_text("friend")?,
        friend_name: j.get_text("name")?,
        note: text(j, "note"),
        candidate_name: text(j, "candidateName"),
        approved: j.get("approved").and_then(Json::bool) == Some(true),
        connected: j.get("connected").and_then(Json::bool) == Some(true),
        username: text(j, "username"),
        peer: text(j, "match"),
    })
}

fn for_desktop(item: IntroRow, mine: &str) -> Json {
    let role = match item.role {
        IntroRole::Mutual => "mutual",
        IntroRole::Guest => "guest",
        IntroRole::Asker => "asker",
    };
    let mut row =
        json!({"id":item.id, "at":item.at, "role":role,"q":item.question,"friend":item.friend,"name":item.friend_name,"mine":mine}).into_map();
    if !item.note.is_empty() {
        row.set("note", item.note);
    }
    if !item.candidate_name.is_empty() {
        row.set("candidateName", item.candidate_name);
    }
    if item.approved {
        row.set("approved", true);
    }
    if item.connected {
        row.set("connected", true);
    }
    if !item.username.is_empty() {
        row.set("username", item.username);
        row.set("match", item.peer);
    }
    Json::Map(row)
}

/// A paired computer ignores last-heard times and the order in which people joined the list.
fn for_stamp(mut cards: Vec<BuddyCard>) -> Json {
    cards.sort_by(|a, b| a.id.encode_utf16().cmp(b.id.encode_utf16()));
    Json::List(cards.into_iter().map(|it| it.write(true)).collect())
}

const POLL: &str = "people: paired desktop";
const POLL_EVERY: i64 = 20 * crate::time::SECOND;

fn desktop_due(core: &mut Core) {
    core.people.desktop_due = true;
    core.later(POLL, POLL_EVERY, desktop_due);
}

calls! {
    now {
        pub fn buddy_card(text: &str) -> Option<BuddyCard> {
            BuddyCard::read(&Json::read(text)?)
        }
        pub fn buddy_write(card: BuddyCard, undated: bool) -> String {
            card.write(undated).to_string()
        }
        /// Removals travel only between matching identities. An old computer can send a JSON string or an object.
        pub fn buddy_handover_read(what: &str, id: Option<&str>) -> BuddyHandover {
            let ask = Json::read(what).unwrap_or_default();
            let same = match ask.get("id") {
                None | Some(Json::Null) => id.is_none(),
                Some(who) => id.is_some() && who.str() == id,
            };
            let gone = ask.get("gone").filter(|_| same).map(|it| it.str().map(str::to_owned).unwrap_or_else(|| it.to_string()));
            BuddyHandover {
                device: ask.get_text("hd"),
                buddies: ask.get_text("buddies").filter(|s| !s.is_empty()),
                gone: Gone::read(gone.as_deref().unwrap_or_default()).write(),
                whole: ask.get_str("only") != Some("buddies"),
                have: ask.get_text("have"),
            }
        }
        /// A full handover carries the identity and optionally the old chat store. A list-only answer
        /// can instead be just a stamp. Both say which account is signed in, even on an unchanged list.
        pub fn buddy_handover_answer(
            owner: BuddyOwner, cards: Vec<BuddyCard>, have: Option<&str>, list: &str, gone: &str, scalar: Option<&[u8]>, chats: Option<&[u8]>,
        ) -> Option<String> {
            let account = if let Some(address) = owner.address {
                json!({"a":address,"u":owner.account_name})
                    .and("m", owner.mine.as_deref().map(hex))
                    .and("l", (!owner.lists.is_empty()).then_some(owner.lists))
            } else {
                json!({"a":"","u":""})
            };
            let me = json!({"u":owner.username,"n":owner.name,"b":owner.bio}).and("id", owner.id);
            let reply = if let Some(secret) = scalar {
                let history = match chats {
                    Some(text) => Some(Json::read(std::str::from_utf8(text).ok()?)?),
                    None => None,
                };
                json!({"scalar":hex(secret),"buddies":list}).and("chats", history).and("me", Some(me)).and("account", Some(account))
            } else {
                let stamp = crate::pair::texts::stamp(&for_stamp(cards));
                let answer = if have == Some(&stamp) {
                    json!({"same":1})
                } else {
                    json!({"buddies":list,"gone":Json::read(gone)?})
                };
                answer.and("stamp", Some(stamp)).and("account", Some(account)).and("me", Some(me))
            };
            Some(reply.to_string())
        }
        pub fn buddies_gone(text: &str) -> String {
            Gone::read(text).write()
        }
        /// Which username someone stands for and which conversation an address opens
        /// need not have the same answer. The latter uses the last accepted id, even
        /// when a different one is newer. A contest also keeps an address unblocked.
        pub fn buddy_index(all: Vec<BuddyIndexEntry>) -> BuddyIndex {
            let mut names = BTreeMap::new();
            let mut friends = vec![];
            let mut invited = vec![];
            let mut asked = vec![];
            let mut blocked = vec![];
            let mut contested = vec![];
            let mut disputes = BTreeMap::new();
            for (i, b) in (0u32..).zip(&all) {
                let username = b.username.to_lowercase();
                let at = names.entry(username.clone()).or_insert_with(|| BuddyName {
                    username,
                    standing: None,
                    blocked: None,
                    address: None,
                    blocked_address: false,
                });
                match b.state.as_str() {
                    YES => {
                        friends.push(i);
                        at.address = Some(i);
                    }
                    INVITED => invited.push(i),
                    ASKED => asked.push(i),
                    BLOCKED => {
                        blocked.push(i);
                        at.blocked.get_or_insert(i);
                    }
                    CONTESTED => {
                        contested.push(i);
                        disputes.insert(at.username.clone(), i);
                    }
                    _ => {}
                }
            }
            let shown: Vec<_> = list::shown(friends.iter().map(|&i| {
                let it = &all[i as usize];
                (it.username.as_str(), it.at)
            }))
            .into_iter()
            .map(|i| friends[i as usize])
            .collect();
            for &i in &shown {
                let b = &all[i as usize];
                if let Some(at) = names.get_mut(&b.username.to_lowercase()) {
                    at.standing = Some(i);
                }
            }
            for at in names.values_mut() {
                at.address = at.address.or_else(|| disputes.get(&at.username).copied());
                at.blocked_address = at.blocked.is_some() && at.address.is_none();
            }
            let rooms = shown.iter().copied().filter(|&i| !all[i as usize].beyond).collect();
            BuddyIndex { friends, invited, asked, blocked, contested, shown, rooms, names: names.into_values().collect() }
        }
        pub fn buddy_id_indices(ids: Vec<&str>) -> Vec<u32> {
            let mut seen = HashSet::new();
            (0u32..).zip(ids).filter_map(|(i, id)| seen.insert(id).then_some(i)).collect()
        }
        pub fn buddy_address(address: &str) -> Option<String> {
            Some(address.strip_prefix('@')?.to_lowercase())
        }
        pub fn buddy_introductions(owner: &str, mine: &str, items: Vec<IntroRow>) -> String {
            let rows = items.into_iter().map(|it| for_desktop(it, mine)).collect::<Vec<_>>();
            json!({"owner":owner,"mine":mine,"items":rows}).to_string()
        }
        pub fn buddy_introductions_read(text: &str) -> Option<PairedIntroductions> {
            let j = Json::read(text)?;
            let items = j.get("items")?.list()?.iter().filter_map(introduction).collect();
            Some(PairedIntroductions { owner: j.get_text("owner")?, mine: j.get_text("mine")?, items })
        }
        pub fn buddy_introducible(mine: &str, shown: Vec<&str>, blocked: Vec<&str>) -> Vec<u32> {
            let blocked: HashSet<_> = blocked.into_iter().map(str::to_lowercase).collect();
            (0u32..)
                .zip(shown)
                .filter_map(|(i, name)| (is_username(name) && name != mine && !blocked.contains(&tidy_username(name))).then_some(i))
                .collect()
        }
        pub fn buddy_directory_share(device: &str, siblings: Vec<&str>) -> DirectoryShare {
            if device.is_empty() {
                return DirectoryShare { index: 0, of: 1 };
            }
            let mut siblings = siblings.into_iter().chain([device]).filter(|d| !d.is_empty()).collect::<Vec<_>>();
            siblings.sort_unstable_by(|a, b| a.encode_utf16().cmp(b.encode_utf16()));
            siblings.dedup();
            DirectoryShare { index: siblings.iter().position(|&d| d == device).unwrap_or_default() as u32, of: siblings.len() as u32 }
        }
    }
    turn {
        /// Start once the initial list has arrived. Stop when the paired view closes.
        pub fn desktop_friends_poll(core: &mut Core, open: bool) {
            if open {
                core.later(POLL, POLL_EVERY, desktop_due);
            } else {
                core.not_later(POLL);
                core.people.desktop_due = false;
            }
        }
    }
    feed {
        pub fn desktop_friends_due(core: &Core, _first: bool) -> Option<bool> {
            core.people.desktop_due.then_some(true)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::friends;
    use crate::friends::groups::{phone_group_draft, phone_group_save};

    /// Recorded with Flutter before switching the paired desktop and the phone record adapters.
    fn before() -> Json {
        Json::read(include_str!("../../vectors/people_desktop_v1.json")).unwrap()
    }

    #[test]
    fn the_desktop_requests_the_list_after_each_interval_until_it_closes() {
        let recorded = Json::read(include_str!("../../vectors/net_timers_v1.json")).unwrap();
        let mut device = crate::running::tests::Device::new([]);
        // The app obtains the initial list, then registers for renewals.
        let mut requests = vec![device.now];
        device.turn(|c| desktop_friends_poll(c, true));
        for at in [19_999, 20_000, 39_999, 40_000, 60_000, 61_000, 80_000, 101_000] {
            device.now = at;
            if device.turn(|c| desktop_friends_due(c, false)).is_some() {
                requests.push(at);
            }
            assert_eq!(device.turn(|c| desktop_friends_due(c, false)), None);
            if at == 61_000 {
                device.turn(|c| desktop_friends_poll(c, false));
            }
        }
        assert_eq!(Json::from(requests), *recorded.get("poll").unwrap());
    }

    #[test]
    fn previous_desktop_records_keep_their_fields_in_the_same_order() {
        let recorded = before();
        for pair in recorded.get("read").unwrap().list().unwrap() {
            let [input, output] = pair.list().unwrap() else { panic!() };
            let read = buddy_card(&input.to_string());
            assert_eq!(read.clone().map(|card| buddy_write(card, false)), (!output.is_null()).then(|| output.to_string()));
            if let Some(card) = read {
                let mut undated = output.clone().into_map();
                undated.remove("a");
                assert_eq!(buddy_write(card, true), Json::Map(undated).to_string());
            }
        }
        for pair in recorded.get("gone").unwrap().list().unwrap() {
            let [input, output] = pair.list().unwrap() else { panic!() };
            assert_eq!(buddies_gone(input.str().unwrap()), output.to_string());
        }
    }

    #[test]
    fn a_display_name_a_block_and_a_chat_have_independent_answers() {
        let recorded = before();
        let all = recorded.get("all").unwrap().list().unwrap();
        let ids = all.iter().map(|j| j.get_str("i").unwrap()).collect::<Vec<_>>();
        let index = buddy_index(
            all.iter()
                .map(|j| BuddyIndexEntry {
                    username: j.get_text("u").unwrap(),
                    state: j.get_text("s").unwrap(),
                    at: j.get("a").unwrap().int().unwrap(),
                    beyond: false,
                })
                .collect(),
        );
        let id = |i: u32| ids[i as usize];
        assert_eq!(Json::from(index.shown.into_iter().map(id).collect::<Vec<_>>()), *recorded.get("shown").unwrap());
        assert_eq!(buddy_id_indices(vec!["a", "b", "a", "c"]), [0, 1, 3]);
        for lookup in recorded.get("lookups").unwrap().list().unwrap() {
            let [name, standing, blocked, via, no] = lookup.list().unwrap() else { panic!() };
            let n = name.str().unwrap();
            let find = |name: String| index.names.iter().find(|it| it.username == name);
            let under = find(tidy_username(n));
            let chat = buddy_address(n).and_then(find);
            assert_eq!(under.and_then(|it| it.standing).map(id), standing.str());
            assert_eq!(under.and_then(|it| it.blocked).map(id), blocked.str());
            assert_eq!(chat.and_then(|it| it.address).map(id), via.str());
            assert_eq!(chat.is_some_and(|it| it.blocked_address), no.bool().unwrap());
        }
        let share = buddy_directory_share("c", vec!["c", "b", "a", "a", "d", ""]);
        assert_eq!((share.index, share.of), (2, 4));
        let alone = buddy_directory_share("", vec!["a"]);
        assert_eq!((alone.index, alone.of), (0, 1));
    }

    #[test]
    fn paired_introductions_expose_only_the_previous_screen_fields() {
        let recorded = before();
        let [input, expected] = recorded.get("introduced").unwrap().list().unwrap() else { panic!() };
        let old = json!({"owner":"owner","mine":"maya","items":input.clone()});
        let read = buddy_introductions_read(&old.to_string()).unwrap();
        assert_eq!(buddy_introductions(&read.owner, &read.mine, read.items), expected.to_string());
        assert!(buddy_introductions_read("{}").is_none());
        assert_eq!(buddy_introducible("me", vec!["you", "someone", "me", "invalid+"], vec!["YOU"]), [1]);
    }

    #[test]
    fn the_phone_directory_and_groups_still_speak_the_same_format() {
        let recorded = before();
        let read = phone_group_draft(&recorded.get("draft").unwrap().to_string(), Some("a")).unwrap();
        assert!(read.members[0].admin && read.members[0].me);
        assert!(!read.members[1].admin && !read.members[1].me);
        assert_eq!(phone_group_save(read), recorded.get("saved").unwrap().to_string());
        for pair in recorded.get("digits").unwrap().list().unwrap() {
            let [input, output] = pair.list().unwrap() else { panic!() };
            assert_eq!(friends::friend_address_key(input.str().unwrap()), output.str().unwrap());
        }
        for pair in recorded.get("offers").unwrap().list().unwrap() {
            let [input, output] = pair.list().unwrap() else { panic!() };
            let i = input.int().unwrap();
            assert_eq!(friends::friend_offer(i & 1 != 0, if i & 2 != 0 { "asked" } else { "" }, i & 4 != 0, i & 8 != 0), output.bool().unwrap());
        }
        for pair in recorded.get("hello").unwrap().list().unwrap() {
            let [input, output] = pair.list().unwrap() else { panic!() };
            assert_eq!(friends::friends_probe(input.str()), output.bool().unwrap());
        }
        for pair in recorded.get("internet").unwrap().list().unwrap() {
            let [input, output] = pair.list().unwrap() else { panic!() };
            let i = input.int().unwrap();
            let route = friends::FriendRoute { up: i & 1 != 0, metered: i & 2 != 0, linked: None };
            assert_eq!(friends::friends_online(true, vec![route]), output.bool().unwrap());
        }
    }
    #[test]
    fn a_computer_gets_the_same_list_and_identity_fields_as_before() {
        let recorded = Json::read(include_str!("../../vectors/relay_handover_v1.json")).unwrap();
        let old = before();
        let rows: Vec<_> = old.get("all").unwrap().list().unwrap().iter().take(3).cloned().rev().collect();
        let list = Json::List(rows.clone()).to_string();
        let cards = rows.iter().map(|r| BuddyCard::read(r).unwrap()).collect::<Vec<_>>();
        let mark = for_stamp(cards.clone());
        let stamp = crate::pair::texts::stamp(&mark);
        for entry in recorded.get("handover").unwrap().list().unwrap() {
            let [signed, keys, what, joined, linked, mark_input, expected] = entry.list().unwrap() else { panic!() };
            let (signed, keys) = (signed.bool().unwrap(), keys.bool().unwrap());
            let id = signed.then_some("phone");
            let ask = buddy_handover_read(&what.to_string(), id);
            assert_eq!(ask.device.as_deref(), linked.str());
            let joined_here = ask.buddies.map(|b| json!([b, Json::read(&ask.gone).unwrap()])).unwrap_or_default();
            assert_eq!(joined_here, *joined);
            if !ask.whole {
                assert_eq!(mark, *mark_input);
            }
            let owner = BuddyOwner {
                address: signed.then(|| "a@test".into()), account_name: "sam".into(), mine: keys.then(|| vec![254, 1]),
                lists: if keys { "list".into() } else { String::new() }, username: "sam".into(), name: "Sam".into(),
                bio: "💡".into(), id: id.map(Into::into),
            };
            // The capture holds the exact undated input. The existing pairing stamp has its own replay suite.
            let have = ask.have.as_deref().map(|s| if s == "fixed" { stamp.as_str() } else { s });
            let scalar = ask.whole.then_some(&[0, 14, 255][..]);
            let chats = (keys && ask.whole).then_some(br#"{"threads":[]}"#.as_slice());
            let reply = buddy_handover_answer(owner, cards.clone(), have, &list, r#"{"lost":4}"#, scalar, chats).unwrap();
            let expected = if ask.whole { expected.clone() } else { expected.clone().and("stamp", Some(stamp.as_str())) };
            assert_eq!(reply, expected.to_string());
        }
    }

}
