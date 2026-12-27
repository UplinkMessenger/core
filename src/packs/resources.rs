//! The Runestone resource pack hub. Only the named pictures may leave an archive.
//! The host opens the zip and draws the pixels. Re-check the choice after each
//! await: a late download can be kept but must never override a newer choice.
use crate::{calls, json, json::Json, text::units, wire};
use std::collections::HashSet;

const MIB: u32 = 1024 * 1024;
const WANTED: &[&str] = &[
    "chatbox/button",
    "chatbox/button_hovered",
    "chatbox/button_selected",
    "chatbox/button_new_messages",
    "chatbox/background",
    "chatbox/buttons_background_stones",
    "dialog/background",
    "dialog/background_brighter",
    "button/corner_top_left",
    "button/corner_top_right",
    "button/corner_bottom_left",
    "button/corner_bottom_right",
    "button/edge_top",
    "button/edge_bottom",
    "button/edge_left",
    "button/edge_right",
    "button/middle",
    "button/options_square",
    "other/window_close_button",
    "other/window_close_button_hovered",
    "resizeable_mode/side_panel_background",
    "resizeable_mode/tab_stone_middle",
    "other/minimap_orb_frame_small",
    "icon",
];

wire! {
    pub struct ResourceEntry {
        pub id: String,
        pub name: String,
        pub author: String,
        pub commit: String,
        pub tags: Vec<String>,
    }
    pub struct ResourceLimits {
        pub wanted: Vec<String>,
        pub archive: u32,
        pub picture: u32,
        pub side: u32,
        pub manifest: u32,
        pub connect: u32,
        pub wait: u32,
    }
    pub struct ResourceFile {
        pub file: bool,
        pub name: String,
        pub size: i64,
    }
    pub struct ResourceSprite {
        pub index: u32,
        pub name: String,
    }
    pub struct ResourceState {
        pub pictures: bool,
        pub fetching: Option<String>,
        pub failed: Option<String>,
    }
    pub struct ResourceStep {
        pub state: ResourceState,
        pub action: String,
    }
}

fn displayed(j: &Json) -> String {
    match j {
        Json::List(values) => format!("[{}]", values.iter().map(displayed).collect::<Vec<_>>().join(", ")),
        Json::Map(m) => format!("{{{}}}", m.0.iter().map(|(k, v)| format!("{k}: {}", displayed(v))).collect::<Vec<_>>().join(", ")),
        _ => j.text().map(|s| s.into_owned()).unwrap_or_else(|| j.to_string()),
    }
}

impl ResourceEntry {
    fn read(j: &Json) -> Option<Self> {
        let field = |names: &[&str]| names.iter().filter_map(|name| j.get(name)).find(|v| !v.is_null()).map(displayed);
        let id = field(&["internalName", "id"])?;
        let commit = field(&["commit"])?;
        if id.len() > 80
            || !id.as_bytes().first().is_some_and(u8::is_ascii_alphanumeric)
            || !id.bytes().all(|c| c.is_ascii_alphanumeric() || b"._-".contains(&c))
            || commit.len() != 40
            || !commit.bytes().all(|c| c.is_ascii_digit() || (b'a'..=b'f').contains(&c))
        {
            return None;
        }
        let name = field(&["displayName", "name"]).unwrap_or_default();
        let name = units::trim(&name);
        let name = units::start(if name.is_empty() { &id } else { name }, 60);
        let tags = match j.get("tags") {
            Some(Json::Null) | None => vec![],
            Some(list) => list.list()?.iter().map(displayed).collect(),
        };
        let author = units::trim(&field(&["author"]).unwrap_or_default()).to_owned();
        Some(Self { id, name, author, commit, tags })
    }

    fn kept(self) -> Json {
        json!({"internalName":self.id,"displayName":self.name,"author":self.author,"commit":self.commit,"tags":self.tags})
    }
}

fn sorted(mut packs: Vec<ResourceEntry>) -> Vec<ResourceEntry> {
    packs.sort_by_cached_key(|it| it.name.to_lowercase().encode_utf16().collect::<Vec<_>>());
    packs
}

fn step(mut state: ResourceState, event: &str, here: bool, pictures: bool, chosen: &str, current: Option<&str>, id: &str) -> ResourceStep {
    let action = match event {
        "start" if here => {
            state.pictures = pictures;
            "read"
        }
        "look" => {
            let start = pictures && !state.pictures;
            state.pictures = pictures;
            if start { "read" } else { "" }
        }
        "use" if here => {
            state.failed = None;
            "read"
        }
        "remove" if chosen == id => "clear",
        "read" if Some(chosen) != current => {
            if chosen.is_empty() {
                "plain"
            } else {
                "open"
            }
        }
        "missing" if chosen == id && pictures => "fetch",
        "loaded" if chosen == id => "draw",
        "fetch" if here && !id.is_empty() && state.fetching.is_none() => {
            state.fetching = Some(id.to_owned());
            state.failed = None;
            "download"
        }
        "downloaded" => {
            state.fetching = None;
            if chosen == id { "draw" } else { "" }
        }
        "failed" => {
            state.fetching = None;
            state.failed = Some(id.into());
            ""
        }
        "installed" => {
            state.failed = None;
            "draw"
        }
        _ => "",
    };
    ResourceStep { state, action: action.into() }
}

