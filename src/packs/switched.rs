//! Which plugins are on, the same on every device of an account: a line for each that the person switched, in the blob the
//! account keeps. What the app does by itself is never a line. Of two lines the newer counts.
use super::names::{pack_of, version};
use crate::json;
use crate::json::{Json, Map};
use std::cmp::Ordering;
use std::collections::BTreeMap;

/// A plugin was switched by the person, and at which version where it is a pack of the marketplace.
#[derive(Clone, Debug, PartialEq)]
pub struct Line {
    pub on: bool,
    pub at: i64,
    pub version: Option<String>,
}

impl Line {
    pub fn read(it: &Json) -> Option<Self> {
        let version = it.get("ver").and_then(Json::str).filter(|text| !text.is_empty()).map(Into::into);
        Some(Self { on: it.get("on")?.bool()?, at: it.get("at")?.real()? as i64, version })
    }
    fn json(&self) -> Json {
        let mut it = json!({ "on": self.on, "at": self.at }).into_map();
        if let Some(version) = &self.version {
            it.set("ver", version.clone());
        }
        it.into()
    }
    /// Of two the later, of two at once the one on, then the higher version, so that every device comes to the same.
    pub fn order(&self, other: &Self) -> Ordering {
        fn number(line: &Line) -> (Option<[u32; 3]>, &Option<String>) {
            (line.version.as_deref().and_then(version), &line.version)
        }
        (self.at, self.on).cmp(&(other.at, other.on)).then_with(|| number(self).cmp(&number(other)))
    }
    /// What a device remembers of a line it has followed.
    fn mark(&self) -> String {
        format!("{}{}{}", self.at, if self.on { '+' } else { '-' }, self.version.as_deref().unwrap_or_default())
    }
}

/// Whether a plugin is told of at all. The profiler once was, and is each device's own.
pub fn is_told(id: &str) -> bool {
    matches!(id.len(), 1..=40) && id.bytes().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit()) && id != "performance"
}

type Lines = BTreeMap<String, Line>;

/// The lines of the `plugins` of a blob, or of what a device kept; none of a list this version doesn't know.
fn lines(section: Option<&Json>) -> Lines {
    let list = section.filter(|it| it.get("v").and_then(Json::int) == Some(1)).and_then(|it| it.get("list"));
    let all = list.map(Json::members).unwrap_or_default().iter().filter(|(id, _)| is_told(id));
    all.filter_map(|(id, line)| Some((id.clone(), Line::read(line)?))).collect()
}

/// What a device had chosen by itself: a plugin, whether it is on, and a pack's version.
pub type Chosen = (String, bool, Option<String>);

/// The list as a device has it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Switched {
    lines: Lines,
    /// The mark of the line of each plugin that was followed here, or came from here. One is followed once: a plugin that is
    /// switched back afterwards has a newer line of its own.
    followed: BTreeMap<String, String>,
    /// Whether what this device had chosen before is in it.
    is_begun: bool,
    account: String,
}

impl Switched {
    pub fn read(kept: &str) -> Self {
        let Some(it) = Json::read(kept) else { return Self::default() };
        let followed = it.get("applied").map(Json::members).unwrap_or_default();
        Self {
            lines: lines(Some(&it)),
            followed: followed.iter().filter_map(|(id, mark)| Some((id.clone(), mark.str()?.into()))).collect(),
            is_begun: it.get("seeded") == Some(&Json::Bool(true)),
            account: it.get_str("account").unwrap_or_default().into(),
        }
    }
    pub fn to_keep(&self) -> String {
        let mut it = self.section();
        let followed = self.followed.iter().map(|(id, mark)| (id.clone(), mark.clone().into())).collect();
        it.set("applied", Json::Map(Map(followed)));
        it.set("seeded", self.is_begun);
        it.set("account", self.account.clone());
        Json::Map(it).to_string()
    }
    fn section(&self) -> Map {
        let list = self.lines.iter().map(|(id, line)| (id.clone(), line.json())).collect();
        json!({ "v": 1, "list": Json::Map(Map(list)) }).into_map()
    }

    pub fn line(&self, id: &str) -> Option<&Line> {
        self.lines.get(id)
    }
    /// When the person last switched a plugin on, by this list or the account's `blob` as it was just read; 0 where the last
    /// they said is off, or nothing.
    pub fn on_since(&self, id: &str, blob: Option<&Map>) -> i64 {
        let there = lines(blob.and_then(|blob| blob.get("plugins"))).remove(id);
        let line = self.lines.get(id).into_iter().chain(&there).max_by(|a, b| a.order(b));
        line.filter(|line| line.on).map_or(0, |line| line.at.max(1))
    }

