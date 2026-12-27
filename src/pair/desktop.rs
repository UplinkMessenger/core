//! Choosing and maintaining the computer's route to one phone.
//! Time comes from the socket host in microseconds, including test clocks.
use super::outside::{mode, pair_label};
use crate::json::Json;
use crate::{calls, json, wire};
use std::collections::HashSet;

wire! {
    pub struct PairPeer {
        pub host: String,
        pub port: u32,
    }
    /// Carried unchanged between looks. A new pairing can try its channel immediately.
    pub struct PairBackoff {
        pub upgraded: i64,
        pub retry_at: i64,
        pub failures: u32,
    }
    pub struct PairLook {
        pub next: PairBackoff,
        pub local: Vec<PairPeer>,
        pub close: bool,
        pub url: Option<String>,
        pub token: Option<String>,
        pub try_relay: bool,
    }
    pub struct PairTimeout {
        pub connect: i64,
        pub hello: i64,
    }
    pub struct PairRelayState {
        pub joined: bool,
        pub peer: bool,
        pub end: bool,
    }
    pub struct PairMode {
        pub accepted: bool,
        pub disconnect: bool,
    }
}

pub(super) fn peers(given: Vec<String>, remembered: Option<&str>, found: Vec<String>) -> Vec<PairPeer> {
    let mut seen = HashSet::new();
    given
        .iter()
        .map(String::as_str)
        .chain(remembered)
        .chain(found.iter().map(String::as_str))
        .filter_map(pair_peer)
        .filter(|p| seen.insert((p.host.clone(), p.port)))
        .collect()
}

pub(super) fn retry_millis(failures: u32) -> i64 {
    if failures == 0 { 0 } else { 2000 << (failures.min(5) - 1) }
}

fn relay_url(key: &[u8], how: &str, relay: &str) -> Option<String> {
    let relay = relay.trim();
    if how == "local" || relay.is_empty() {
        return None;
    }
    Some(format!("{}/{}", relay.trim_end_matches('/'), pair_label(key, "relay channel")?))
}

