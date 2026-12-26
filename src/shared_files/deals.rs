//! Links to files of a space, which anyone can open in a browser until they run out or are turned off. A link is
//! `https://uplinkmessenger.com/d/#ID.KEY`, with `@HOST` for a relay that is not Uplink's own. A browser sends nothing of
//! what follows the `#`, so the relay can open neither what the link says nor who has looked at it. The files are the
//! space's own sealed bytes: nothing is sealed or sent again.
//!
//! The page that opens a link (website/public/d/deal.js) goes by the same words and fields.
use super::client::{Base, Request};
use super::list::Listed;
use crate::crypto::{seal, unseal};
use crate::json;
use crate::json::{Json, Map};
use crate::relays::choice::is_home;
use crate::spaces::{put, said};
use crate::text::{base64, units};
use crate::time::DAY;

const SITE: &str = "https://uplinkmessenger.com";
/// What a link's description is bound to as it is sealed, and each view of it.
const SAID: &[u8] = b"uplink-share v1";
const SEEN: &[u8] = b"uplink-share view v1";

/// How long a link stays open.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Life {
    Day,
    Week,
    Month,
    Never,
}

impl Life {
    /// When it runs out; 0 for never.
    pub fn end(self, now: i64) -> i64 {
        match self {
            Self::Day => now + DAY,
            Self::Week => now + 7 * DAY,
            Self::Month => now + 30 * DAY,
            Self::Never => 0,
        }
    }
}

/// What a link says to whoever opens it.
#[derive(Clone, Debug, PartialEq)]
pub struct Deal<'a> {
    pub title: &'a str,
    pub from: &'a str,
    pub files: &'a [&'a Listed],
    /// Whether they are asked for their name and email, which is then drawn across every file.
    pub watermark: bool,
    /// Whether they are offered the files themselves.
    pub downloads: bool,
}

impl Deal<'_> {
    fn write(&self) -> Json {
        let file = |it: &&Listed| {
            let it = &it.file;
            json!({"n": &*it.name, "m": &*it.mime, "z": it.size, "b": &*it.id, "k": base64::encode(&it.key), "p": base64::encode(&it.prefix),
                "c": it.chunk, "h": &*it.sha})
        };
        let files: Vec<_> = self.files.iter().map(file).collect();
        json!({"v": 1, "t": self.title, "from": self.from, "wm": self.watermark, "dl": self.downloads, "f": files})
    }

    /// Asks the relay for a link to it, sealed with `key`, which is new for every link. The answer's `id` is the link's. It
    /// goes with the token of the space, which is `room` there.
    pub fn make(&self, room: &str, key: &[u8; 32], end: i64) -> Request {
        let files: Vec<_> = self.files.iter().map(|it| &*it.file.id).collect();
        let sealed = base64::encode(&seal(key, SAID, self.write().to_string().as_bytes()));
        Request::json("POST", "", &json!({"space": room, "blobs": files, "manifest": sealed, "expires": end}))
    }
}

/// This device's links, for [`links`].
pub fn list() -> Request {
    Request { signed: true, ..Request::new("GET", "", super::client::Body::Nothing) }
}

/// Who opened one, for [`views`].
pub fn looks(id: &str) -> Request {
    Request { signed: true, ..Request::new("GET", format!("/{id}/views"), super::client::Body::Nothing) }
}

/// Turns one off or on again, and gives it another end.
pub fn change(id: &str, on: Option<bool>, end: Option<i64>) -> Request {
    let mut said = Map::default();
    put(&mut said, "revoked", on.map(|it| !it));
    put(&mut said, "expires", end);
    Request::json("PATCH", format!("/{id}"), &said.into())
}

pub fn remove(id: &str) -> Request {
    Request::new("DELETE", format!("/{id}"), super::client::Body::Nothing)
}

/// One link, as the relay says it is and as it was sealed.
#[derive(Clone, Debug, PartialEq)]
pub struct Link {
    pub id: String,
    pub key: Vec<u8>,
    pub created: i64,
    pub expires: Option<i64>,
    pub last: Option<i64>,
    pub views: i64,
    pub revoked: bool,
    /// Why it can't be opened now, in the relay's word: `expired` or `revoked`.
    pub gone: Option<String>,
    pub title: String,
    /// Each file's name and size.
    pub files: Vec<(String, i64)>,
    pub watermark: bool,
    pub downloads: bool,
}