    fn put(&mut self, id: &str, line: Line) {
        self.followed.insert(id.into(), line.mark());
        self.lines.insert(id.into(), line);
    }

    /// The person switched a plugin here. False where that is nothing to tell the others.
    pub fn switch(&mut self, id: &str, on: bool, version: Option<&str>, now: i64) -> bool {
        if !is_told(id) {
            return false;
        }
        let had = self.lines.get(id);
        // Later than the line it takes the place of, whatever the clock says.
        let at = had.map_or(now, |had| now.max(had.at.saturating_add(1)));
        let version = version.map(Into::into).or_else(|| had.filter(|_| !on)?.version.clone());
        self.put(id, Line { on, at, version });
        true
    }

    /// The person has the list kept again after it wasn't. What was switched meanwhile is told now.
    pub fn go_on(&mut self, chosen: &[Chosen], now: i64) {
        for (id, on, version) in chosen {
            let Some(had) = self.lines.get(id).filter(|had| had.on != *on && self.followed.get(id) == Some(&had.mark())) else { continue };
            let line = Line { on: *on, at: now.max(had.at.saturating_add(1)), version: version.clone().or_else(|| had.version.clone()) };
            self.put(id, line);
        }
        self.is_begun = false;
    }

    /// Before the account's list is read. One that was kept for another account is that one's. What a device had chosen before
    /// its first time counts as from before any switch, on after off, so that no device's defaults take another's plugins.
    pub fn begin(&mut self, account: &str, chosen: &[Chosen]) {
        if self.account != account {
            if !self.account.is_empty() {
                *self = Self::default();
            }
            self.account = account.into();
        }
        if !self.is_begun {
            for (id, on, version) in chosen {
                if is_told(id) && !self.lines.contains_key(id) {
                    self.put(id, Line { on: *on, at: 1 + i64::from(*on), version: version.clone() });
                }
            }
            self.is_begun = true;
        }
    }

    /// Takes in the account's `blob`; false for one of a later version, which is neither read nor written.
    pub fn join(&mut self, blob: Option<&Map>) -> bool {
        if blob.is_some_and(|blob| blob.get("v").and_then(Json::int) != Some(1)) {
            return false;
        }
        for (id, line) in lines(blob.and_then(|blob| blob.get("plugins"))) {
            if self.lines.get(&id).is_none_or(|had| line.order(had).is_gt()) {
                self.lines.insert(id, line);
            }
        }
        true
    }

    /// The blob with this list in it and all else as it was; none where the list there says the same.
    pub fn to_write(&self, blob: Option<&Map>) -> Option<Map> {
        if lines(blob.and_then(|blob| blob.get("plugins"))) == self.lines {
            return None;
        }
        let mut next = blob.cloned().unwrap_or_default();
        for (name, first) in [("v", Json::Int(1)), ("entries", Map::default().into())] {
            if next.get(name).is_none_or(Json::is_null) {
                next.set(name, first);
            }
        }
        next.set("plugins", self.section());
        Some(next)
    }

    /// The lines that are not yet followed here.
    pub fn waiting(&self) -> Vec<(String, Line)> {
        let new = self.lines.iter().filter(|(id, line)| self.followed.get(*id) != Some(&line.mark()));
        new.map(|(id, line)| (id.clone(), line.clone())).collect()
    }
    pub fn follow(&mut self, id: &str, line: &Line) {
        self.followed.insert(id.into(), line.mark());
    }
}

/// What a line comes to on a device.
#[derive(Clone, Debug, PartialEq)]
pub enum Step {
    /// It is so already, or not for this device.
    Nothing,
    /// It isn't here yet: asked again later.
    Wait,
    Turn(bool),
    /// The pack of that id is added from the marketplace, at the line's version or a higher one.
    Add(String),
}

/// What to do for a line. `here`: whether the plugin is on, and whether it is a network that is signed in to; none where it
/// isn't here. Nobody is ever signed out by what they did on another device.
pub fn step(id: &str, line: &Line, here: Option<(bool, bool)>) -> Step {
    match (line.on, here) {
        (true, None) => pack_of(id).map_or(Step::Wait, |pack| Step::Add(pack.into())),
        (true, Some((false, _))) => Step::Turn(true),
        (false, Some((true, false))) => Step::Turn(false),
        _ => Step::Nothing,
    }
}

/// How many seconds to wait before lines that couldn't be followed are tried again, the `tries`th time; up to half a minute
/// more is to be added by chance.
pub fn wait(tries: u32) -> i64 {
    60 << tries.min(4)
}
