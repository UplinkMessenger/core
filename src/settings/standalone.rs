//! The unpaired device's record. The host serialises the file handles and reports
//! errors. Only changed choices have to cross the boundary on a normal save.
use super::record::{self, SettingsDelta, SettingsPatches};
use crate::json::Json;
use crate::running::{Core, Engine, Kept};
use crate::{calls, crypto, files, json, patterns, wire};
use std::collections::{HashMap, HashSet};

patterns! {
    OURS = r"^(standalone\.json(\.history)?(\.new|\.unreadable-[0-9]+)?|secret-chats\.key(\.unreadable-[0-9]+)?(-wal|-shm)?|identity\.key(\.new)?|secret-names\.json|secret-[a-z0-9_]+\.key(\.new)?)(\.[0-9]+\.[0-9]+\.[0-9a-f]{16}\.tmp)?$";
}

wire! {
    /// Strings cross the regular wire as UTF-8. Only an isolated UTF-16
    /// surrogate needs the original code units as well.
    pub struct ChoiceUnits {
        pub name: String,
        pub units: Vec<i16>,
    }
    pub struct StandaloneRead {
        pub prefs: Vec<Kept>,
        pub buddies: String,
        pub within: bool,
        pub ours: bool,
        pub halves: Vec<ChoiceUnits>,
    }
    pub struct StandaloneWrite {
        pub bytes: Option<Vec<u8>>,
        pub text: Option<String>,
        pub beside: Option<SettingsPatches>,
    }
    pub struct StoredIdentity {
        pub scalar: Vec<u8>,
        pub write: Option<String>,
    }
    pub struct SecretIndex {
        pub names: Vec<String>,
        pub write: Option<String>,
    }
}

#[derive(Default)]
pub struct Store {
    loaded: bool,
    prefs: Vec<Kept>,
    index: HashMap<String, usize>,
    buddies: String,
    halves: Vec<Kept>,
    revision: Option<String>,
    // No base means the next write must be whole, including after a failed write.
    base: Option<usize>,
    delta: HashMap<String, SettingsDelta>,
}
impl Engine for Store {}

impl Store {
    fn set(&mut self, Kept { name, value }: Kept) {
        let i = *self.index.entry(name.clone()).or_insert(self.prefs.len());
        if let Some(row) = self.prefs.get(i)
            && row.value == value
        {
            return;
        }
        if self.base.is_some() {
            let d = self.delta.entry(name.clone()).or_insert_with(|| {
                let base = self.prefs.get(i).map(|p| p.value.clone());
                SettingsDelta { name: name.clone(), kept: base.clone(), base, now: None }
            });
            d.now = Some(value.clone());
        }
        if let Some(row) = self.prefs.get_mut(i) {
            row.value = value;
        } else {
            self.prefs.push(Kept { name, value });
        }
    }

    fn committed(&mut self) {
        self.delta.retain(|_, d| {
            d.kept.clone_from(&d.now);
            d.kept != d.base
        });
    }

    fn save(&mut self, folder: bool) -> StandaloneWrite {
        let mut revise = self.revision.is_some();
        if folder && let Some(size) = self.base {
            let mut differences = self.delta.values().cloned().collect::<Vec<_>>();
            differences.sort_by_key(|d| self.index[&d.name]);
            if let Some(patch) = record::settings_beside(self.revision.as_deref().unwrap_or(""), differences)
                && !record::settings_too_long(patch.marks.as_deref().map_or(0, crate::text::units::length) as i64, size as i64)
            {
                if revise || (patch.marks.is_none() && patch.activity.is_none()) {
                    self.committed();
                    return StandaloneWrite { bytes: None, text: None, beside: Some(patch) };
                }
                revise = true;
            }
        }
        self.revision = revise.then(|| files::hex(&crypto::random::<8>()));
        let text = record::settings_compose(self.prefs.clone(), Some(&self.buddies), self.revision.as_deref(), self.halves.clone());
        self.base =
            Some(self.prefs.iter().map(|row| crate::text::units::length(&row.value)).sum::<usize>() + crate::text::units::length(&self.buddies));
        self.delta.clear();
        if folder {
            StandaloneWrite { bytes: Some(text.into_bytes()), text: None, beside: None }
        } else {
            StandaloneWrite { text: Some(text), bytes: None, beside: None }
        }
    }
}

