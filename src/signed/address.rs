//! The addresses of relays: a hub's own (`wss://relay.example.com/hub`), one of a relay behind another relay
//! (`ghost-relay://NAME?via=...`), and the link that hands one over. They are read strictly: an address that two readers
//! could take for two places is no address.
use super::{NAME, is_hex};
use crate::files::unhex;
use crate::text::units;
use std::collections::HashMap;
use std::fmt::Write;
use std::net::{Ipv4Addr, Ipv6Addr};

const LONGEST: usize = 200;
const LONGEST_HOSTED: usize = 400;
const LONGEST_HOST: usize = 120;

/// The last part of the names that lead nowhere but the network one is on.
const LOCAL: [&str; 10] = ["localhost", "local", "internal", "intranet", "lan", "home", "corp", "localdomain", "arpa", "private"];

/// A hub's address in its parts.
struct Hub<'a> {
    secure: bool,
    /// In small letters; an IPv6 one with its brackets.
    host: String,
    /// With its colon; nothing where it is the usual one.
    port: String,
    path: &'a str,
}

impl<'a> Hub<'a> {
    fn read(address: &'a str) -> Option<Self> {
        let (scheme, rest) = address.split_once("://").filter(|_| address.len() <= LONGEST)?;
        let secure = scheme.eq_ignore_ascii_case("wss");
        let (place, path) = rest.split_at(rest.find('/').unwrap_or(rest.len()));
        let (host, port) = read_place(place)?;
        let fits = path.bytes().all(|c| c.is_ascii_alphanumeric() || b"-._~!$&'()*+,;=:@/".contains(&c))
            && !path.split('/').any(|part| part == "." || part == "..");
        let port = port.filter(|&port| port != if secure { 443 } else { 80 }).map(|port| format!(":{port}")).unwrap_or_default();
        ((secure || scheme.eq_ignore_ascii_case("ws")) && fits).then(|| Self { secure, host, port, path: path.trim_end_matches('/') })
    }

    fn is_local(&self) -> bool {
        if let Some(v6) = self.host.strip_prefix('[').and_then(|host| host.strip_suffix(']')) {
            return v6 == "::1" || v6.parse::<Ipv6Addr>().is_ok_and(|it| it.is_unique_local());
        }
        match self.host.parse::<Ipv4Addr>() {
            Ok(v4) => v4.is_private() || v4.is_loopback(),
            Err(_) => self.host.ends_with(".local"),
        }
    }
}

/// A host and the port after it, if there is one. A host whose last part is a number is an IPv4 address and must be a whole
/// one, or some would take it for another than others do.
fn read_place(place: &str) -> Option<(String, Option<u16>)> {
    let end = if place.starts_with('[') { place.find(']')? + 1 } else { place.find(':').unwrap_or(place.len()) };
    let (host, port) = (place[..end].to_ascii_lowercase(), &place[end..]);
    let port = match port.strip_prefix(':') {
        Some(digits) if !digits.starts_with(['0', '+']) => Some(digits.parse().ok()?),
        None if port.is_empty() => None,
        _ => return None,
    };
    let label = |label: &str| !label.is_empty() && label.bytes().all(|c| c.is_ascii_alphanumeric() || b"-_".contains(&c));
    let last = host.rsplit('.').next()?;
    let number = last.bytes().all(|c| c.is_ascii_digit()) || last.strip_prefix("0x").is_some_and(|rest| rest.bytes().all(|c| c.is_ascii_hexdigit()));
    let fits = match host.strip_prefix('[') {
        Some(rest) => rest.strip_suffix(']')?.parse::<Ipv6Addr>().is_ok(),
        None if number => host.parse::<Ipv4Addr>().is_ok(),
        None => host.split('.').all(label),
    };
    fits.then_some((host, port))
}

/// A hub's address in the one way it is kept and compared. None for what is none.
pub fn hub(address: &str) -> Option<String> {
    let hub = Hub::read(address)?;
    Some(format!("{}://{}{}{}", if hub.secure { "wss" } else { "ws" }, hub.host, hub.port, hub.path))
}

/// The host an account is shown at, of one of its homes, with its port where that is not the usual one.
pub fn host_of_home(address: &str) -> Option<String> {
    let address = if let Some(hosted) = GhostRelay::read(address) { hosted.via? } else { address.into() };
    let hub = Hub::read(&address)?;
    Some(hub.host.replace(['[', ']'], "") + &hub.port)
}

/// Whether it can be the relay in `maya@relay.example.com`: a name of two parts or more in small letters, with a port if
/// it needs one.
pub fn is_relay_host(host: &str) -> bool {
    let label = |label: &str| label.len() <= 63 && !label.starts_with('-') && !label.ends_with('-');
    let small = host.bytes().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || b".-:".contains(&c));
    host.len() <= LONGEST_HOST && small && read_place(host).is_some_and(|(name, _)| name.contains('.') && name.split('.').all(label))
}

pub fn hub_of_host(host: &str) -> Option<String> {
    hub(&format!("wss://{host}/hub")).filter(|_| is_relay_host(host))
}

/// Whether a relay someone else named may be asked: one on the public internet, at the usual port.
pub fn may_ask(host: &str) -> bool {
    let Some((name, port)) = read_place(host).filter(|_| is_relay_host(host)) else { return false };
    let public = match name.parse() {
        Ok(v4) => is_public(v4),
        Err(_) => !LOCAL.iter().any(|last| name.ends_with(&format!(".{last}"))),
    };
    port.is_none_or(|port| port == 443) && public
}

