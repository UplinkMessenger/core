//! The network's choices, which routes to start, and what the device keeps of their use.
use super::{
    board::{self, RouteUsed},
    direct, links, visits,
};
use crate::crypto::{derive, random, seal};
use crate::files::{hex, is_hex};
use crate::json::{Json, Map};
use crate::packets::digits;
use crate::relays::{
    choice::{for_links, is_home},
    link::News,
    visit::Answer,
    wire::RelayAt,
};
use crate::running::{self, Core, Kept};
use crate::time::{DAY, MINUTE, SECOND};
use crate::{calls, json, wire};
use std::collections::BTreeSet;
use zeroize::Zeroizing;

const USED: &str = "routes: save";
const PAIR: &str = "routes: pair";
const AGAIN: &str = "routes: qr";
const PLACES: &str = "routes: places";
const DIRECT: &str = "net_direct";
const LAN: &str = "net_lan";

wire! {
    pub struct NetworkPlanInput {
        pub on: bool,
        pub hosting: bool,
        pub direct: bool,
        pub routes: Vec<String>,
        pub disabled: Vec<String>,
        pub peers: Vec<String>,
        pub watch: Vec<String>,
    }
    pub struct DeviceName {
        pub device: String,
        pub replaced: Option<String>,
        pub at: i64,
    }
    pub struct NumberPeer {
        pub id: Option<String>,
        pub state: String,
        pub friend: String,
    }
    pub struct NetworkChoices {
        pub on: bool,
        pub hub: String,
        pub off: Vec<String>,
        pub direct: bool,
        pub lan: bool,
        pub pq: bool,
        pub helpers_only: bool,
    }
    pub struct RoutePlan {
        pub start: Vec<String>,
        pub stop: Vec<String>,
        pub watch: Vec<String>,
    }
    pub struct CirclePlace {
        pub name: String,
        pub circle: String,
        pub place: RelayAt,
        pub up: bool,
        pub ms: Option<i64>,
    }
}

