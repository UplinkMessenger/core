//! How a connection leaves this device. HTTP clients and the relay use the same choice, including
//! while Tor or the hop is still opening.
use crate::json::Json;
use crate::running::Core;
use crate::time::SECOND;
use crate::{calls, names, wire};
use std::net::IpAddr;

const WAY: &str = "net_tunnel";
const HOP: &str = "net_hop";
const HOPS: &str = "net_hops";
const ONIONS: &str = "net_onions";

names! {
    pub enum TunnelWay {
        Off,
        Hop,
        Tor,
    }
    pub enum WayOut {
        Direct,
        Hop,
        Tor,
        Vpn,
        HopClosed,
        TorClosed,
        TlsOnly,
    }
    pub enum TunnelNo {
        Address,
        SameRelay,
        NoHop,
        NoRoute,
        NoTor,
    }
    pub enum RewardFailure {
        Missing,
        Status,
        Refused,
    }
    pub enum RouteMarkState {
        Off,
        Ready,
        Coming,
        Trouble,
        Waiting,
    }
}

wire! {
    pub struct OnionName {
        pub host: String,
        pub address: String,
    }
    pub struct TunnelChoices {
        pub way: TunnelWay,
        pub hop: String,
        pub two_hops: bool,
        pub onions: Vec<OnionName>,
    }
    /// The exits that are open on the device. Ports and passwords stay there.
    pub struct Exits<'a> {
        pub way: TunnelWay,
        pub relay: &'a str,
        pub hop: &'a str,
        pub known: bool,
        pub onion: Option<&'a str>,
        pub open: bool,
        pub vpn: bool,
    }
    pub struct DialPlan {
        pub way: WayOut,
        pub secure: bool,
        pub host: String,
        pub port: u32,
        pub isolation: Option<String>,
        pub within: i64,
        pub proxy_within: i64,
    }
    pub struct HopChoice {
        pub address: String,
        pub plain: bool,
        pub no: Option<TunnelNo>,
    }
    pub struct RouteStatus<'a> {
        pub id: &'a str,
        pub off: bool,
        pub up: bool,
        pub connecting: bool,
        pub failed: bool,
    }
    pub struct RecentGroup {
        pub gone: bool,
        pub members: Vec<String>,
    }
    pub struct RecentRoute {
        pub group: bool,
        pub index: u32,
        pub last: String,
        pub at: i64,
    }
    pub struct RecentRoutes {
        pub rows: Vec<RecentRoute>,
        pub more: bool,
    }
    pub struct RewardClaim {
        pub body: Vec<u8>,
        pub time: i64,
        pub words: Vec<u8>,
    }
    pub struct RewardRules {
        pub daily: i64,
        pub per_step: i64,
        pub step: i64,
        pub most: i64,
        pub up: f64,
        pub every: i64,
        pub proofs: bool,
        pub quorum: Option<i64>,
    }
    pub struct RewardedRelay {
        pub relay: String,
        pub host: String,
        pub linked: bool,
        pub probes: i64,
        pub up: i64,
        pub bytes: i64,
        pub paid: i64,
        pub last: i64,
        pub seen: Option<i64>,
        pub uptime: Option<f64>,
    }
    pub struct RewardList {
        pub rules: RewardRules,
        pub relays: Vec<RewardedRelay>,
        pub relay: String,
        pub host: String,
        pub failed: Option<RewardFailure>,
        pub problem: Option<String>,
    }
    pub struct RouteSummary {
        pub id: String,
        pub state: RouteMarkState,
    }
}

#[derive(Default)]
pub struct Ways {
    tunnel: bool,
    vpn: bool,
}

pub(crate) fn hidden(core: &Core) -> bool {
    core.net.ways.tunnel || core.net.ways.vpn
}

