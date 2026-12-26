//! How devices kept their plugins, choices and unfinished messages the same in the app, and each rule in words.
use super::names;
use super::portable::{Document, Draft, Topic, hidden_name};
use super::switched::{Chosen, Step, Switched, step};
use crate::account::rows::{Rows, same};
use crate::json;
use crate::json::{Json, Map};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::LazyLock;

/// The recording, or a larger one that is not in the repository.
static RECORDED: LazyLock<Json> = LazyLock::new(|| {
    let more = std::env::var("PACKS_SYNC").map(|path| std::fs::read_to_string(path).unwrap());
    let text = more.as_deref().unwrap_or(include_str!("../../vectors/packs_sync_v1.json"));
    Json::read(text.replace("$long", &"x".repeat(8192)).replace("$over", &"é".repeat(4097)).trim()).unwrap()
});

fn part(name: &str) -> &'static [Json] {
    RECORDED.get(name).and_then(Json::list).unwrap()
}
fn list(it: &Json) -> &[Json] {
    it.list().unwrap()
}
fn text(it: &Json) -> &str {
    it.str().unwrap()
}
fn is_so(it: &Json) -> bool {
    *it == Json::Bool(true)
}
fn maybe(it: &Json) -> Option<&Map> {
    it.map()
}

/// A device of the recording, with its plugins.
struct Device {
    has_packs: bool,
    plugins: BTreeMap<String, bool>,
    chose: BTreeSet<String>,
    signed_in: BTreeSet<String>,
    versions: BTreeMap<String, String>,
    listed: Option<String>,
    account: String,
    list: Switched,
    /// The app had begun its list, and written nothing yet.
    is_unsaved: bool,
}

impl Device {
    fn new(it: &Json) -> Self {
        let [has_packs, plugins, chose, signed_in] = list(it) else { panic!() };
        let names = |it: &Json| list(it).iter().map(|one| text(one).to_owned()).collect();
        Self {
            has_packs: is_so(has_packs),
            plugins: plugins.members().iter().map(|(id, on)| (id.clone(), is_so(on))).collect(),
            chose: names(chose),
            signed_in: names(signed_in),
            versions: BTreeMap::new(),
            listed: None,
            account: "acct-1".into(),
            list: Switched::default(),
            is_unsaved: false,
        }
    }
    fn chosen(&self) -> Vec<Chosen> {
        let all = self.plugins.iter().filter(|(id, _)| self.chose.contains(*id));
        all.map(|(id, on)| (id.clone(), *on, self.versions.get(id).cloned())).collect()
    }
    /// Follows the lines that wait, as the app does: a pack is added once the marketplace has it as new.
    fn follow(&mut self) -> Vec<String> {
        let mut did = Vec::new();
        for (id, line) in self.list.waiting() {
            let here = self.plugins.get(&id).map(|on| (*on, id.starts_with("net") && self.signed_in.contains(&id)));
            match step(&id, &line, here) {
                Step::Nothing => {}
                Step::Wait => continue,
                Step::Turn(on) => {
                    did.push(format!("turn {id} {on}"));
                    self.plugins.insert(id.clone(), on);
                }
                Step::Add(_) if !self.has_packs => {}
                Step::Add(pack) => {
                    let wanted = line.version.as_deref().and_then(names::version);
                    let Some(listed) = self.listed.clone().filter(|listed| names::version(listed) >= wanted) else { continue };
                    did.push(format!("add {pack} {listed}"));
                    self.plugins.insert(id.clone(), true);
                    self.versions.insert(id.clone(), listed);
                }
            }
            self.list.follow(&id, &line);
        }
        did
    }
    fn sync(&mut self, blob: &mut Json) -> Vec<String> {
        self.list.begin(&self.account, &self.chosen());
        self.is_unsaved = !self.list.join(maybe(blob));
        if self.is_unsaved {
            return Vec::new();
        }
        let did = self.follow();
        if let Some(next) = self.list.to_write(maybe(blob)) {
            *blob = next.into();
        }
        did
    }
}