calls! {
    now {
        /// The account's other files in this folder are not ours to remove.
        pub fn standalone_files(names: Vec<String>) -> Vec<String> {
            names.into_iter().filter(|name| OURS.is_in(name)).collect()
        }
        pub fn standalone_secret(name: &str) -> String {
            let safe = name.chars().filter(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || *c == '_').collect::<String>();
            format!("secret-{safe}.key")
        }
        pub fn standalone_secrets(text: &str, add: Option<&str>) -> SecretIndex {
            let kept = Json::read(text).unwrap_or_default();
            let mut seen = HashSet::new();
            let mut names: Vec<String> = kept.list().unwrap_or_default().iter().map(record::string)
                .filter(|s| seen.insert(s.clone())).collect();
            let write = add.filter(|n| !seen.contains(*n)).map(|name| {
                names.push(name.to_owned());
                Json::List(names.iter().cloned().map(Json::Text).collect()).to_string()
            });
            SecretIndex { names, write }
        }
        pub fn standalone_identity(kept: Option<&str>) -> StoredIdentity {
            if let Some(scalar) = kept.filter(|s| s.len()==64).and_then(files::unhex).filter(|v| crypto::key_fits(v)) {
                return StoredIdentity { scalar, write: None };
            }
            let scalar = crypto::new_key();
            StoredIdentity { write: Some(files::hex(&scalar)), scalar }
        }
        pub fn standalone_note(note: Option<&str>) -> Option<String> {
            note.map(|n| json!({"prefs": json!({"acct_note": n})}).to_string())
        }
        pub fn standalone_due(changed: bool, within: bool, blocks: bool) -> bool {
            changed && !(within && blocks)
        }
        pub fn settings_patch(text: &str, revision: &str) -> Option<Vec<Kept>> {
            let file = Json::read(text)?;
            if file.get_str("base")? != revision { return None; }
            Some(file.get("changes")?.map()?.0.iter().filter_map(|(name, value)| {
                Some(Kept {name: name.clone(), value: value.text()?.into_owned()})
            }).collect())
        }
    }
    turn {
        pub fn standalone_read(core: &mut Core, text: Option<&str>, marks: Option<&str>, activity: Option<&str>) -> Option<StandaloneRead> {
            let store = &mut *core.standalone;
            *store = Store::default();
            let record = record::settings_file(text.unwrap_or("{}"), false, marks, activity)?;
            store.loaded = true;
            store.revision = record.revision;
            store.halves = record.halves;
            store.buddies = record.buddies;
            for row in record.prefs { store.set(row); }
            if !record.within { store.base = text.map(crate::text::units::length); }
            for row in record.marks.into_iter().chain(record.activity).flatten() { store.set(row); }
            store.committed();
            Some(StandaloneRead {
                prefs: store.prefs.clone(), buddies: store.buddies.clone(),
                halves: store.halves.iter().filter_map(|row| {
                    let Json::Halves(raw) = Json::read(&row.value)? else { return None };
                    let i = *store.index.get(&row.name)?;
                    if store.prefs[i].value != String::from_utf16_lossy(&raw) { return None; }
                    Some(ChoiceUnits { name: row.name.clone(), units: raw.into_iter().map(|unit|unit as i16).collect() })
                }).collect(),
                within: record.within, ours: record.ours,
            })
        }
        /// A lost turn asks for the entire host snapshot once. Never replace a good
        /// record with just the choices that happened to change since the restart.
        pub fn standalone_save(core: &mut Core, folder: bool, changes: Vec<Kept>, buddies: Option<String>,
                               restore: bool, halves: Vec<ChoiceUnits>) -> Option<StandaloneWrite> {
            let store = &mut *core.standalone;
            if restore {
                *store = Store { loaded: true, ..Store::default() };
            }
            if !store.loaded { return None; }
            if let Some(next) = buddies && next != store.buddies {
                store.buddies = next;
                store.base = None;
            }
            for row in changes {
                // A literal replacement character has the same UTF-8 rendering
                // as a lone surrogate, but differs in the persisted JSON.
                let before = store.halves.len();
                store.halves.retain(|old| old.name != row.name);
                if store.halves.len() != before { store.base = None; }
                store.set(row);
            }
            for row in halves {
                let raw = Json::Halves(row.units.into_iter().map(|v| v as u16).collect());
                store.halves.push(Kept { name: row.name, value: raw.to_string() });
                store.base = None;
            }
            Some(store.save(folder))
        }
        pub fn standalone_failed(core: &mut Core) { core.standalone.base = None; }
        pub fn standalone_forget(core: &mut Core) { *core.standalone = Store::default(); }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_failed_patch_is_replaced_and_the_base_changes() {
        let mut core = Core::default();
        let base = format!(r#"{{"prefs":{{"theme":"{}"}},"rev":"a"}}"#, "x".repeat(500));
        let first = r#"{"base":"a","changes":{"voice_read":"one"}}"#;
        let file = standalone_read(&mut core, Some(&base), Some(first), None).unwrap();
        assert_eq!(file.prefs[1].value, "one");
        let change = |s: &str| vec![Kept { name: "voice_read".into(), value: s.into() }];
        let patch = standalone_save(&mut core, true, change("two"), None, false, vec![]).unwrap();
        assert_eq!(patch.beside.unwrap().marks.unwrap(), first.replace("one", "two"));
        standalone_failed(&mut core);
        let next = standalone_save(&mut core, true, vec![], None, false, vec![]).unwrap().bytes.unwrap();
        let next = std::str::from_utf8(&next).unwrap();
        let read = standalone_read(&mut core, Some(next), Some(first), None).unwrap();
        assert_eq!(read.prefs[1].value, "two");
        standalone_forget(&mut core);
        assert!(standalone_save(&mut core, true, change("three"), None, false, vec![]).is_none());
    }

    #[test]
    fn an_unpaired_unit_is_neither_erased_nor_confused_with_a_real_replacement() {
        let mut core = Core::default();
        let units = ChoiceUnits { name: "a".into(), units: vec![0xd800u16 as i16] };
        let changed = || vec![Kept { name: "a".into(), value: "�".into() }];
        let old = standalone_save(&mut core, false, changed(), Some("[]".into()), true, vec![units.clone()]).unwrap().text.unwrap();
        assert!(old.contains(r#""a":"\ud800""#));
        assert_eq!(standalone_read(&mut core, Some(&old), None, None).unwrap().halves, [units]);
        let bytes = standalone_save(&mut core, true, changed(), None, false, vec![]).unwrap().bytes.unwrap();
        let clean = String::from_utf8(bytes).unwrap();
        assert!(clean.contains(r#""a":"�""#));
    }

    #[test]
    fn wipe_leaves_other_apps_alone() {
        let ours = standalone_files(
            ["secret-chats.key-shm", "pairing.json", "secret-x.key", "secret-a.key.new", "identity.key", "secret_.key"].map(String::from).to_vec(),
        );
        assert_eq!(ours, ["secret-chats.key-shm", "secret-x.key", "secret-a.key.new", "identity.key"]);
        assert_eq!(standalone_note(Some("removed")).unwrap(), r#"{"prefs":{"acct_note":"removed"}}"#);
        let identity = standalone_identity(None);
        assert_eq!(standalone_identity(identity.write.as_deref()).scalar, identity.scalar);
    }
}