calls! {
    now {
        pub fn resource_here(browser: bool, store: bool) -> bool {
            !browser && !store
        }
        pub fn resource_limits() -> ResourceLimits {
            ResourceLimits {
                wanted: WANTED.iter().map(|s| s.to_string()).collect(),
                archive: 16 * MIB,
                picture: MIB,
                side: 1024,
                manifest: 4 * MIB,
                connect: 20,
                wait: 30,
            }
        }
        pub fn resource_entry(raw: &str) -> Option<ResourceEntry> {
            ResourceEntry::read(&Json::read(raw)?)
        }
        pub fn resource_record(entry: ResourceEntry) -> String {
            entry.kept().to_string()
        }
        pub fn resource_hub(bytes: &[u8]) -> Option<Vec<ResourceEntry>> {
            let text = std::str::from_utf8(bytes).ok()?;
            let data = Json::read(text.strip_prefix('\u{feff}').unwrap_or(text))?;
            let mut packs = vec![];
            for item in data.list()? {
                if let Some(entry) = ResourceEntry::read(item) {
                    packs.push(entry);
                }
                // A valid record with non-list tags made the hub fail to load.
                else if item.get("tags").is_some_and(|t| !t.is_null() && t.list().is_none()) {
                    let mut test = item.clone().into_map();
                    test.remove("tags");
                    if ResourceEntry::read(&Json::Map(test)).is_some() {
                        return None;
                    }
                }
            }
            Some(sorted(packs))
        }
        pub fn resource_find(entries: Vec<ResourceEntry>, id: &str) -> Option<ResourceEntry> {
            entries.into_iter().rev().find(|e| e.id == id)
        }
        pub fn resource_metadata(paths: Vec<String>) -> Vec<u32> {
            paths.iter().enumerate().filter_map(|(i, p)| p.ends_with(".json").then_some(i as u32)).collect()
        }
        pub fn resource_installed(records: Vec<String>, archives: Vec<String>) -> Vec<ResourceEntry> {
            let present = archives.into_iter().collect::<HashSet<_>>();
            sorted(records.into_iter().filter_map(|raw| resource_entry(&raw)).filter(|entry| present.contains(&format!("{}.zip", entry.id))).collect())
        }
        pub fn resource_sprites(files: Vec<ResourceFile>) -> Vec<ResourceSprite> {
            files
                .into_iter()
                .enumerate()
                .filter_map(|(index, file)| {
                    if !file.file || file.size > i64::from(MIB) {
                        return None;
                    }
                    let path = file.name.strip_suffix(".png")?;
                    let name = path.split_once('/').map_or(path, |(_, n)| n);
                    WANTED.contains(&name).then(|| ResourceSprite { index: index as u32, name: name.to_owned() })
                })
                .collect()
        }
        pub fn resource_step(state: ResourceState, event: &str, here: bool, pictures: bool, chosen: &str, current: Option<&str>, id: &str) -> ResourceStep {
            step(state, event, here, pictures, chosen, current, id)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn entries_and_archive_members_match_dart() {
        let data = Json::read(include_str!("../../vectors/resource_pack_v1.json")).unwrap();
        for item in data.get("rows").unwrap().list().unwrap() {
            let [raw, want] = item.list().unwrap() else { panic!() };
            assert_eq!(resource_entry(&raw.to_string()).map(ResourceEntry::kept).unwrap_or_default(), *want);
        }
        let files = data
            .get("files")
            .unwrap()
            .list()
            .unwrap()
            .iter()
            .map(|file| {
                let [file, name, size] = file.list().unwrap() else { panic!() };
                ResourceFile { file: file.bool().unwrap(), name: name.str().unwrap().to_owned(), size: size.int().unwrap() }
            })
            .collect();
        let names = resource_sprites(files).into_iter().map(|file| Json::from(file.name)).collect();
        assert_eq!(Json::List(names), *data.get("sprites").unwrap());
    }

    #[test]
    fn only_a_complete_local_pair_counts() {
        let raw = |id: &str| json!({"id":id,"commit":"a".repeat(40)}).to_string();
        let got = resource_installed(vec![raw("a"), raw("Z"), raw("b")], vec!["Z.zip".into(), "b.zip".into()]);
        assert_eq!(got.iter().map(|e| &*e.id).collect::<Vec<_>>(), ["b", "Z"]);
        assert!(resource_hub(b"{}").is_none());
        assert!(resource_hub(&[0xff]).is_none());
    }

    #[test]
    fn stale_reads_and_late_downloads_do_not_change_the_look() {
        let state = ResourceState { pictures: true, fetching: None, failed: None };
        let take = |state, event, chosen| step(state, event, true, true, chosen, None, "x");
        assert_eq!(take(state.clone(), "loaded", "y").action, "");
        let got = take(state, "fetch", "x");
        assert_eq!(got.action, "download");
        assert_eq!(take(got.state.clone(), "fetch", "x").action, "");
        let next = take(got.state, "downloaded", "y");
        assert!(next.state.fetching.is_none() && next.action.is_empty());
        assert_eq!(take(next.state, "read", "").action, "plain");
    }
}