#[test]
fn plugins_are_switched_on_every_device_as_in_the_app() {
    const IDS: [&str; 8] = ["spam", "codes", "netslack", "netsignal", "xbills", "xparcels", "performance", "new"];
    for (run, it) in part("switches").iter().enumerate() {
        let [start, steps] = list(it) else { panic!() };
        let mut devices: Vec<_> = list(start).iter().map(Device::new).collect();
        let (mut blob, mut told) = (Json::Null, Json::Null);
        for (at, it) in list(steps).iter().enumerate() {
            let [n, now, op, did, kept, relay, since] = list(it) else { panic!() };
            let (device, op) = (&mut devices[n.int().unwrap() as usize], list(op));
            let now = now.int().unwrap();
            let done = match text(&op[0]) {
                "press" => {
                    let (id, on) = (text(&op[1]), is_so(&op[2]));
                    device.plugins.insert(id.into(), on);
                    device.chose.insert(id.into());
                    op[3].str().map(|version| device.versions.insert(id.into(), version.into()));
                    device.list.switch(id, on, op[3].str(), now);
                    Vec::new()
                }
                "sync" => device.sync(&mut blob),
                "goon" => {
                    device.plugins.insert(text(&op[1]).into(), is_so(&op[2]));
                    device.chose.insert(text(&op[1]).into());
                    device.list.go_on(&device.chosen(), now);
                    device.sync(&mut blob)
                }
                "listed" => {
                    device.listed = Some(text(&op[1]).into());
                    device.follow()
                }
                "blob" => {
                    blob = op[1].clone();
                    Vec::new()
                }
                _ => {
                    device.account = text(&op[1]).into();
                    Vec::new()
                }
            };
            let place = format!("run {run}, step {at}: {}", Json::List(op.to_vec()));
            assert_eq!(done.into_iter().collect::<BTreeSet<_>>(), list(did).iter().map(|one| text(one).into()).collect(), "{place}");
            let was = Json::read(text(kept)).unwrap_or(Switched::default().to_keep().as_str().into());
            let own = device.list.to_keep();
            if !text(kept).is_empty() && !device.is_unsaved {
                assert!(same(&Json::read(&own).unwrap(), &was), "{place}\n  was {was}\n  now {own}");
            }
            assert_eq!(Switched::read(&own), device.list, "{place}");
            if relay.str() != Some("=") {
                told = relay.clone();
            }
            assert!(same(&blob, &told), "{place}\n  was {told}\n  now {blob}");
            let own: Vec<_> = IDS.iter().map(|id| Json::from(device.list.on_since(id, maybe(&blob)))).collect();
            assert_eq!(Json::List(own), *since, "{place}");
        }
    }
}

/// What was kept, without the unfinished messages whose time is over: the app let go of those in its file later.
fn living(kept: &str, now: i64) -> Json {
    let mut it = Json::read(kept).unwrap().into_map();
    let mut items = it.get("items").unwrap().clone().into_map();
    let ends = |row: &Json| row.get("value").unwrap().get("until").or(row.get("expires")).and_then(Json::int);
    items.0.retain(|(_, row)| ends(row).is_none_or(|end| end > now));
    it.set("items", items);
    it.into()
}

const TOPICS: [Topic; 6] = [Topic::Connections, Topic::Preferences, Topic::Reminders, Topic::Filters, Topic::Drafts, Topic::Packs];

