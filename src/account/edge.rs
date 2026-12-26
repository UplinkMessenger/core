//! What is taken back from the copy a satellite has of the things kept for an account, where the relay's own is the word on
//! everything else: only what the person chose and when, never a sign-in.
use super::kept::{Not, Thing, opened, read_first};
use crate::json;
use crate::json::{Json, Map};

/// What to ask the relay for the copy.
pub fn ask(thing: Thing, rid: i64) -> Json {
    json!({"dir": "edge-read", "index": thing.index(), "rid": rid})
}

/// The copy, opened with the `key` of the thing, and which it is; none where there is none.
pub fn copy(answer: &Json, thing: Thing, key: &[u8]) -> Result<Option<(String, Map)>, Not> {
    let text = |name| answer.get(name).and_then(Json::str);
    let Some(rev) = text("rev") else { return Err(Not::Unreadable) };
    if rev == "0" && answer.get("blob").is_none_or(Json::is_null) {
        return Ok(None);
    }
    let mut it = read_first(text("blob").and_then(|blob| opened(key, blob)))?;
    if thing == Thing::Blob {
        it.0.retain(|(name, _)| matches!(name.as_str(), "v" | "plugins" | "profile"));
    }
    let epoch = text("epoch").ok_or(Not::Unreadable)?;
    Ok(Some((format!("{epoch}:{rev}"), it)))
}

/// The blob as it was just read, or none, with what the copy has newer of the profile and, where `plugins` are asked for, of
/// which are on. None where it has nothing newer. `changed` says when the person last changed a part of the profile.
pub fn recovered(home: Option<&Map>, edge: &Map, plugins: bool, changed: impl Fn(&str) -> i64) -> Result<Option<Map>, Not> {
    if home.is_some_and(|home| home.get("v").and_then(Json::int) != Some(1)) {
        return Err(Not::Newer);
    }
    // The blob has the sign-ins in it, or says that there are none.
    let mut next = Map(vec![("v".into(), Json::Int(1)), ("entries".into(), Map::default().into())]);
    home.into_iter().flat_map(|home| &home.0).for_each(|(name, one)| next.set(name, one.clone()));
    let mut any = false;
    if let Some(list) = edge.get("plugins").filter(|list| plugins && !list.is_null())
        && let Some(joined) = join(home.and_then(|home| home.get("plugins")), list)?
    {
        next.set("plugins", joined);
        any = true;
    }
    let mut profile = home.and_then(|home| home.get("profile")).and_then(Json::map).cloned().unwrap_or_default();
    for part in ["words", "callsign"] {
        let Some(there) = edge.get("profile").and_then(|profile| profile.get(part)).filter(|there| part != "callsign" || is_callsign(there)) else {
            continue;
        };
        let at = |it: Option<&Json>| it?.get("t")?.int();
        if at(Some(there)).is_some_and(|there| there > at(profile.get(part)).unwrap_or(0) && there > changed(part)) {
            profile.set(part, there.clone());
            next.set("profile", profile.clone());
            any = true;
        }
    }
    Ok(any.then_some(next))
}

/// A callsign's key: the one everybody starts with, or another by its number.
fn is_callsign(it: &Json) -> bool {
    let number = |key: &str| key.strip_prefix("orbit-").is_some_and(|n| matches!(n.len(), 1..=10) && n.bytes().all(|c| c.is_ascii_digit()));
    it.get("key").and_then(Json::str).is_some_and(|key| key.is_empty() || number(key))
}

/// The list of plugins with the lines of `edge` that are newer; none where none is.
fn join(home: Option<&Json>, edge: &Json) -> Result<Option<Json>, Not> {
    let first = |list: &Json| list.get("v").and_then(Json::int) == Some(1);
    if home.is_some_and(|home| !home.is_null() && !first(home)) {
        return Err(Not::Newer);
    }
    let mut section = home.and_then(Json::map).cloned().unwrap_or_default();
    let mut list = section.get("list").and_then(Json::map).cloned().unwrap_or_default();
    let mut any = false;
    for (id, there) in edge.get("list").filter(|_| first(edge)).and_then(Json::map).into_iter().flat_map(|list| &list.0) {
        // The profiler was once a plugin that was told of, and is each device's own.
        let is_id = matches!(id.len(), 1..=40) && id.bytes().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit()) && id != "performance";
        let Some(line) = Line::read(there).filter(|_| is_id) else { continue };
        if list.get(id).and_then(Line::read).is_none_or(|had| line > had) {
            list.set(id, there.clone());
            any = true;
        }
    }
    section.set("v", Json::Int(1));
    section.set("list", list);
    Ok(any.then(|| section.into()))
}

/// A plugin was switched, and at which version. Of two the later is kept, of two at once the one on, then the higher
/// version.
#[derive(PartialEq, PartialOrd)]
struct Line {
    at: i64,
    on: bool,
    version: Option<Vec<u32>>,
}

impl Line {
    fn read(it: &Json) -> Option<Self> {
        let version = it.get("ver").and_then(Json::str).and_then(|text| text.split('.').map(|part| part.parse().ok()).collect());
        Some(Self { on: it.get("on")?.bool()?, at: it.get("at")?.real()? as i64, version })
    }
}
