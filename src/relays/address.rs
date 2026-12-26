//! Where a relay is: at a server's address, as `wss://relay.example/hub`, or in someone's app, as `ghost-relay://` and the
//! relay's name, with the device it runs on (`n`) and the server it stays linked to (`via`).
use crate::text::{is_gap, units};
use std::borrow::Cow;

/// The longest a hub's address may be, and one of a relay in an app, which has a hub's in it.
pub const ADDRESS_MOST: usize = 200;
const LONGEST: usize = 400;

/// An address taken apart. The host is in lower case, and an IPv6 one in its brackets.
struct Parts<'a> {
    scheme: String,
    has_user: bool,
    host: String,
    port: Option<u16>,
    path: &'a str,
    query: Option<&'a str>,
    has_fragment: bool,
}

impl<'a> Parts<'a> {
    fn of(address: &'a str) -> Option<Self> {
        let (scheme, rest) = address.split_once("://")?;
        let (rest, fragment) = rest.split_once('#').map_or((rest, None), |(rest, fragment)| (rest, Some(fragment)));
        let (rest, query) = rest.split_once('?').map_or((rest, None), |(rest, query)| (rest, Some(query)));
        let (place, path) = rest.split_at(rest.find('/').unwrap_or(rest.len()));
        let (user, place) = place.rsplit_once('@').map_or((None, place), |(user, place)| (Some(user), place));
        let (host, port) = match place.rfind(':').filter(|at| !place[*at..].contains(']')) {
            Some(at) => (&place[..at], &place[at + 1..]),
            None => (place, ""),
        };
        let number = host.strip_prefix('[').and_then(|host| host.strip_suffix(']'));
        let fits = match number {
            Some(number) => number.parse::<std::net::Ipv6Addr>().is_ok(),
            None => !host.is_empty() && host.bytes().all(|c| c.is_ascii_alphanumeric() || b"-._~".contains(&c)),
        };
        if !fits || !path.bytes().all(|c| c.is_ascii_graphic()) {
            return None;
        }
        let port = if port.is_empty() { None } else { Some(port.parse().ok()?).filter(|port| *port != 0) };
        let (scheme, host) = (scheme.to_ascii_lowercase(), host.to_ascii_lowercase());
        Some(Self { scheme, has_user: user.is_some(), host, port, path, query, has_fragment: fragment.is_some() })
    }

    /// The host, and its port where that is not `usual`.
    fn place(&self, usual: u16) -> String {
        self.port.filter(|port| *port != usual).map_or_else(|| self.host.clone(), |port| format!("{}:{port}", self.host))
    }

    /// The last value of `key` in the query.
    fn asked(&self, key: &str) -> Option<String> {
        self.query?.split('&').rev().map(|one| one.split_once('=').unwrap_or((one, ""))).find(|(name, _)| *name == key).and_then(|(_, it)| plain(it))
    }
}

/// A piece of a query without its escapes. None where one is none.
fn plain(text: &str) -> Option<String> {
    let mut out = Vec::with_capacity(text.len());
    let mut from = text.bytes();
    while let Some(c) = from.next() {
        out.push(match c {
            b'%' => crate::files::unhex(std::str::from_utf8(&[from.next()?, from.next()?]).ok()?)?[0],
            b'+' => b' ',
            _ => c,
        });
    }
    String::from_utf8(out).ok()
}

fn escaped(text: &str) -> String {
    let one = |c: u8| if c.is_ascii_alphanumeric() || b"-._~".contains(&c) { (c as char).to_string() } else { format!("%{c:02X}") };
    text.bytes().map(one).collect()
}

fn usual(scheme: &str) -> u16 {
    if scheme == "wss" { 443 } else { 80 }
}

/// A relay in someone's app.
#[derive(Clone, Debug, PartialEq)]
pub struct Hosted {
    pub relay: String,
    pub node: Option<String>,
    pub via: Option<String>,
}

impl Hosted {
    pub fn read(address: &str) -> Option<Self> {
        let address = units::trim(address);
        if address.len() > LONGEST {
            return None;
        }
        let parts = Parts::of(address).filter(|it| it.scheme == "ghost-relay")?;
        if !is_hex(&parts.host, 32) || parts.port.is_some() || parts.has_user || !matches!(parts.path, "" | "/") {
            return None;
        }
        let node = parts.asked("n").map(|node| node.to_ascii_lowercase());
        let via = parts.asked("via").map(|via| canonical(&via).filter(|via| via.ends_with("/hub")));
        if node.as_ref().is_some_and(|node| !is_hex(node, 64)) || via == Some(None) {
            return None;
        }
        Some(Self { relay: parts.host, node, via: via.flatten() })
    }

    /// What a sign-in there is bound to: the device it was reached on, whose key the way there proves, or its own name
    /// where it runs in this app.
    pub fn signed(&self) -> &str {
        self.node.as_deref().unwrap_or(&self.relay)
    }
}