#[test]
fn documents_are_met_as_in_the_app() {
    let [base, runs] = part("documents") else { panic!() };
    let (base, nothing) = (base.int().unwrap(), Document::default().to_keep());
    for (run, it) in list(runs).iter().enumerate() {
        let [topic, steps] = list(it) else { panic!() };
        let topic = TOPICS[topic.int().unwrap() as usize];
        let mut documents = [Document::default(), Document::default(), Document::default()];
        let mut choices: [Map; 3] = Default::default();
        let (mut relay, mut revision, mut epoch, mut told) = (Json::Null, 0, "e1", Json::Null);
        for (at, it) in list(steps).iter().enumerate() {
            let [n, op, kept, record, shown] = list(it) else { panic!() };
            let (n, op) = (n.int().unwrap() as usize, list(op));
            let (document, own, device) = (&mut documents[n], &mut choices[n], ["phone", "desk", "tab"][n]);
            let place = format!("run {run}, step {at}: {}", &Json::List(op.to_vec()).to_string().chars().take(300).collect::<String>());
            let here = |own: &Map| Map(own.0.iter().filter(|(name, value)| topic.takes(name, text(value))).cloned().collect());
            match text(&op[0]) {
                "sync" => {
                    document.look(topic, &here(own), device, |_| false);
                    let read = maybe(&relay).cloned().unwrap_or_default();
                    let next = document.meet(topic, &read, &revision.to_string(), epoch, base);
                    assert_eq!(next.is_ok(), is_so(&op[1]), "{place}: {next:?}");
                    if next.is_ok() {
                        document.choices(topic).into_iter().for_each(|(name, value)| own.set(name, value));
                        document.followed(&here(own));
                    }
                    if let Ok(Some(next)) = next {
                        document.written(&next, epoch);
                        relay = next.into();
                        revision += 1;
                    }
                }
                "relay" => {
                    relay = op[1].clone();
                    revision += 1;
                }
                "lost" => (relay, revision, epoch) = (Json::Null, 0, "e2"),
                "draft" => {
                    let from = op[3].list().map(|from| Draft {
                        id: text(&from[0]).into(),
                        text: text(&from[1]).into(),
                        until: from[2].int().unwrap(),
                        n: from[3].int().unwrap(),
                        device: text(&from[4]).into(),
                    });
                    let new = op[5].str().map_or("none", |id| id.split_once(':').unwrap().1);
                    let id = document.write(("a", text(&op[1])), text(&op[2]), from.as_ref(), new, device, op[4].int().unwrap());
                    assert_eq!(id.as_deref(), op[5].str(), "{place}");
                }
                "first" => document.move_first(text(&op[1]), device),
                "rename" => document.rename(text(&op[1]), text(&op[2]), device),
                "forget" => document.list(text(&op[1]), None, device),
                _ => own.set(text(&op[1]), op[2].clone()),
            }
            let now = living(&document.to_keep(), base);
            let was = living(if text(kept).is_empty() { &nothing } else { text(kept) }, base);
            assert!(same(&now, &was), "{place}\n  was {was}\n  now {now}");
            assert_eq!(Document::read(&document.to_keep()).as_ref(), Some(&*document), "{place}");
            if record.str() != Some("=") {
                told = record.clone();
            }
            assert!(same(&relay, &told), "{place}\n  was {told}\n  now {relay}");
            let now = match topic {
                Topic::Drafts => {
                    let all = document.drafts("a", "one", base).into_iter();
                    let shown = |draft: Draft| {
                        let length = crate::text::units::length(&draft.text) as i64;
                        json!([draft.id, length, draft.until, draft.n, draft.device])
                    };
                    Json::List(all.map(shown).collect())
                }
                Topic::Connections => {
                    // The app draws every line that is something, those with a place first.
                    let is_drawn = |name: &&str| document.value(name).is_some_and(|value| value.get_str("network").is_some());
                    let order: Vec<_> = document.order().into_iter().filter(is_drawn).collect();
                    let was: Vec<_> = list(shown).iter().map(text).collect();
                    assert!(was.starts_with(&order), "{place}: {order:?} {was:?}");
                    assert_eq!(document.names().filter(is_drawn).collect::<BTreeSet<_>>(), was.into_iter().collect(), "{place}");
                    continue;
                }
                _ => own.clone().into(),
            };
            assert!(same(&now, shown), "{place}\n  was {shown}\n  now {now}");
        }
    }
}

#[test]
fn lines_changed_apart_are_joined_as_in_the_app() {
    for it in part("joins") {
        let [all, was, _] = list(it) else { panic!() };
        let mut rows = Rows::default();
        assert!(list(all).iter().all(|record| rows.join(record)));
        assert!(same(rows.record().get("items").unwrap(), was), "{all}\n  was {was}\n  now {:?}", rows.record());
    }
}

#[test]
fn only_choices_that_are_kept_the_same_are_taken_and_only_with_a_value_of_theirs() {
    for it in part("choices") {
        let [name, value, was] = list(it) else { panic!() };
        let is_one = [Topic::Preferences, Topic::Filters].iter().any(|topic| topic.takes(text(name), text(value)));
        assert_eq!(is_one, is_so(was), "{name} {value}");
    }
}

#[test]
fn a_line_goes_by_a_name_that_says_nothing() {
    for it in part("names") {
        let [account, service, user, of, was] = list(it) else { panic!() };
        assert_eq!(hidden_name(text(account), text(service), text(user), of.str()), text(was));
    }
}
