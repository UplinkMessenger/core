//! The packs on a device: those that were reviewed, each looked at again as the app starts, and those that somebody is
//! making ([`super::drafts`]). Their files are the app's to read and write, under the names said here.
//!
//! What a turn changes is in [`Installed::to_do`], in the order it is to be done.
use super::drafts::{Draft, Source};
use super::format::{Asked, Does, MOST, Pack, read};
use super::names::{is_id, listed, version};
use super::reach::{are_all_in, lines};
use super::review::{Approval, Retirement, Revocation, Trusted, is_teams};
use crate::crypto::sha256;
use crate::files::{hex, is_hex};
use crate::json;
use crate::json::{Json, Map};
use std::collections::{HashSet, VecDeque};

/// How many packs run at once, and how many phrases they may look for in all.
const PACKS: usize = 16;
const PHRASES: usize = 1600;
/// The most that is taken of a list of revocations and of retirements.
pub(super) const REVOCATIONS: usize = 25_000;
pub(super) const RETIREMENTS: usize = 100;
/// How many signatures that didn't hold are remembered.
const FAILED: usize = 20_000;

pub const PACKAGE: &str = "package.ghostplugin";
const REVOKED: &str = "revoked.json";
const UNVERIFIED: &str = "unverified.json";

/// Something for the app to do.
#[derive(Clone, Debug, PartialEq)]
pub enum Do {
    /// Writes a file in the folder of plugins, whole or not at all.
    Write(String, Vec<u8>),
    /// Deletes a folder there.
    Delete(String),
    /// Keeps a choice under that name.
    Keep(String, String),
    /// Empties every choice whose name begins so; only those that say on, where the second is so.
    Clear(String, bool),
    /// Switches a pack on or off, by the id it is listed under.
    Switch(String, bool),
    /// Tells the person: a pack was `withdrawn`, `paused`, or `loaded` by a program.
    Tell(&'static str, String),
    /// Has every conversation sorted again.
    Sort,
}

/// What the app has of packs where it runs.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Here {
    pub app: String,
    pub on_phone: bool,
    /// Whether packs of the marketplace may be here, and ones somebody is making.
    pub has_store: bool,
    pub has_drafts: bool,
    /// Whether it can sign in to a service that makes pictures.
    pub has_services: bool,
}

/// A reviewed pack, running or not.
#[derive(Clone, Debug, PartialEq)]
pub struct One {
    pub id: String,
    pub version: String,
    /// Empty where the file could not be read.
    pub sha256: String,
    pub since: i64,
    pub approval: Option<Approval>,
    /// None where it can't be read as one here.
    pub pack: Option<Pack>,
    /// What was kept of it as it came: its name and whose it is, for when it can't be read any more.
    pub listing: Map,
    pub developer: Option<String>,
    pub is_running: bool,
    pub is_paused: bool,
    /// Why it doesn't run.
    pub problem: Option<&'static str>,
    /// Settings recoverable from old files when the selected copy cannot be read.
    switches: Option<Vec<String>>,
}

/// One version of a reviewed pack, as its folder has it.
#[derive(Clone, Debug, Default)]
pub struct Copy {
    pub id: String,
    pub version: String,
    pub package: Option<Vec<u8>>,
    pub approval: Option<Json>,
    pub listing: Option<Json>,
    /// When the folder was last changed.
    pub changed: i64,
}

/// What was kept, for the packs to begin with.
#[derive(Clone, Debug, Default)]
pub struct Kept {
    pub revoked: Option<Json>,
    pub unverified: Option<Json>,
    /// The choices of these names.
    pub floor: Option<Json>,
    pub paused: Option<Json>,
    pub copies: Vec<Copy>,
    pub drafts: Vec<Source>,
    pub is_developer: bool,
}

impl Kept {
    /// Whether anything in it is a wallet's word: the team is to be known before the packs begin.
    pub fn needs_team(&self) -> bool {
        let revoked = self.revoked.as_ref().and_then(|it| it.get("revoked")?.list()).unwrap_or_default();
        !self.copies.is_empty() && (revoked.iter().any(is_teams) || self.copies.iter().filter_map(|copy| copy.approval.as_ref()).any(is_teams))
    }
}