/// The links the relay lists, those whose key this device keeps: `keys` is each one's in base64, by its id.
pub fn links(answer: &Json, keys: &Map) -> Vec<Link> {
    let all = answer.get("shares").and_then(Json::list).unwrap_or_default();
    all.iter().filter_map(|it| link(it, keys)).collect()
}

fn link(j: &Json, keys: &Map) -> Option<Link> {
    let id = j.get_text("id")?;
    let key = base64::decode(keys.get(&id)?.str()?)?;
    let sealed = j.get("manifest").and_then(Json::str).and_then(base64::decode);
    let said = sealed.and_then(|it| open(&key, SAID, &it)).unwrap_or(Json::Null);
    let number = |key| j.get(key).and_then(Json::whole);
    let is = |of: &Json, key| of.get(key).and_then(Json::bool) == Some(true);
    let files = said.get("f").and_then(Json::list).unwrap_or_default().iter().filter(|it| it.map().is_some());
    Some(Link {
        created: number("created").unwrap_or_default(),
        expires: number("expires").filter(|it| *it != 0),
        last: number("last"),
        views: number("views").unwrap_or_default(),
        revoked: is(j, "revoked"),
        gone: j.get_text("gone"),
        title: words(&said, "t"),
        files: files.map(|it| (words(it, "n"), it.get("z").and_then(Json::whole).unwrap_or_default())).collect(),
        watermark: is(&said, "wm"),
        downloads: is(&said, "dl"),
        id,
        key,
    })
}

fn open(key: &[u8], bound: &[u8], sealed: &[u8]) -> Option<Json> {
    Json::read(std::str::from_utf8(&unseal(key, bound, sealed)?).ok()?)
}

/// A field as text; empty where there is none.
fn words(j: &Json, key: &str) -> String {
    j.get(key).filter(|it| !it.is_null()).map(said).unwrap_or_default()
}

/// The link to send, for one on the relay that keeps the files at `base`.
pub fn url(id: &str, key: &[u8], base: &Base) -> String {
    let key = base64::for_link(key);
    let host = base.origin.rsplit('/').next().unwrap_or_default();
    let at = if is_home(&base.origin) { String::new() } else { format!("@{host}") };
    format!("{SITE}/d/#{id}.{key}{at}")
}

/// One opening of a link, as the browser that opened it wrote.
#[derive(Clone, Debug, PartialEq)]
pub struct View {
    pub at: i64,
    /// Empty where the link didn't ask.
    pub name: String,
    pub email: String,
    /// Which file; none for the link itself.
    pub file: Option<i64>,
    /// Such as `Safari on iPhone`.
    pub browser: String,
}

/// Who opened a link, newest first. What its key doesn't open is left out.
pub fn views(answer: &Json, key: &[u8]) -> Vec<View> {
    let all = answer.get("views").and_then(Json::list).unwrap_or_default();
    all.iter().rev().filter_map(|it| view(it, key)).collect()
}

fn view(j: &Json, key: &[u8]) -> Option<View> {
    let seen = open(key, SEEN, &base64::decode(j.get("v")?.str()?)?).filter(|it| it.map().is_some())?;
    let shown = |key| units::trim(&words(&seen, key)).to_owned();
    let file = seen.get("f").and_then(Json::whole).filter(|it| *it >= 0);
    Some(View { at: j.get("at")?.whole()?, name: shown("n"), email: shown("e"), file, browser: browser(&words(&seen, "ua")) })
}

/// The long name a browser gives itself, made short.
fn browser(name: &str) -> String {
    let first = |all: &[(&str, &'static str)]| all.iter().find(|(mark, _)| name.contains(mark)).map(|it| it.1);
    let what = first(&[("Edg/", "Edge"), ("Firefox/", "Firefox"), ("Chrome/", "Chrome"), ("Safari/", "Safari")]);
    let on = [
        ("iPhone", "on iPhone"),
        ("iPad", "on iPad"),
        ("Android", "on Android"),
        ("Mac OS X", "on Mac"),
        ("Windows", "on Windows"),
        ("Linux", "on Linux"),
    ];
    [what, first(&on)].into_iter().flatten().collect::<Vec<_>>().join(" ")
}