calls! {
    now {
        /// Newest conversations first, with a group placed by the last of its members to send or hear.
        pub fn recent_routes(used: Vec<super::board::RouteUsed>, groups: Vec<RecentGroup>) -> RecentRoutes {
            let mut rows = Vec::new();
            let mut times = std::collections::HashMap::new();
            for (i, r) in used.into_iter().enumerate() {
                let came = !r.came_by.is_empty() && (r.sent_by.is_empty() || r.came_at > r.sent_at);
                let (last, at) = if came { (r.came_by, r.came_at) } else { (r.sent_by, r.sent_at) };
                times.insert(r.who, at);
                rows.push(RecentRoute { group: false, index: i as u32, last, at });
            }
            for (i, g) in groups.into_iter().enumerate() {
                if g.gone {
                    continue;
                }
                let Some(&at) = g.members.iter().filter_map(|m| times.get(m)).max() else { continue };
                rows.push(RecentRoute { group: true, index: i as u32, last: String::new(), at });
            }
            rows.sort_by_key(|r| std::cmp::Reverse(r.at));
            let more = rows.len() > 20;
            rows.truncate(20);
            RecentRoutes { rows, more }
        }
        /// The bytes a hosting claim is sent and authenticated with.
        pub fn reward_claim(hub: &str, path: &str, now: i64, last: i64) -> RewardClaim {
            let body = crate::json!({"hub":hub.trim()}).to_string().into_bytes();
            let time = now.max(last.saturating_add(1));
            let sha = crate::files::hex(&crate::crypto::sha256(&body));
            let words = crate::relays::request::words_to_sign("files", "POST", path, time, &sha);
            RewardClaim { body, time, words }
        }
        pub fn reward_list(status: u32, body: &[u8]) -> RewardList {
            let result = std::str::from_utf8(body).ok().and_then(Json::read).unwrap_or(Json::Null);
            let problem = result.get_str("err").map(str::to_owned);
            let failed = if result.map().is_none() && (status == 404 || status < 300) {
                Some(RewardFailure::Missing)
            } else if status >= 300 && problem.is_some() {
                Some(RewardFailure::Refused)
            } else if result.map().is_none() || status >= 300 {
                Some(RewardFailure::Status)
            } else {
                None
            };
            let row = result.get("rules").unwrap_or(&Json::Null);
            let n = |key| row.get(key).and_then(Json::whole);
            let rules = RewardRules {
                daily: n("daily").unwrap_or(20),
                per_step: n("perStep").unwrap_or(1),
                step: n("step").unwrap_or(10 << 20),
                most: n("most").unwrap_or(200),
                up: row.get("up").and_then(Json::real).unwrap_or(0.9),
                every: n("every").unwrap_or(10),
                proofs: row.get("proofs") == Some(&Json::Bool(true)),
                quorum: n("quorum"),
            };
            let relays = result
                .get("relays")
                .and_then(Json::list)
                .unwrap_or_default()
                .iter()
                .filter_map(|row| {
                    let n = |key| row.get(key).and_then(Json::whole).unwrap_or(0);
                    let probes = n("probes");
                    let up = n("up");
                    Some(RewardedRelay {
                        relay: row.get_str("relay")?.into(),
                        host: row.get_str("host")?.into(),
                        linked: row.get("linked") == Some(&Json::Bool(true)),
                        probes,
                        up,
                        bytes: n("bytes"),
                        paid: n("paid"),
                        last: n("last"),
                        seen: row.get("seen").and_then(Json::whole),
                        uptime: (probes != 0).then(|| up as f64 / probes as f64),
                    })
                })
                .collect();
            RewardList {
                rules,
                relays,
                relay: result.get_str("relay").unwrap_or_default().into(),
                host: result.get_str("host").unwrap_or_default().into(),
                failed,
                problem,
            }
        }

        /// Read the device's choices before a connection can be made.
        pub fn tunnel_choices(way: &str, hop: &str, hops: &str, onions: &str) -> TunnelChoices {
            let way = match way {
                "hop" => TunnelWay::Hop,
                "tor" => TunnelWay::Tor,
                _ => TunnelWay::Off,
            };
            let onions = Json::read(onions)
                .unwrap_or(Json::Null)
                .members()
                .iter()
                .filter_map(|(h, a)| Some(OnionName { host: h.clone(), address: a.str()?.to_owned() }))
                .collect();
            TunnelChoices { way, hop: hop.to_owned(), two_hops: hops == "2", onions }
        }
        pub fn tunnel_local(host: &str) -> bool {
            let name = host.strip_prefix('[').and_then(|h| h.strip_suffix(']')).unwrap_or(host);
            if name == "localhost" || name.ends_with(".localhost") || name.ends_with(".local") {
                return true;
            }
            match name.parse::<IpAddr>() {
                Ok(IpAddr::V4(ip)) => ip.is_private() || ip.is_link_local() || ip.is_loopback() || matches!(ip.octets(), [100, 64..=127, _, _]),
                Ok(IpAddr::V6(ip)) => ip.is_loopback() || ip.is_unicast_link_local() || ip.is_unique_local(),
                _ => false,
            }
        }
        /// A hop must be different from the relay it dials. Check this before contacting it.
        pub fn tunnel_hop(typed: &str, relay: &str) -> HopChoice {
            let Some((host, port)) = address(typed) else { return HopChoice { address: String::new(), plain: false, no: Some(TunnelNo::Address) } };
            let no = host.eq_ignore_ascii_case(relay).then_some(TunnelNo::SameRelay);
            let plain = tunnel_local(&host);
            let address = match port {
                None | Some(443 | 80) => host,
                Some(p) => format!("{host}:{p}"),
            };
            HopChoice { address, plain, no }
        }
        /// Where the hop says it can take a connection.
        pub fn tunnel_destinations(body: &str) -> Option<Vec<String>> {
            let json = Json::read(body)?;
            if json.get("hop") != Some(&Json::Bool(true)) {
                return None;
            }
            Some(json.get("to")?.list()?.iter().filter_map(|it| Some(it.str()?.to_lowercase())).collect())
        }
        pub fn tunnel_check(way: TunnelWay, tor: bool, relay: &str, destinations: Option<Vec<String>>) -> Option<TunnelNo> {
            match way {
                TunnelWay::Tor if !tor => Some(TunnelNo::NoTor),
                TunnelWay::Hop => match destinations {
                    None => Some(TunnelNo::NoHop),
                    Some(to) if !relay.is_empty() && !to.iter().any(|s| s.eq_ignore_ascii_case(relay)) => Some(TunnelNo::NoRoute),
                    _ => None,
                },
                _ => None,
            }
        }
        pub fn tunnel_port(scheme: &str, port: u32) -> u32 {
            if port != 0 {
                port
            } else if matches!(scheme, "https" | "wss") {
                443
            } else {
                80
            }
        }
        pub fn tunnel_dial(exits: Exits, host: &str, scheme: &str, port: u32, direct: i64) -> DialPlan {
            let secure = matches!(scheme, "https" | "wss");
            let h = host.to_lowercase();
            let remote = !tunnel_local(&h);
            let tor = remote && exits.way == TunnelWay::Tor;
            let hop = remote
                && exits.way == TunnelWay::Hop
                && address(exits.hop).is_none_or(|(name, _)| name != h)
                && (exits.relay.eq_ignore_ascii_case(&h) || exits.known);
            let way = if tor {
                if exits.open { WayOut::Tor } else { WayOut::TorClosed }
            } else if hop {
                if !exits.open {
                    WayOut::HopClosed
                } else if !secure {
                    WayOut::TlsOnly
                } else {
                    WayOut::Hop
                }
            } else if remote && exits.vpn {
                WayOut::Vpn
            } else {
                WayOut::Direct
            };
            let extra = if tor || h.ends_with(".onion") {
                120 * SECOND
            } else if way == WayOut::Vpn {
                30 * SECOND
            } else {
                0
            };
            let proxy_within = if way == WayOut::Vpn { 30 * SECOND } else { 120 * SECOND };
            let target = if tor { exits.onion.unwrap_or(host) } else { host };
            DialPlan {
                way,
                secure,
                host: target.to_owned(),
                port: tunnel_port(scheme, port),
                isolation: tor.then_some(h),
                within: direct.saturating_add(extra),
                proxy_within,
            }
        }
        pub fn tunnel_learn(host: &str, onion: &str) -> Option<OnionName> {
            let name = onion.strip_suffix(".onion")?;
            let host = host.to_lowercase();
            if host.is_empty()
                || host.ends_with(".onion")
                || name.len() != 56
                || !name.bytes().all(|c| c.is_ascii_lowercase() || (b'2'..=b'7').contains(&c))
            {
                return None;
            }
            Some(OnionName { host, address: onion.to_owned() })
        }
        /// The order on the network page, including Direct while it is stopped.
        pub fn route_order(routes: Vec<String>, order: Vec<String>, direct: bool) -> Vec<String> {
            let mut routes = routes;
            if direct && !routes.iter().any(|id| id == "p2p") {
                let at = |id: &str| order.iter().position(|it| it == id).unwrap_or(order.len());
                let pos = routes.iter().position(|id| at(id) > at("p2p")).unwrap_or(routes.len());
                routes.insert(pos, "p2p".into());
            }
            routes
        }
        pub fn route_summary(on: bool, anyone: bool, routes: Vec<RouteStatus>) -> Vec<RouteSummary> {
            routes
                .into_iter()
                .map(|r| {
                    let state = if r.off || !on {
                        RouteMarkState::Off
                    } else if !anyone {
                        RouteMarkState::Waiting
                    } else if r.up {
                        RouteMarkState::Ready
                    } else if r.connecting {
                        RouteMarkState::Coming
                    } else if r.failed {
                        RouteMarkState::Trouble
                    } else {
                        RouteMarkState::Off
                    };
                    RouteSummary { id: r.id.into(), state }
                })
                .collect()
        }
    }
    turn {
        /// Records the way in use before Direct is allowed to start.
        pub fn ways_open(core: &mut Core, way: TunnelWay, vpn: bool) -> bool {
            core.net.ways = Ways { tunnel: way != TunnelWay::Off, vpn };
            hidden(core)
        }
        pub fn ways_choose(core: &mut Core, way: TunnelWay, hop: &str) {
            if way == TunnelWay::Hop {
                core.keep(HOP, hop.into());
            }
            core.keep(
                WAY,
                match way {
                    TunnelWay::Hop => "hop",
                    TunnelWay::Tor => "tor",
                    TunnelWay::Off => "",
                }
                .into(),
            );
            core.net.ways.tunnel = way != TunnelWay::Off;
        }
        pub fn ways_two_hops(core: &mut Core, on: bool) {
            core.keep(HOPS, if on { "2" } else { "" }.into());
        }
        pub fn ways_onion(core: &mut Core, host: &str, onion: &str) {
            let Some(name) = tunnel_learn(host, onion) else { return };
            let mut all = Json::read(core.kept(ONIONS)).unwrap_or(Json::Null).into_map();
            all.set(&name.host, name.address);
            core.keep(ONIONS, Json::Map(all).to_string());
        }
    }
}