/// A pack that is asked for.
#[derive(Clone, Debug, Default)]
pub struct Wanted {
    pub package: Vec<u8>,
    pub approval: Json,
    /// When the marketplace listed it.
    pub listed_at: Option<i64>,
    pub is_on: bool,
    /// The hash of the copy whose lines the person agreed to on this device.
    pub agreed: Option<String>,
    /// The hash of the copy that was shown to be replaced by it, with nothing kept of that.
    pub replaces: Option<String>,
}

/// One that may be installed: what is to be written first, and what is to be deleted if that fails.
#[derive(Clone, Debug)]
pub struct Ready {
    pub files: Vec<(String, Vec<u8>)>,
    pub undo: Option<String>,
    wanted: Wanted,
    pack: Pack,
    approval: Approval,
    listing: Map,
    since: i64,
}

#[derive(Default)]
pub struct Installed {
    pub here: Here,
    pub trusted: Trusted,
    pub store: Vec<One>,
    pub drafts: Vec<Draft>,
    pub is_developer: bool,
    pub to_do: Vec<Do>,
    pub(super) revocations: Vec<Revocation>,
    pub(super) signatures: u32,
    revoked: HashSet<(String, String)>,
    retirements: Vec<Retirement>,
    /// Marks of what a review key was said to have signed, and had not: it is not checked twice.
    failed: HashSet<String>,
    /// The same, oldest first.
    failed_since: VecDeque<String>,
    /// Exact wallet withdrawals the team confirmed on this device. The signature is checked again on opening.
    wallet_withdrawals: Vec<String>,
    /// The highest version of each pack that was ever here, and the hash of that copy.
    pub(super) floor: Map,
    /// The hash of the copy of each pack that was paused, so that another version starts afresh.
    pub(super) paused: Map,
}

pub fn hash(bytes: &[u8]) -> String {
    hex(&sha256(bytes))
}
fn folder(id: &str) -> String {
    format!("store/{id}")
}
/// The name a pack's own choice is kept under.
fn choice(id: &str, setting: &str) -> String {
    format!("plugin_{}_{setting}", listed(id))
}

/// The phrases that count towards how many there may be.
fn phrases(pack: &Pack) -> usize {
    let tags = pack.rules().into_iter().flat_map(|rules| &rules.tags);
    tags.map(|rule| rule.any.as_ref().map_or(0, Vec::len) + rule.all.len() + rule.none.len()).sum()
}

/// What each switch of a pack does once it is on, as texts come.
fn jobs(pack: &Pack) -> Vec<(&str, Vec<(&str, bool)>)> {
    let mut all: Vec<(&str, Vec<_>)> = Vec::new();
    for one in pack.rules().into_iter().flat_map(|rules| &rules.incoming) {
        let does = [(one.marks_read, true), (one.mutes, false)].into_iter().filter(|(is_so, _)| *is_so);
        let does = does.map(|(_, reads)| (one.section.as_str(), reads));
        match all.iter_mut().find(|(setting, _)| *setting == one.setting) {
            Some((_, jobs)) => jobs.extend(does),
            None => all.push((&one.setting, does.collect())),
        }
    }
    all
}

fn incoming(pack: &Pack) -> Vec<String> {
    jobs(pack).into_iter().map(|(setting, _)| setting.into()).collect()
}

/// The switches that what a pack does as texts come waits for, however the copy can be read: one that a later app's rules
/// refuse still says them. None for a file that says nothing.
pub(super) fn switches(package: &[u8]) -> Option<Vec<String>> {
    if let Some(pack) = read(package, Asked::default()).pack {
        return Some(incoming(&pack));
    }
    let json = plain(package)?;
    let rules = json.get("rules");
    let rules = if json.get_str("format") == Some(super::parts::FORMAT) { rules.and_then(|it| it.get("messages")) } else { rules };
    let incoming = rules.and_then(|rules| rules.get("incoming")?.list()).unwrap_or_default();
    Some(incoming.iter().filter_map(|one| one.get_text("setting")).collect())
}
/// A package that is no pack, as what it is all the same.
pub(super) fn plain(package: &[u8]) -> Option<Json> {
    super::format::json(package).ok().filter(|json| json.map().is_some())
}