calls! {
    now {
        /// Direct and LAN have their own choices. Hiding the address leaves the choice of Direct intact.
        pub fn network_choices(kept: Vec<Kept>, home: &str, direct_by_default: bool, hidden: bool) -> NetworkChoices {
            let get = |key: &str| kept.iter().find(|x| x.name == key).map(|x| x.value.as_str()).unwrap_or_default();
            let own = get("net_hub").trim();
            let hub = if own.is_empty() || former_hub(own) { home } else { own };
            let off = off(get("net_off"));
            let direct = !hidden
                && match get(DIRECT) {
                    "on" => true,
                    "off" => false,
                    _ => direct_by_default,
                };
            NetworkChoices {
                on: get("net_on") != "off",
                hub: hub.into(),
                off,
                direct,
                lan: get(LAN) == "on",
                pq: get("fs_pq") != "off",
                helpers_only: get("p2p_helpers_only") == "on",
            }
        }
        pub fn former_hub(url: &str) -> bool {
            let Some((scheme, rest)) = crate::text::units::trim(url).split_once("://") else { return false };
            let (authority, path) = rest.split_once('#').map_or(rest, |(head, _)| head).split_once('/').unwrap_or_default();
            let host = authority.rsplit('@').next().unwrap_or_default().to_ascii_lowercase();
            scheme.eq_ignore_ascii_case("wss") && path == "hub" && !host.contains([':', '?'])
                && host != "deepspaceshipping.co" && is_home(&format!("wss://{host}/hub"))
        }
        pub fn network_online(mode: &str, away: bool) -> bool {
            !away && matches!(mode, "online" | "busy")
        }
        pub fn network_call_direct(chosen: bool, helpers_only: bool, friend: bool) -> bool {
            chosen && !helpers_only && friend
        }
        pub fn network_post_quantum(kept: &str) -> bool {
            kept != "off"
        }
        /// A phone number the data text route can reach.
        pub fn is_sms_number(address: &str) -> bool {
            let s = address.trim();
            let s = s.strip_prefix('+').unwrap_or(s);
            s.bytes().all(|b| b.is_ascii_digit() || b" ().-".contains(&b)) && s.bytes().filter(u8::is_ascii_digit).count() >= 7
        }
        /// Which route choice changes, and what to put there.
        pub fn network_set_route(id: &str, on: bool, disabled: Vec<String>) -> Kept {
            let name = match id {
                "p2p" => DIRECT,
                "lan" => LAN,
                _ => "net_off",
            };
            let value = if name == "net_off" {
                let mut names = off(&disabled.join(","));
                if on {
                    names.retain(|s| s != id);
                } else if !names.iter().any(|s| s == id) {
                    names.push(id.into());
                }
                names.join(",")
            } else if on {
                "on".into()
            } else {
                "off".into()
            };
            Kept { name: name.into(), value }
        }
        pub fn network_pass(kept: &str, url: &str) -> Option<String> {
            let j = Json::read(kept)?;
            (j.get_str("u") == Some(url)).then_some(())?;
            j.get_text("p").filter(|s| !s.is_empty())
        }
        pub fn network_pass_text(url: &str, pass: &str) -> String {
            if pass.trim().is_empty() {
                return String::new();
            }
            json!({"u":url,"p":pass.trim()}).to_string()
        }
    }
    turn {
        /// The phone can open the routes before either address book has started.
        /// A failed read keeps the last good list from that source for this account.
        pub fn network_contacts(core: &mut Core, names: Option<&str>, numbers: Option<Vec<NumberPeer>>) -> Vec<String> {
            if let Some(names) = names.filter(|s| Json::read(s).is_some_and(|j| j.list().is_some())) {
                let held = crate::people::friend::read_list(names);
                core.net.start.names = Some(
                    held.into_iter().filter(|f| f.is(crate::people::friend::YES) && crate::people::is_key_of(&f.key, &f.id)).map(|f| f.id).collect(),
                );
            }
            if let Some(numbers) = numbers {
                core.net.start.numbers = Some(
                    numbers.into_iter().filter(|s| s.state == "on" && s.friend == "yes").filter_map(|s| s.id.filter(|id| is_hex(id, 32))).collect(),
                );
            }
            direct::keys(core);
            core.net.board.keys.keys().map(|k| hex(k)).filter(|id| friend(core, id)).collect()
        }

        /// A saved node id without its local key marks a restore. None for a store that could not be read.
        pub fn network_device(core: &mut Core, node_key: Option<&str>) -> DeviceName {
            let device = core.kept("hub_device");
            let node = core.kept("p2p_id");
            let fresh = if !is_hex(device, 32) || (!node.is_empty() && node_key == Some("")) {
                hex(&random::<16>())
            } else { String::new() };
            let install = crate::start::installation(device, core.kept("hub_device_was"), node,
                node_key.map(|key| !key.is_empty()), &fresh, core.now);
            for change in install.changes { core.keep(&change.name, change.value); }
            DeviceName {
                device: install.device, at: install.replaced.as_ref().map_or(0, |was| was.at),
                replaced: install.replaced.map(|was| was.device),
            }
        }
        /// Whether another part needs the relay while there are no peers.
        pub fn network_want(core: &mut Core, who: &str, yes: bool) -> bool {
            let wants = &mut core.net.start.wants;
            if yes { wants.insert(who.into()) } else { wants.remove(who) }
        }
        /// Routes to run, in order, after the keys are available.
        pub fn network_plan(core: &mut Core, input: NetworkPlanInput) -> RoutePlan {
            let NetworkPlanInput { on, hosting, direct, routes, disabled, peers, watch } = input;
            let all = on && !peers.is_empty();
            let hub = !core.net.start.wants.is_empty() || core.net.start.pair.is_some();
            let (start, stop) = routes.into_iter().partition(|id| {
                !disabled.contains(id) && (all || id == board::RELAY && hub || id == direct::ID && hosting && on) && (id != direct::ID || direct)
            });
            let watch = if all { peers.into_iter().chain(watch).collect() } else { vec![] };
            RoutePlan { start, stop, watch }
        }
        /// The file of recently used routes, outside backups.
        pub fn routes_read(core: &mut Core, text: &str) {
            core.net.start.using = true;
            let rows = used_in(text, &hex(&core.net.board.me()), core.now);
            core.net.board.used_before(rows.into_iter().filter_map(|r| Some((digits(&r.who)?, r))).collect());
        }
        pub fn routes_wipe(core: &mut Core) {
            core.net.start.using = false;
            core.not_later(USED);
            core.net.board.forget_used();
            running::net_write(core, vec![Kept { name: "used".into(), value: String::new() }]);
        }
        /// Makes a short-lived room for a pairing code. The link is shown only after joining.
        pub fn pair_room_open(core: &mut Core, number: u32) {
            if core.net.start.pair.is_some() {
                return running::pair_result(core, number, None);
            }
            let secret = Zeroizing::new(random::<32>());
            let room = hex(&derive(secret.as_ref(), "gmpair room")[..16]);
            let key = derive(secret.as_ref(), "gmpair key");
            let token = Zeroizing::new(hex(&derive(secret.as_ref(), "gmpair token")));
            let url = Zeroizing::new(format!("https://uplinkmessenger.com/pair/#{}", hex(secret.as_ref())));
            core.net.start.pair =
                Some(Pair { number, room, token, key, url, joined: false, until: core.now + 10 * SECOND, link: None, last: None, said: false });
            running::network_apply(core);
            join(core);
        }
        pub fn pair_room_show(core: &mut Core, number: u32, url: &str) {
            let Some(p) = core.net.start.pair.as_mut().filter(|p| p.number == number) else { return };
            if p.said && p.last.as_deref() == Some(url) {
                return;
            }
            p.last = Some(url.into());
            p.said = false;
            code(core);
        }
        pub fn pair_room_done(core: &mut Core, number: u32) {
            if let Some(p) = core.net.start.pair.as_mut().filter(|p| p.number == number) {
                p.last = None;
                core.not_later(AGAIN);
                say(core, json!({"t":"paired"}));
            }
        }
        pub fn pair_room_close(core: &mut Core, number: u32) {
            if core.net.start.pair.as_ref().is_some_and(|p| p.number == number) {
                leave(core);
            }
        }
        /// Follows the relays of circles while the map is visible.
        pub fn circle_places_follow(core: &mut Core, on: bool) {
            core.net.start.looking = on;
            if on {
                places(core);
            } else {
                core.not_later(PLACES);
            }
        }
        pub fn circle_places_refresh(core: &mut Core) {
            places(core);
        }
    }
    watch {
        pub fn circle_places(core: &Core) -> Vec<CirclePlace> {
            core.net.start.places.clone()
        }
    }
}