impl std::fmt::Display for Hosted {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "ghost-relay://{}", self.relay)?;
        let node = self.node.iter().map(|node| format!("n={node}"));
        let all: Vec<_> = node.chain(self.via.iter().map(|via| format!("via={}", escaped(via)))).collect();
        if all.is_empty() { Ok(()) } else { write!(f, "?{}", all.join("&")) }
    }
}

pub fn is_hex(text: &str, length: usize) -> bool {
    text.len() == length && text.bytes().all(|c| matches!(c, b'0'..=b'9' | b'a'..=b'f'))
}

/// A hub's address in the one way it is kept, signed and compared. None for what is no hub's address.
pub fn canonical(address: &str) -> Option<String> {
    let it = Parts::of(address).filter(|_| units::length(address) <= ADDRESS_MOST)?;
    let fits = matches!(&*it.scheme, "wss" | "ws") && !it.has_user && it.query.is_none() && !it.has_fragment;
    fits.then(|| format!("{}://{}{}", it.scheme, it.place(usual(&it.scheme)), it.path.trim_end_matches('/')))
}

/// What the person typed, or a link that was shared, as a relay's address; empty for nothing, none for what is no address.
/// A server's stands for its hub, over TLS where nothing else is said.
pub fn tidy(typed: &str) -> Option<String> {
    let mut typed = Cow::Borrowed(units::trim(typed));
    if typed.is_empty() {
        return Some(String::new());
    }
    if typed.contains(is_gap) {
        return None;
    }
    let starts = |typed: &str, with: &str| typed.get(..with.len()).is_some_and(|it| it.eq_ignore_ascii_case(with));
    if starts(&typed, "ghostmsg://") {
        typed = from_link(&typed)?.into();
    }
    if starts(&typed, "ghost-relay://") {
        return Hosted::read(&typed).map(|it| it.to_string());
    }
    if !typed.contains("://") {
        typed = format!("wss://{typed}").into();
    }
    let it = Parts::of(&typed).filter(|it| !it.has_user)?;
    // A port that is the web's own goes without saying; any other is kept as it was typed.
    let (scheme, implied) = match &*it.scheme {
        "wss" => ("wss", None),
        "https" => ("wss", Some(443)),
        "ws" => ("ws", None),
        "http" => ("ws", Some(80)),
        _ => return None,
    };
    let port = it.port.filter(|port| Some(*port) != implied).map(|port| format!(":{port}")).unwrap_or_default();
    let path = it.path.trim_end_matches('/');
    Some(format!("{scheme}://{}{port}{path}{}", it.host, if path.ends_with("/hub") { "" } else { "/hub" }))
}

/// The address in a link its keeper shared (`ghostmsg://relay?a=…`): a relay in an app, or one on the network here.
fn from_link(link: &str) -> Option<String> {
    let address = Parts::of(link).filter(|it| it.host == "relay")?.asked("a")?;
    if let Some(hosted) = Hosted::read(&address) {
        return Some(hosted.to_string());
    }
    canonical(&address).filter(|hub| hub.ends_with("/hub") && is_near(hub))
}

/// Whether a hub is on this device or the network around it, where one goes without TLS.
fn is_near(hub: &str) -> bool {
    let Some(it) = Parts::of(hub).filter(|it| it.scheme == "ws") else { return false };
    if let Ok(it) = it.host.parse::<std::net::Ipv4Addr>() {
        return it.is_private() || it.is_loopback();
    }
    match it.host.trim_matches(['[', ']']).parse::<std::net::Ipv6Addr>() {
        Ok(it) => it.is_loopback() || it.is_unique_local(),
        Err(_) => it.host.strip_suffix(".local").is_some_and(|name| !name.is_empty()),
    }
}

/// What a sign-in at `address` is bound to.
pub fn host_of(address: &str) -> String {
    match Hosted::read(address) {
        Some(hosted) => hosted.signed().into(),
        None => Parts::of(address).map(|it| it.place(usual(&it.scheme))).unwrap_or_default(),
    }
}

/// The host of an address alone; empty where it has none.
pub fn bare_host(address: &str) -> String {
    Parts::of(units::trim(address)).map(|it| it.host).unwrap_or_default()
}

/// The host written after a username's `@` for someone on the relay at `hub`. None where it can't be written so.
pub fn written(hub: &str) -> Option<String> {
    let it = Parts::of(hub).filter(|it| it.scheme == "wss")?;
    let label = |it: &str| (1..=63).contains(&it.len()) && !it.starts_with('-') && !it.ends_with('-') && !it.contains(['_', '~']);
    let fits = !it.host.starts_with('[') && it.host.contains('.') && it.host.split('.').all(label);
    fits.then(|| it.place(443)).filter(|host| host.len() <= 120)
}