/// Checks made on disk before asking who may review. A pack with the wrong
/// digest must not be displayed. Other failures can still show its details.
pub(super) fn check_copy(package: &[u8], expected: &str, consent: Option<&str>, app: &str) -> (String, Option<Pack>, Option<&'static str>) {
    let hash = hash(package);
    if package.len() > MOST {
        return (hash, None, Some("invalid"));
    }
    if hash != expected {
        return (hash, None, Some("bad_approval"));
    }
    let checked = read(package, Asked { app, to_send: false });
    let is_newer = !checked.issues.is_empty() && checked.issues.iter().all(|issue| issue.code == "needs_newer_app");
    let canonical = checked.canonical.as_ref().is_some_and(|(bytes, _)| bytes == package);
    let problem = match &checked.pack {
        None => Some(if is_newer { "needs_newer_app" } else { "invalid" }),
        Some(pack) if matches!(pack.does, Does::Effects(_)) && consent != Some(&hash) => Some("invalid"),
        Some(pack) if pack.icon.is_none() || !canonical => Some("invalid"),
        Some(_) => None,
    };
    (hash, checked.pack, problem)
}

impl Installed {
    /// Begins with what was kept.
    pub fn open(here: Here, trusted: Trusted, kept: Kept) -> Self {
        let object = |it: Option<Json>| it.map(Json::into_map).unwrap_or_default();
        let marks = kept.unverified.as_ref().and_then(|it| it.get("marks")?.list()).unwrap_or_default();
        // The release kept a linked set. Seeing a mark again did not move its expiry.
        let mut failed = HashSet::new();
        let mut failed_since = VecDeque::new();
        for mark in marks.iter().filter_map(Json::str) {
            if is_hex(mark, 64) && failed.insert(mark.to_owned()) {
                failed_since.push_back(mark.to_owned());
            }
        }
        let (floor, paused, is_developer) = (object(kept.floor), object(kept.paused), kept.is_developer);
        let mut all = Self { here, trusted, failed, failed_since, floor, paused, is_developer, ..Self::default() };
        let saved = kept.unverified.as_ref().and_then(|it| it.get("withdrawals")?.list()).unwrap_or_default();
        let withdrawals = saved.iter().take(REVOCATIONS).filter_map(Json::str).filter(|mark| is_hex(mark, 64)).collect();
        all.check(kept.revoked.as_ref().unwrap_or(&Json::Null), &withdrawals);
        if all.here.has_store {
            all.open_store(kept.copies);
        }
        if all.here.has_drafts {
            all.open_drafts(kept.drafts);
        }
        all.index();
        all
    }

    fn open_store(&mut self, copies: Vec<Copy>) {
        let mut found: Vec<One> = Vec::new();
        for copy in copies.iter().filter(|copy| is_id(&copy.id) && !super::names::is_apps_id(&copy.id) && version(&copy.version).is_some()) {
            let one = self.look(copy);
            let Some(had) = found.iter_mut().find(|had| had.id == one.id) else {
                found.push(one);
                continue;
            };
            // The highest version that may run, or else the highest.
            let is_better = (one.problem.is_none(), version(&one.version)) > (had.problem.is_none(), version(&had.version));
            let switches = match (had.switches.take(), one.switches.clone()) {
                (Some(mut had), more) => {
                    had.extend(more.into_iter().flatten());
                    Some(had)
                }
                (None, more) => more,
            };
            if is_better {
                *had = one;
            }
            had.switches = switches;
        }
        found.sort_by_key(|one| one.since);
        for mut one in found {
            if let Some(pack) = one.pack.as_ref().filter(|_| one.problem.is_none()) {
                one.is_running = self.room(pack, "").is_ok();
                one.problem = (!one.is_running).then_some("too_many_packs");
            }
            self.store.push(one);
        }
    }

    /// A copy as it stands: every check that it went through when it was installed, again.
    fn look(&self, copy: &Copy) -> One {
        let listing = copy.listing.clone().map(Json::into_map).unwrap_or_default();
        let approval = copy.approval.as_ref().and_then(Approval::read);
        let mut one = One {
            id: copy.id.clone(),
            version: copy.version.clone(),
            sha256: String::new(),
            since: listing.get("installedAt").and_then(Json::int).unwrap_or(copy.changed),
            // One that can't be read as a pack here still says whose it is.
            developer: listing.get("developer").and_then(Json::text).map(Into::into).or_else(|| plain(copy.package.as_ref()?)?.get_text("developer")),
            listing,
            approval,
            pack: None,
            is_running: false,
            is_paused: false,
            problem: Some("io"),
            switches: copy.package.as_deref().and_then(switches),
        };
        let (Some(package), Some(approval)) = (&copy.package, &one.approval) else { return one };
        let consent = one.listing.get("effectConsent").and_then(Json::str);
        let (hash, pack, problem) = check_copy(package, &approval.sha256, consent, &self.here.app);
        one.problem = match &pack {
            _ if self.is_revoked(&copy.id, &hash) => Some("revoked"),
            _ if problem.is_some() => problem,
            None => Some("invalid"),
            Some(pack) if (&pack.id, &pack.version) != (&copy.id, &copy.version) => Some("bad_approval"),
            Some(_) if !approval.is_for(&copy.id, &copy.version, &hash) || !approval.is_signed() => Some("bad_approval"),
            Some(_) => (!approval.is_by(&self.trusted)).then_some("untrusted_key"),
        };
        one.pack = pack;
        one.developer = super::device::plugin_developer(one.pack.as_ref().and_then(|pack| pack.developer.clone()), one.developer, None);
        one.is_paused = self.is_paused(&copy.id, &hash);
        one.sha256 = hash;
        one
    }