#[derive(Default)]
pub struct Start {
    pub(super) loads: Vec<super::adapter::NetworkLoad>,
    names: Option<BTreeSet<String>>,
    numbers: Option<BTreeSet<String>>,
    wants: BTreeSet<String>,
    using: bool,
    pair: Option<Pair>,
    places: Vec<CirclePlace>,
    looking: bool,
    asking: usize,
    round: u32,
}
pub fn friend(core: &Core, id: &str) -> bool {
    let named = if core.people.ready {
        core.people.friend(id).is_some_and(|p| crate::people::is_key_of(&p.key, id))
    } else {
        core.net.start.names.as_ref().is_some_and(|ids| ids.contains(id))
    };
    named
        || if core.friends.knows_people() {
            core.friends.knows_friend(id)
        } else {
            core.net.start.numbers.as_ref().is_some_and(|ids| ids.contains(id))
        }
}

pub fn contacts_known(core: &Core) -> bool {
    (core.people.ready || core.net.start.names.is_some()) && (core.friends.knows_people() || core.net.start.numbers.is_some())
}

fn off(text: &str) -> Vec<String> {
    let mut seen = BTreeSet::new();
    text.split(',').filter(|s| !matches!(*s, "" | "p2p" | "lan") && seen.insert(*s)).map(String::from).collect()
}
fn used_in(text: &str, me: &str, now: i64) -> Vec<RouteUsed> {
    let Some(j) = Json::read(text).filter(|j| j.get("v").and_then(Json::int) == Some(1) && j.get_str("me") == Some(me)) else { return vec![] };
    let one = |via: &Json, at: &Json| {
        let route = via.str().filter(|s| !s.is_empty() && s.len() <= 12 && s.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit()));
        if let (Some(via), Some(at)) = (route, at.int().filter(|t| *t > 0)) { (via.to_string(), at) } else { (String::new(), 0) }
    };
    let mut rows = Vec::new();
    for (id, row) in j.get("u").into_iter().flat_map(Json::members) {
        let Some([s, t, c, u]) = row.list().filter(|_| is_hex(id, 32)) else { continue };
        let (sent_by, sent_at) = one(s, t);
        let (came_by, came_at) = one(c, u);
        let last = sent_at.max(came_at);
        if last > 0 && last >= now - 7 * DAY && last <= now + DAY {
            rows.push(RouteUsed { who: id.clone(), sent_by, sent_at, came_by, came_at });
        }
    }
    rows.sort_by_key(|r| r.sent_at.max(r.came_at));
    rows.drain(..rows.len().saturating_sub(200));
    rows
}
pub fn changed(core: &mut Core) {
    if core.net.start.using && !core.is_later(USED) && core.net.board.used(false).is_some() {
        core.later(USED, 8 * SECOND, flush);
    }
}
pub fn save(core: &mut Core) {
    if !core.net.start.using || !core.is_later(USED) && core.net.board.used(false).is_none() {
        return;
    }
    core.not_later(USED);
    flush(core);
}
fn flush(core: &mut Core) {
    if !core.net.start.using {
        return;
    }
    let Some(rows) = core.net.board.used(true) else { return };
    let mut used = Vec::new();
    for r in rows.used {
        if r.sent_at.max(r.came_at) <= core.now - 7 * DAY {
            continue;
        }
        let (s, c) = (r.sent_at > 0, r.came_at > 0);
        used.push((r.who, json!([s.then_some(r.sent_by), s.then_some(r.sent_at), c.then_some(r.came_by), c.then_some(r.came_at)])));
    }
    let value = json!({"v":1,"me":hex(&core.net.board.me()),"u":Map(used)}).to_string();
    running::net_write(core, vec![Kept { name: "used".into(), value }]);
}