fn address(typed: &str) -> Option<(String, Option<u16>)> {
    let text = typed.trim();
    let place = text.split_once("://").map_or(text, |(_, s)| s).split(['/', '?', '#']).next()?;
    let end = if place.starts_with('[') { place.find(']')? + 1 } else { place.find(':').unwrap_or(place.len()) };
    let host = place[..end].to_ascii_lowercase();
    let port = if end == place.len() { None } else { Some(place[end..].strip_prefix(':')?.parse().ok()?) };
    if host.is_empty() || !host.bytes().all(|c| c.is_ascii_alphanumeric() || b".-[]:".contains(&c)) {
        return None;
    }
    Some((host, port))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn claims_and_uptime() {
        let claim = reward_claim(" wss://example.test/hub ", "/rewards/claim", 4, 5);
        assert_eq!(claim.body, br#"{"hub":"wss://example.test/hub"}"#);
        assert!(claim.words.starts_with(b"ghost-files v1\nPOST\n/rewards/claim\n6\n"));
        let list = reward_list(200, br#"{"relays":[{"relay":"one","host":"test","probes":4,"up":3},{}]}"#);
        assert_eq!(list.rules.step, 10 << 20);
        assert_eq!(list.relays.len(), 1);
        assert_eq!(list.relays[0].uptime, Some(0.75));
        assert_eq!(reward_list(404, b"").failed, Some(RewardFailure::Missing));
    }

    #[test]
    fn recorded_dials_and_addresses() {
        let cases: serde_json::Value = serde_json::from_str(include_str!("../../vectors/ways_v1.json")).unwrap();
        for row in cases["dial"].as_array().unwrap() {
            let host = row[0].as_str().unwrap();
            let way = tunnel_choices(row[1].as_str().unwrap(), "", "", "").way;
            let exits =
                Exits { way, relay: "a.test", hop: "b.test:8443", known: host == "c.test", onion: None, open: true, vpn: row[2].as_bool().unwrap() };
            let dial = tunnel_dial(exits, host, "wss", 0, 10_000);
            assert_eq!(dial.port, 443);
            assert_eq!(tunnel_local(&host.to_lowercase()), row[3]);
            assert_eq!(matches!(dial.way, WayOut::Hop | WayOut::Tor), row[4]);
            assert_eq!(dial.within, row[5]);
        }
        for (typed, expected) in cases["hop"].as_object().unwrap() {
            let result = tunnel_hop(typed, "");
            assert_eq!(result.no.is_none().then_some(result.address.as_str()), expected.as_str());
        }
    }
    #[test]
    fn opening_a_tunnel_keeps_its_destinations() {
        let exits = |way, open| Exits { way, relay: "relay.test", hop: "hop.test", known: false, onion: Some("secret.onion"), open, vpn: true };
        assert_eq!(tunnel_dial(exits(TunnelWay::Tor, false), "relay.test", "wss", 0, 0).way, WayOut::TorClosed);
        assert_eq!(tunnel_dial(exits(TunnelWay::Hop, false), "relay.test", "wss", 0, 0).way, WayOut::HopClosed);
        assert_eq!(tunnel_dial(exits(TunnelWay::Hop, true), "relay.test", "ws", 0, 0).way, WayOut::TlsOnly);
        let plan = tunnel_dial(exits(TunnelWay::Tor, true), "RELAY.test", "https", 0, 0);
        assert_eq!(plan.isolation.as_deref(), Some("relay.test"));
        assert_eq!(plan.host, "secret.onion");
        assert_eq!(tunnel_hop("relay.test:443", "relay.test").no, Some(TunnelNo::SameRelay));
        assert_eq!(tunnel_check(TunnelWay::Hop, false, "one", Some(vec!["two".into()])), Some(TunnelNo::NoRoute));
    }
}