    pub fn is_revoked(&self, id: &str, sha256: &str) -> bool {
        self.revoked.contains(&(id.into(), sha256.into()))
    }
    /// Why a copy may not be used, in the reviewer's words.
    pub fn revocation(&self, id: &str, sha256: &str) -> Option<&Revocation> {
        self.revocations.iter().find(|one| (&*one.plugin, &*one.sha256) == (id, sha256))
    }
    pub fn stored(&self, id: &str) -> Option<&One> {
        self.store.iter().find(|one| one.id == id)
    }

    /// Whether one more pack may run beside those that do, not counting the one it takes the place of.
    pub(super) fn room(&self, pack: &Pack, besides: &str) -> Result<(), &'static str> {
        let store = self.store.iter().filter(|one| one.is_running && one.id != besides).filter_map(|one| one.pack.as_ref());
        let drafts = self.drafts.iter().filter(|one| one.is_running && one.id != besides).filter_map(|one| Some(&one.runs.as_ref()?.0));
        let running: Vec<_> = store.chain(drafts).map(phrases).collect();
        if running.len() >= PACKS {
            return Err("too_many_packs");
        }
        (running.iter().sum::<usize>() + phrases(pack) <= PHRASES).then_some(()).ok_or("too_many_phrases")
    }

    /// Whether a pack may be installed: the first reason why not, in the order the person is told them.
    pub fn check_wanted(&self, wanted: Wanted, now: i64) -> Result<Ready, &'static str> {
        let package = &wanted.package;
        let Some(approval) = Approval::read(&wanted.approval) else { return Err("bad_approval") };
        if !self.here.has_store {
            return Err("not_here");
        }
        if package.len() > MOST {
            return Err("too_large");
        }
        let hash = hash(package);
        if hash != approval.sha256 {
            return Err("sha_mismatch");
        }
        if self.is_revoked(&approval.plugin, &hash) {
            return Err("revoked");
        }
        let checked = read(package, Asked { app: &self.here.app, to_send: false });
        let Some(pack) = checked.pack else {
            let is_newer = checked.issues.iter().all(|issue| issue.code == "needs_newer_app");
            return Err(if is_newer { "needs_newer_app" } else { "invalid" });
        };
        if matches!(pack.does, Does::Pictures(_)) && !self.here.has_services {
            return Err("unsupported");
        }
        if pack.icon.is_none() {
            return Err("invalid");
        }
        if checked.canonical.is_none_or(|(bytes, _)| bytes != *package) {
            return Err("not_canonical");
        }
        if !approval.is_for(&pack.id, &pack.version, &hash) || !approval.is_signed() {
            return Err("bad_approval");
        }
        if !approval.is_by(&self.trusted) {
            return Err("untrusted_key");
        }
        if self.drafts.iter().any(|draft| draft.id == pack.id) {
            return Err("id_installed");
        }
        if let Some((floor, copy)) = self.floor_of(&pack.id) {
            let own = version(&pack.version);
            if own < Some(floor) || own == Some(floor) && copy != hash {
                return Err("not_newer");
            }
        }
        let had = self.stored(&pack.id);
        let has_agreed = wanted.agreed.as_ref() == Some(&hash);
        if let Some(shown) = &wanted.replaces {
            if !wanted.is_on || !has_agreed || had.is_none_or(|had| had.sha256 != *shown) {
                return Err("changed");
            }
        } else if had.is_some_and(|had| had.developer.is_none() || had.developer != pack.developer) {
            // An update is from whoever made the copy that is here. Where that can't be told, it is taken for another's.
            return Err("developer_changed");
        }
        let before = had.and_then(|had| had.pack.as_ref());
        let is_agreed = match (&pack.does, before) {
            _ if has_agreed => true,
            (Does::Effects(effects), before) => {
                let before = before.and_then(|before| if let Does::Effects(effects) = &before.does { Some(effects) } else { None });
                effects.is_within(before)
            }
            _ if !pack.asks_for_all() => true,
            (_, Some(before)) if before.asks_for_all() => are_all_in(&self.lines(&pack), &self.lines(before)),
            _ => false,
        };
        if !is_agreed {
            return Err("needs_consent");
        }
        self.room(&pack, &pack.id)?;
        let since = had.filter(|_| wanted.replaces.is_none()).map_or(now, |had| had.since);
        let mut listing =
            json!({ "v": 1, "installedAt": since, "listedAt": wanted.listed_at, "name": pack.name.clone(), "tagline": pack.tagline.clone(),
            "hue": pack.hue.clone(), "symbol": pack.symbol.clone(), "developer": pack.developer.clone() })
            .into_map();
        if matches!(pack.does, Does::Effects(_)) {
            listing.set("effectConsent", hash);
        }
        let folder = format!("{}/{}", folder(&pack.id), pack.version);
        let file = |name: &str, it: Json| (format!("{folder}/{name}"), it.sorted().to_string().into_bytes());
        let files = vec![
            (format!("{folder}/{PACKAGE}"), package.clone()),
            file("approval.json", approval.json()),
            file("listing.json", Json::Map(listing.clone())),
        ];
        let undo = had.is_none_or(|had| had.version != pack.version).then_some(folder);
        Ok(Ready { files, undo, wanted, pack, approval, listing, since })
    }

    /// The pack runs from now on. Its files are written; where something changed since they were asked for, it is said
    /// again why not.
    pub fn install(&mut self, ready: Ready) -> Result<(), &'static str> {
        // Recheck the current registry, retaining the installation time already
        // written to listing.json before the platform acknowledged the files.
        let Ready { wanted, pack, approval, listing, since, .. } = self.check_wanted(ready.wanted, ready.since)?;
        let (id, sha256) = (pack.id.clone(), hash(&wanted.package));
        let is_fresh = wanted.replaces.is_some();
        let had = self.store.iter().position(|one| one.id == id);
        let before = had.map(|at| &self.store[at]);
        if is_fresh {
            self.to_do.push(Do::Keep(format!("plugin_{}", listed(&id)), String::new()));
            self.to_do.push(Do::Clear(choice(&id, ""), false));
        }
        if let Some(before) = before.filter(|before| before.version != pack.version) {
            self.to_do.push(Do::Delete(format!("{}/{}", folder(&id), before.version)));
        }
        let before = before.and_then(|before| before.pack.clone()).filter(|_| !is_fresh);
        self.switch_new_jobs_off(&pack, before.as_ref());
        if wanted.is_on {
            self.to_do.push(Do::Switch(listed(&id), true));
        }
        if self.floor_of(&id).is_none_or(|(floor, _)| version(&pack.version) > Some(floor)) {
            self.floor.set(&id, json!({ "version": pack.version.clone(), "sha256": sha256.clone() }));
            self.to_do.push(Do::Keep("plugins_floor".into(), Json::Map(self.floor.clone()).to_string()));
        }
        let is_paused = self.keep_pause(&id, &sha256);
        let one = One {
            version: pack.version.clone(),
            developer: pack.developer.clone(),
            switches: Some(incoming(&pack)),
            approval: Some(approval),
            pack: Some(pack),
            is_running: true,
            problem: None,
            id,
            sha256,
            since,
            listing,
            is_paused,
        };
        // One that is updated keeps its place, which is the order in which packs are asked.
        match had {
            Some(at) => self.store[at] = one,
            None => self.store.push(one),
        }
        self.index();
        Ok(())
    }

    /// Takes a pack away. Its own choices are kept but for its switches, unless they are to be forgotten.
    pub fn remove(&mut self, id: &str, forget: bool) -> bool {
        let Some(at) = self.store.iter().position(|one| one.id == id) else { return false };
        let one = self.store.remove(at);
        // A leftover version can name different jobs. Only use its switches
        // as a fallback when the selected package could not be read.
        let switches = one.pack.as_ref().map(incoming).or(one.switches);
        self.forget(id, switches, forget);
        self.to_do.push(Do::Delete(folder(id)));
        self.pause(id, None);
        self.index();
        true
    }

    /// Empties a pack's switch, and those that what it does as texts come waited for: added again, it starts with them off.
    /// Where nobody can say which those are, every one that is on.
    pub(super) fn forget(&mut self, id: &str, switches: Option<Vec<String>>, everything: bool) {
        self.to_do.push(Do::Keep(format!("plugin_{}", listed(id)), String::new()));
        match switches {
            None => self.to_do.push(Do::Clear(choice(id, ""), true)),
            Some(all) => {
                let mut seen = HashSet::new();
                for setting in &all {
                    if seen.insert(setting) {
                        self.to_do.push(Do::Keep(choice(id, setting), String::new()));
                    }
                }
            }
        }
        if everything {
            self.to_do.push(Do::Clear(choice(id, ""), false));
        }
    }

    /// A switch is on only for what it was switched on for: one that does more in this copy than in the one before is off.
    pub(super) fn switch_new_jobs_off(&mut self, pack: &Pack, before: Option<&Pack>) {
        let had = before.map(jobs).unwrap_or_default();
        for (setting, jobs) in jobs(pack) {
            let was = had.iter().find(|(own, _)| *own == setting).map_or(&[][..], |(_, jobs)| jobs);
            if !jobs.iter().all(|job| was.contains(job)) {
                self.to_do.push(Do::Keep(choice(&pack.id, setting), String::new()));
            }
        }
    }

    pub(super) fn lines(&self, pack: &Pack) -> Vec<String> {
        lines(pack, self.here.on_phone)
    }

    fn floor_of(&self, id: &str) -> Option<([u32; 3], &str)> {
        let floor = self.floor.get(id)?;
        Some((version(floor.get_str("version")?)?, floor.get_str("sha256")?))
    }

    pub(super) fn is_paused(&self, id: &str, sha256: &str) -> bool {
        self.paused.get(&listed(id)).and_then(Json::str) == Some(sha256)
    }
    /// Whether this copy was paused. A pause of another is forgotten.
    pub(super) fn keep_pause(&mut self, id: &str, sha256: &str) -> bool {
        let is_paused = self.is_paused(id, sha256);
        if !is_paused {
            self.pause(id, None);
        }
        is_paused
    }
    pub(super) fn pause(&mut self, id: &str, sha256: Option<String>) {
        match sha256 {
            Some(sha256) => self.paused.set(&listed(id), sha256),
            None if self.paused.remove(&listed(id)).is_none() => return,
            None => {}
        }
        self.to_do.push(Do::Keep("plugins_paused".into(), Json::Map(self.paused.clone()).to_string()));
    }

    /// A pack slowed the app down again and again: it gives nothing until the person lets it.
    pub fn slowed(&mut self, id: &str) {
        let sha256 = if let Some(one) = self.store.iter_mut().find(|one| one.id == id && one.is_running) {
            one.is_paused = true;
            self.to_do.push(Do::Tell("paused", id.into()));
            one.sha256.clone()
        } else if let Some(draft) = self.drafts.iter_mut().find(|draft| draft.id == id && draft.is_running) {
            draft.is_paused = true;
            draft.runs.as_ref().map(|(_, sha256)| sha256.clone()).unwrap_or_default()
        } else {
            return;
        };
        self.pause(id, Some(sha256));
        self.to_do.push(Do::Sort);
    }
    /// The person lets it run again.
    pub fn go_on(&mut self, id: &str) {
        self.store.iter_mut().filter(|one| one.id == id).for_each(|one| one.is_paused = false);
        self.drafts.iter_mut().filter(|one| one.id == id).for_each(|one| one.is_paused = false);
        self.pause(id, None);
        self.to_do.push(Do::Sort);
    }

    /// The small lists that others look packs up in.
    pub(super) fn index(&mut self) {
        let running = self.store.iter().filter(|one| one.is_running).map(|one| (one.id.clone(), one.version.clone().into()));
        let running = Json::Map(Map(running.collect())).to_string();
        let drafts = Json::from(self.drafts.iter().map(|one| one.id.clone()).collect::<Vec<_>>()).to_string();
        self.to_do.push(Do::Keep("plugins_store".into(), running));
        self.to_do.push(Do::Keep("plugins_dev".into(), drafts));
    }

    /// Takes the marketplace's list of what was withdrawn. The packs that go are told, and their files stay, so that their
    /// page can say what happened.
    pub fn withdraw(&mut self, list: &Json, now: i64) {
        self.check(list, &HashSet::new());
        let revocations = self.revocations.iter().map(Revocation::json).collect::<Vec<_>>();
        let retirements = self.retirements.iter().map(Retirement::json).collect::<Vec<_>>();
        let kept = json!({ "v": 1, "at": now, "revoked": revocations, "retired": retirements });
        self.to_do.push(Do::Write(REVOKED.into(), kept.to_string().into_bytes()));
        for at in 0..self.store.len() {
            let one = &self.store[at];
            let is_retired = one.approval.as_ref().is_some_and(|approval| approval.is_retired(&self.trusted));
            let problem = if self.is_revoked(&one.id, &one.sha256) { "revoked" } else { "untrusted_key" };
            if problem == "untrusted_key" && !is_retired {
                continue;
            }
            let one = &mut self.store[at];
            one.problem = Some(problem);
            if std::mem::take(&mut one.is_running) {
                self.to_do.push(Do::Tell("withdrawn", one.id.clone()));
            }
        }
        self.index();
    }

    /// Takes in what of a list holds. Each is checked once, however often it is sent.
    fn check(&mut self, list: &Json, saved: &HashSet<&str>) {
        let part = |name| list.get(name).and_then(Json::list).unwrap_or_default();
        let had = self.failed.len();
        let mut changed = false;
        for one in part("revoked").iter().take(REVOCATIONS).filter_map(Revocation::read) {
            let reviewer = one.is_by(&self.trusted);
            if (!reviewer && (saved.is_empty() || !one.by_wallet())) || self.is_revoked(&one.plugin, &one.sha256) {
                continue;
            }
            let mark = hash(format!("revoke\n{}", one.json().sorted()).as_bytes());
            let known = one.by_wallet() && saved.contains(mark.as_str());
            if (!reviewer && !known) || self.failed.contains(&mark) {
                continue;
            }
            self.signatures += 1;
            if one.is_signed() {
                if one.by_wallet() {
                    changed |= !known;
                    self.wallet_withdrawals.push(mark);
                }
                self.revoked.insert((one.plugin.clone(), one.sha256.clone()));
                self.revocations.push(one);
            } else {
                self.fail(mark);
            }
        }
        for it in part("retired").iter().take(RETIREMENTS) {
            let is_ours = |key: &&str| self.trusted.keys.iter().any(|own| own == key) && !self.trusted.retired.contains(*key);
            let mark = hash(format!("retire\n{}", it.sorted()).as_bytes());
            if it.get_str("key").filter(is_ours).is_none() || self.failed.contains(&mark) {
                continue;
            }
            self.signatures += 1;
            if let Some(one) = Retirement::read(it) {
                self.trusted.retired.insert(one.key.clone());
                self.retirements.push(one);
            } else {
                self.fail(mark);
            }
        }
        if changed || self.failed.len() > had {
            while let Some(oldest) = self.failed_since.pop_front_if(|_| self.failed.len() > FAILED) {
                self.failed.remove(&oldest);
            }
            let marks: Vec<_> = self.failed_since.iter().cloned().collect();
            let mut cache = json!({ "v": 1, "marks": marks }).into_map();
            if !self.wallet_withdrawals.is_empty() {
                cache.set("withdrawals", self.wallet_withdrawals.clone());
            }
            self.to_do.push(Do::Write(UNVERIFIED.into(), Json::Map(cache).to_string().into_bytes()));
        }
    }
    fn fail(&mut self, mark: String) {
        self.failed.insert(mark.clone());
        self.failed_since.push_back(mark);
    }
}

#[cfg(test)]
#[test]
fn released_check_history_preserves_first_seen_order() {
    // InstalledPlugins._readFailed added the saved marks to an ordered Dart set.
    let a = "a".repeat(64);
    let b = "b".repeat(64);
    let marks = vec![a.clone(), b.clone(), a.clone()];
    let kept = Kept { unverified: Some(json!({"v":1, "marks":marks})), ..Kept::default() };
    let local = Installed::open(Here::default(), Trusted::default(), kept);
    assert_eq!(local.failed_since.into_iter().collect::<Vec<_>>(), [a, b]);
}