struct Pair {
    number: u32,
    room: String,
    token: Zeroizing<String>,
    key: Zeroizing<Vec<u8>>,
    url: Zeroizing<String>,
    joined: bool,
    until: i64,
    link: Option<u32>,
    last: Option<String>,
    said: bool,
}
fn join(core: &mut Core) {
    let link = core.net.board.route(board::RELAY).and_then(|r| r.link);
    let Some(p) = core.net.start.pair.as_mut() else { return };
    if p.joined {
        return;
    }
    if p.until <= core.now {
        let number = p.number;
        leave(core);
        return running::pair_result(core, number, None);
    }
    if let Some(link) = link
        && p.link != Some(link)
    {
        p.link = Some(link);
        let room = p.room.clone();
        let token = p.token.clone();
        links::link_join(core, link, links::LinkJoin { room: &room, token: &token, ro: None, circle: None, recover: false, own: false });
    }
    core.later(PAIR, 500, join);
}
pub fn pair_news(core: &mut Core, link: u32, room: &str, news: &News) {
    let Some(p) = core.net.start.pair.as_mut().filter(|p| p.room == room && p.link == Some(link)) else { return };
    let number = p.number;
    let fresh = matches!(news, News::Joined(_)) && !p.joined;
    let came = matches!(news, News::Came(_)) || matches!(news,News::Joined(who) if !who.is_empty());
    if came {
        p.said = false;
    }
    if fresh {
        p.joined = true;
        let mut url = p.url.to_string();
        if let Some(host) = direct::hub(core).and_then(|hub| for_links(&hub.url)) {
            url.push('@');
            url.push_str(&host);
        }
        core.not_later(PAIR);
        core.later(AGAIN, 6 * SECOND, again);
        running::pair_result(core, number, Some(&url));
    } else if came {
        running::pair_came(core, number);
    } else if matches!(news, News::Refused(_) | News::Unanswered) && !p.joined {
        p.link = None;
    }
}
fn say(core: &mut Core, j: Json) -> bool {
    let Some(p) = core.net.start.pair.as_ref().filter(|p| p.joined) else {
        return false;
    };
    let Some(link) = p.link else {
        return false;
    };
    let packet = seal(&p.key, crate::crypto::BOUND, j.to_string().as_bytes());
    links::link_room_send(core, link, &p.room.clone(), &packet, links::RoomHow::Now, None)
}
fn code(core: &mut Core) {
    if let Some(url) = core.net.start.pair.as_ref().and_then(|p| p.last.clone())
        && say(core, json!({"t":"qr","url":url}))
        && let Some(p) = core.net.start.pair.as_mut()
    {
        p.said = true;
    }
}
fn again(core: &mut Core) {
    code(core);
    if core.net.start.pair.is_some() {
        core.later(AGAIN, 6 * SECOND, again);
    }
}
fn leave(core: &mut Core) {
    core.not_later(PAIR);
    core.not_later(AGAIN);
    if let Some(p) = core.net.start.pair.take() {
        if let Some(link) = p.link {
            links::link_leave(core, link, &p.room);
        }
        running::network_apply(core);
    }
}
pub fn reset(core: &mut Core) {
    // A page can have asked for a room while the board was starting. Let it
    // stop waiting, or withdraw a link issued by the previous account.
    if let Some(number) = core.net.start.pair.as_ref().map(|room| room.number) {
        leave(core);
        running::pair_result(core, number, None);
    }
    core.none_later("routes:");
    let round = core.net.start.round.wrapping_add(1);
    core.net.start = Start { round, ..Start::default() };
}