calls! {
    now {
        /// The last colon separates the port even for unbracketed IPv6.
        pub fn pair_peer(text: &str) -> Option<PairPeer> {
            let (host, port) = text.trim().rsplit_once(':')?;
            let host = host.strip_prefix('[').and_then(|v| v.strip_suffix(']')).unwrap_or(host);
            let port = port.trim();
            let port = port.strip_prefix('+').unwrap_or(port);
            let port = match port.strip_prefix("0x").or_else(|| port.strip_prefix("0X")) {
                Some(hex) if hex.bytes().all(|b| b.is_ascii_hexdigit()) => u16::from_str_radix(hex,16).ok()?,
                _ if port.bytes().all(|b| b.is_ascii_digit()) => port.parse::<u16>().ok()?,
                _ => return None,
            };
            (port > 0 && !host.is_empty()).then(|| PairPeer { host:host.to_owned(), port:port.into() })
        }
        pub fn pair_peer_text(host: &str, port: i64) -> String {
            if host.contains(':') { format!("[{host}]:{port}") } else { format!("{host}:{port}") }
        }
        pub fn pair_relay_greeting(token: &str, temporary: bool) -> String {
            json!({"auth":token,"role":"desk"}).and("temp",temporary.then_some(true)).to_string()
        }
        pub fn pair_relay_state(message: &str, joined: bool, peer: bool) -> Option<PairRelayState> {
            let value = Json::read(message)?;
            if !matches!(value, Json::Map(_)) { return None }
            let accepted = value.get("ok").and_then(Json::bool) == Some(true);
            let presence = value.get("peer");
            let dropped = value.get("dropped").and_then(Json::bool) == Some(true);
            let next = if accepted || presence.is_some() {
                presence.and_then(Json::bool) == Some(true)
            } else { peer && !dropped };
            Some(PairRelayState { joined: joined || accepted, peer:next, end:!accepted && !next && (presence.is_some() || dropped) })
        }
        pub fn pair_expired(age: i64, lifetime: i64) -> bool {
            age > lifetime
        }
        pub fn pair_offer_mode(how: &str, relay: &str) -> String {
            if relay.trim().is_empty() { "local".into() } else { how.to_owned() }
        }
        pub fn pair_mode(how: &str, relay: Option<&str>, via: Option<&str>) -> PairMode {
            PairMode {
                accepted: mode(how) && (how == "local" || relay != Some("")),
                disconnect: matches!((how,via), ("local", Some("relay")) | ("relay", Some("local"))),
            }
        }
        pub fn pair_forget_channel(key: &[u8], how: &str, relay: &str, url: &str, temporary: bool, closed: bool) -> bool {
            !temporary && !closed && relay_url(key,how,relay).as_deref() == Some(url)
        }
        pub fn pair_backoff(previous: Option<PairBackoff>, joined: bool) -> PairBackoff {
            let mut next = previous.unwrap_or(PairBackoff { upgraded: 0, retry_at: 0, failures: 0 });
            if joined { next.failures = 0 } else { next.retry_at = 0 }
            next
        }
        /// Hold the relay ready while trying the LAN. Once live, only a periodic upgrade is needed.
        pub fn pair_look(
            previous: Option<PairBackoff>, now: i64, interval: i64, upgrade: i64,
            key: Option<&[u8]>, how: &str, relay: &str, refused: bool, live: &str, held: Option<&str>, closed: bool,
            given: Vec<String>, remembered: Option<&str>, found: Vec<String>,
        ) -> PairLook {
            let mut next = previous.unwrap_or_else(||pair_backoff(None, false));
            let key = key.filter(|_| !refused);
            let url = key.and_then(|k|relay_url(k,how,relay));
            let close = held.is_some() && (closed || held != url.as_deref());
            if close && held == url.as_deref() {
                next.failures = next.failures.saturating_add(1);
                let delay = if interval < 1_000_000 { interval } else { retry_millis(next.failures) * 1000 };
                next.retry_at = now.saturating_add(delay);
            }
            let token = if url.is_some() && (held.is_none() || close) && now >= next.retry_at {
                key.and_then(|k|pair_label(k,"relay token"))
            } else { None };
            let upgrading = live == "relay" && now.saturating_sub(next.upgraded) >= upgrade;
            let local = if key.is_some() && how != "relay" && (live.is_empty() || upgrading) {
                if upgrading { next.upgraded = now }
                peers(given, remembered, found)
            } else { vec![] };
            PairLook { next, local, close, token, try_relay: url.is_some() && live.is_empty(), url }
        }
        /// A ready fallback gives all local addresses a single connect budget.
        pub fn pair_timeout(pairing: bool, live: bool, joined: bool, peer: bool, elapsed: i64, connect: i64, hello: i64) -> Option<PairTimeout> {
            let fallback = !pairing && !live && joined && peer;
            let left = if fallback { connect.saturating_sub(elapsed) } else { connect };
            if fallback && left <= 0 { return None }
            Some(PairTimeout { connect:left, hello:if fallback { hello.min(connect) } else { hello } })
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn remembered_peers() {
        let rows = peers(
            vec![" [fe80::1%en0]:47811 ".into(), "home:0001".into()],
            Some("[home]:1"),
            vec!["name:0x50".into(), "::1: 443".into(), "[host]:+65535".into(), "[]:9".into(), "home:65536".into()],
        );
        assert_eq!(
            rows.iter().map(|p| pair_peer_text(&p.host, p.port.into())).collect::<Vec<_>>(),
            ["[fe80::1%en0]:47811", "home:1", "name:80", "[::1]:443", "host:65535"]
        );
    }

    #[test]
    fn retry_and_budget() {
        assert_eq!((0..=6).map(retry_millis).collect::<Vec<_>>(), [0, 2000, 4000, 8000, 16000, 32000, 32000]);
        assert_eq!(pair_timeout(false, false, true, true, 100, 1500, 8000), Some(PairTimeout { connect: 1400, hello: 1500 }));
        assert_eq!(pair_timeout(false, false, true, true, 1500, 1500, 8000), None);
        assert_eq!(pair_timeout(true, false, true, true, 1500, 1500, 8000).unwrap().hello, 8000);
        let key = [7; 32];
        let look = |prev, now, live, held, closed| {
            pair_look(
                prev,
                now,
                3_000_000,
                15_000_000,
                Some(&key),
                "both",
                " wss://r/// ",
                false,
                live,
                held,
                closed,
                vec!["a:1".into()],
                None,
                vec![],
            )
        };
        let first = look(None, 1, "", None, false);
        assert!(first.try_relay && first.token.is_some() && !first.local.is_empty());
        let held = first.url.as_deref();
        let lost = look(Some(first.next), 2, "", held, true);
        assert!(lost.close && lost.token.is_none());
        let later = look(Some(lost.next), 2_000_002, "", None, false);
        assert!(later.token.is_some());
        let upgrade = look(Some(later.next), 15_000_000, "relay", held, false);
        assert!(!upgrade.try_relay && !upgrade.local.is_empty());
        assert!(look(Some(upgrade.next), 16_000_000, "relay", held, false).local.is_empty());
    }
}