/// Whether an IPv4 address is one on the public internet.
pub fn is_public(it: Ipv4Addr) -> bool {
    !matches!(
        it.octets(),
        [0 | 10 | 127 | 224..=255, ..]
            | [100, 64..=127, ..]
            | [169, 254, ..]
            | [172, 16..=31, ..]
            | [192, 168, ..]
            | [192, 0, 0 | 2, _]
            | [192, 88, 99, _]
            | [198, 18 | 19, ..]
            | [198, 51, 100, _]
            | [203, 0, 113, _]
    )
}

/// The address of a relay that is reached through another: its name, the key of the device that is it, and the hub it
/// waits at.
#[derive(Clone, Debug, PartialEq)]
pub struct GhostRelay {
    pub relay: String,
    pub node: Option<String>,
    pub via: Option<String>,
}

impl GhostRelay {
    pub fn read(text: &str) -> Option<Self> {
        let text = units::trim(text);
        let (relay, mut asked) = read_asked(text, "ghost-relay").filter(|(relay, _)| text.len() <= LONGEST_HOSTED && is_hex(relay, NAME))?;
        let node = asked.remove("n").map(|node| node.to_ascii_lowercase());
        let via = asked.remove("via").map(|via| hub(&via).filter(|hub| hub.ends_with("/hub")));
        let fits = node.as_ref().is_none_or(|node| is_hex(node, 64..=64)) && via != Some(None);
        fits.then(|| Self { relay, node, via: via.flatten() })
    }

    /// The host that signs for it.
    pub fn signed_host(&self) -> &str {
        self.node.as_ref().unwrap_or(&self.relay)
    }
}

/// The address, as it is read back.
impl std::fmt::Display for GhostRelay {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let node = self.node.as_ref().map(|node| format!("n={node}"));
        let via = self.via.as_ref().map(|via| format!("via={}", escaped(via)));
        write!(f, "ghost-relay://{}", self.relay)?;
        node.into_iter().chain(via).enumerate().try_for_each(|(i, one)| write!(f, "{}{one}", if i == 0 { '?' } else { '&' }))
    }
}

pub fn is_ghost_relay(text: &str) -> bool {
    units::trim(text).split_once("://").is_some_and(|(scheme, _)| scheme.eq_ignore_ascii_case("ghost-relay"))
}

/// The hub of a relay on the network one is on.
pub fn local_hub(address: &str, port: u16) -> String {
    if address.contains(':') { format!("ws://[{address}]:{port}/hub") } else { format!("ws://{address}:{port}/hub") }
}

/// Whether a hub is on the network one is on, the only kind that is asked without TLS.
pub fn is_local_hub(address: &str) -> bool {
    Hub::read(address).is_some_and(|hub| !hub.secure && hub.is_local())
}

/// The link that hands over a relay's address.
pub fn relay_link(address: &str) -> String {
    format!("ghostmsg://relay?a={}", escaped(address))
}

/// The address such a link hands over: of a relay behind another, or of a hub on the network one is on.
pub fn relay_from_link(text: &str) -> Option<String> {
    let (_, asked) = read_asked(units::trim(text), "ghostmsg").filter(|(what, _)| what == "relay")?;
    let address = asked.get("a")?;
    let hosted = GhostRelay::read(address).map(|hosted| hosted.to_string());
    hosted.or_else(|| hub(address).filter(|hub| hub.ends_with("/hub") && is_local_hub(hub)))
}

/// Of `scheme://NAME?...`, the name in small letters and what is asked after it.
fn read_asked(text: &str, scheme: &str) -> Option<(String, HashMap<String, String>)> {
    let (_, rest) = text.split_once("://").filter(|(its, _)| its.eq_ignore_ascii_case(scheme))?;
    let (name, query) = rest.split_once('?').unwrap_or((rest, ""));
    Some((name.strip_suffix('/').unwrap_or(name).to_ascii_lowercase(), read_query(query)?))
}

/// What is asked after an address's `?`, by its names. None where a letter has no place in an address, an escape is no
/// text, or a name is there twice.
pub(super) fn read_query(query: &str) -> Option<HashMap<String, String>> {
    let mut all = HashMap::new();
    for part in query.split('&').filter(|part| !part.is_empty()) {
        let (name, said) = part.split_once('=').unwrap_or((part, ""));
        if all.insert(unescaped(name)?, unescaped(said)?).is_some() {
            return None;
        }
    }
    Some(all)
}

fn unescaped(text: &str) -> Option<String> {
    if !text.bytes().all(|c| c.is_ascii_alphanumeric() || b"-._~!$'()*+,;=:@/?%".contains(&c)) {
        return None;
    }
    let spaced = text.replace('+', " ");
    let mut parts = spaced.split('%');
    let mut bytes = parts.next()?.as_bytes().to_vec();
    for part in parts {
        bytes.extend(unhex(part.get(..2)?)?);
        bytes.extend(&part.as_bytes()[2..]);
    }
    String::from_utf8(bytes).ok()
}

/// A text as a value after an address's `?`.
pub(super) fn escaped(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.bytes() {
        match c {
            b' ' => out.push('+'),
            _ if c.is_ascii_alphanumeric() || b"-._~".contains(&c) => out.push(c as char),
            _ => write!(out, "%{c:02X}").expect("room"),
        }
    }
    out
}