fn places(core: &mut Core) {
    let s = &mut core.net.start;
    if s.asking > 0 {
        return;
    }
    s.round = s.round.wrapping_add(1);
    let round = s.round;
    s.asking = 1;
    if s.looking {
        core.later(PLACES, MINUTE, places);
    }
    super::outside::circles(core, move |core, list| {
        if core.net.start.round != round {
            return;
        }
        core.net.start.asking = 0;
        let Some(list) = list else { return };
        let mut seen = BTreeSet::new();
        for circle in list.circles {
            for relay in circle.relays {
                let name = relay.name;
                if !seen.insert(name.clone()) {
                    continue;
                }
                let circle = circle.name.clone();
                core.net.start.asking += 1;
                visits::check(core, &relay.address, move |core, answer| {
                    let s = &mut core.net.start;
                    if s.round != round {
                        return;
                    }
                    s.asking -= 1;
                    let place = match answer.what {
                        Ok(Answer::Relay(r)) => r.place,
                        _ => None,
                    };
                    if let Some(old) = s.places.iter_mut().find(|it| it.name == name) {
                        old.up = place.is_some();
                        old.ms = old.up.then_some(answer.took);
                        old.circle = circle;
                        if let Some(p) = place {
                            old.place = p;
                        }
                    } else if let Some(place) = place {
                        s.places.push(CirclePlace { name, circle, place, up: true, ms: Some(answer.took) });
                    }
                });
            }
        }
        core.net.start.places.retain(|p| seen.contains(&p.name));
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::running::tests::Device;
    #[test]
    fn a_room_without_a_network_ends_on_the_deadline_or_board_reset() {
        use crate::running::QUESTIONS;
        use crate::wire::{In, Take};
        for restarting in [false, true] {
            let mut d = Device::new([]);
            let results = |d: &Device| {
                d.asked
                    .iter()
                    .filter(|q| QUESTIONS[q.question as usize].name == "pair_result")
                    .map(|q| {
                        let input = &mut In::new(&q.given);
                        (u32::take(input).unwrap(), <Option<String> as Take>::take(input).unwrap())
                    })
                    .collect::<Vec<_>>()
            };
            d.turn(|c| pair_room_open(c, 42));
            d.wait(SECOND, |_| {});
            assert!(results(&d).is_empty());
            if restarting {
                d.turn(reset);
            } else {
                d.wait(9 * SECOND - 1, |_| {});
                assert!(results(&d).is_empty());
                d.wait(1, |_| {});
            }
            d.wait(10 * SECOND, |_| {});
            assert_eq!(results(&d), vec![(42, None)]);
            assert!(d.core.net.start.pair.is_none());
        }
    }
    #[test]
    fn a_restore_and_a_store_that_cannot_be_read() {
        let old = "bc".repeat(16);
        let mut d =
            Device::new([("hub_device", old.as_str()), ("p2p_id", "id"), ("p2p_card", "card"), ("p2p_told", "told"), ("p2p_helpers_only", "on")]);
        d.now = 123;
        assert_eq!(d.turn(|c| network_device(c, None)).device, old);
        assert!(d.written.is_empty());
        let new = d.turn(|c| network_device(c, Some("")));
        assert_eq!(new.replaced.as_deref(), Some(old.as_str()));
        assert_ne!(new.device, old);
        assert_eq!(new.at, 123);
        for n in ["p2p_id", "p2p_card", "p2p_told"] {
            assert_eq!(d.kept(n), "");
        }
        assert_eq!(d.kept("p2p_helpers_only"), "on");
    }
    #[test]
    fn friends_before_the_rooms_open() {
        let mut core = Core::default();
        let who = "12".repeat(16);
        let peer = |state: &str| NumberPeer { id: Some(who.clone()), state: state.into(), friend: "yes".into() };
        network_contacts(&mut core, Some("[]"), Some(vec![peer("on")]));
        assert!(friend(&core, &who) && contacts_known(&core));
        network_contacts(&mut core, None, None);
        assert!(friend(&core, &who));
        network_contacts(&mut core, None, Some(vec![peer("none")]));
        assert!(!friend(&core, &who));
    }
    #[test]
    fn only_the_relay_with_no_peers() {
        let mut core = Core::default();
        network_want(&mut core, "test", true);
        let plan = network_plan(
            &mut core,
            NetworkPlanInput {
                on: false,
                hosting: false,
                direct: true,
                routes: vec!["hub".into(), "p2p".into()],
                disabled: vec![],
                peers: vec![],
                watch: vec![],
            },
        );
        assert_eq!(plan.start, ["hub"]);
        assert_eq!(plan.stop, ["p2p"]);
        let kept = vec![Kept { name: "net_off".into(), value: "p2p,sms,lan".into() }, Kept { name: "net_direct".into(), value: "on".into() }];
        let hidden = network_choices(kept.clone(), "home", true, true);
        assert_eq!(hidden.off, ["sms"]);
        assert!(!hidden.direct && network_choices(kept, "home", true, false).direct);
    }
    #[test]
    fn the_last_route_belongs_to_this_account_for_a_week() {
        let id = "12".repeat(16);
        let j = json!({"me":"me","v":1,"u":Map(vec![(id.clone(),json!(["hub",DAY,"p2p",2*DAY]))])}).to_string();
        assert!(used_in(&j, "other", 3 * DAY).is_empty());
        assert!(used_in(&j, "me", 10 * DAY).is_empty());
        assert_eq!(used_in(&j, "me", 9 * DAY)[0].who, id);
        assert!(is_sms_number("+1 (415) 555-1212"));
        assert!(!is_sms_number("a1234567"));
    }
}
