//! The order of the pages under Settings and how a linked section is reached.
use crate::text::units;
use crate::{calls, wire};
use std::collections::{HashMap, HashSet};

wire! {
    /// A searchable name and the words on its page, folded once when the index opens.
    pub struct SettingsEntry {
        pub name: String,
        pub words: Vec<String>,
        pub duplicate: bool,
    }
    /// A built-in or contributed section before grouping.
    pub struct SettingsSectionInfo {
        pub id: String,
        pub group: String,
        pub label: String,
        pub device: String,
        pub home: String,
    }
    /// The place of a section in Settings. Children that have a page of their own
    /// open from a row on the parent's page. Others are drawn there inline.
    pub struct SettingsPlace {
        pub id: String,
        pub inside: String,
        pub apart: bool,
        pub linked: bool,
    }
}

const LEFT_OUT: &[&str] = &[
    "plugin-performance",
    "vpn",
    "wallet",
    "plugin-cleaner",
    "plugin-codes",
    "plugin-kinds",
    "plugin-spam",
    "plugin-strangers",
    "plugin-quiet",
    "tests",
    "android-alerts",
    "rcs",
    "android",
    "keyboard",
    "texts",
    "updates",
    "developer",
    "api",
    "agents",
    "connections",
    "encryption",
];
const PLUGINS: &[&str] = &[
    "wallet",
    "spotify",
    "codex",
    "claude",
    "notion",
    "humancheck",
    "voicechanger",
    "discordcloner",
    "codes",
    "kinds",
    "spam",
    "strangers",
    "cleaner",
    "quiet",
];

calls! {
    now {
        /// Words of the translated setting, folded as for the rest of the app.
        pub fn settings_words(text: &str) -> Vec<String> {
            words(text).map(String::from).collect()
        }

        /// Whether every query word starts a word of the setting.
        pub fn settings_matches(want: Vec<&str>, have: Vec<&str>) -> bool {
            !want.is_empty() && starts(&want,&have)
        }

        /// Matching positions, exact names first, then prefixes, names and other text.
        pub fn settings_find(needle: &str, entries: Vec<SettingsEntry>, limit: u32) -> Vec<u32> {
            let want: Vec<_> = words(needle).collect();
            if want.is_empty() || limit == 0 { return vec![]; }
            let mut ranked = [vec![],vec![],vec![],vec![]];
            for (index,entry) in entries.into_iter().enumerate() {
                if !starts(&want,&entry.words) { continue; }
                let name = starts(&want,&words(&entry.name).collect::<Vec<_>>());
                if entry.duplicate && name { continue; }
                let rank = if entry.name == needle {0} else if entry.name.starts_with(needle) {1} else if name {2} else {3};
                ranked[rank].push(index as u32);
            }
            ranked.into_iter().flatten().take(limit as usize).collect()
        }

        /// Destinations omitted from the store build.
        pub fn settings_omitted(plugin: bool) -> Vec<String> {
            (if plugin { PLUGINS } else { LEFT_OUT }).iter().copied().map(Into::into).collect()
        }

        /// Which values are read as the settings model opens or refreshes.
        pub fn settings_requests(developer: bool) -> Vec<String> {
            ["status","ownNumber","update","e2e","myKey","blocked","keyboardHere","arriving","computers","unrestricted","phoneAddresses","mms","log","archived"]
                .into_iter().filter(|name| developer || *name != "log").map(Into::into).collect()
        }

        /// How long before the next refresh after a change on the phone.
        pub fn settings_refresh(since_ms: i64) -> i64 {
            500_i64.saturating_sub(since_ms.saturating_abs()).max(0)
        }

        /// The sections in their order. Give the translated labels folded as for search.
        pub fn settings_order(sections: Vec<SettingsSectionInfo>, computer: bool, store: bool) -> Vec<String> {
            ordered(sections, computer, store)
        }

        /// Folds the surviving sections, including the plugin pages in each home, in the order given.
        pub fn settings_pages(sections: Vec<SettingsSectionInfo>, computer: bool, browser: bool) -> Vec<SettingsPlace> {
            pages(&sections, computer, browser)
        }
    }
}

fn words(text: &str) -> impl Iterator<Item = &str> {
    text.split(|c| !crate::text::letters::is_word(c)).filter(|s| !s.is_empty())
}

fn starts(want: &[&str], have: &[impl AsRef<str>]) -> bool {
    want.iter().all(|w| have.iter().any(|s| s.as_ref().starts_with(*w)))
}

fn ordered(mut sections: Vec<SettingsSectionInfo>, computer: bool, store: bool) -> Vec<String> {
    let here = if computer { "computer" } else { "phone" };
    sections.retain(|s| (s.device == "everywhere" || s.device == here) && (!store || !LEFT_OUT.contains(&s.id.as_str())));
    let rank = |s: &SettingsSectionInfo| match s.group.as_str() {
        "plugins" => 0,
        "plugin-pages" => 2,
        _ => 1,
    };
    sections
        .sort_by(|a, b| rank(a).cmp(&rank(b)).then_with(|| if rank(a) == 2 { units::order(&a.label, &b.label) } else { std::cmp::Ordering::Equal }));
    sections.into_iter().map(|s| s.id).collect()
}

fn pages(sections: &[SettingsSectionInfo], computer: bool, browser: bool) -> Vec<SettingsPlace> {
    let mut available: HashSet<&str> = sections.iter().map(|s| s.id.as_str()).collect();
    let mut by_home: HashMap<&str, Vec<&str>> = HashMap::new();
    for s in sections {
        if !s.home.is_empty() {
            by_home.entry(&s.home).or_default().push(&s.id);
        }
    }
    let mut parts = Vec::new();
    let mut listed = Vec::new();
    let item = |key: &str, parent: &str, apart, linked| SettingsPlace { id: key.into(), inside: parent.into(), apart, linked };
    if !computer {
        available.insert("phone");
    }
    for (parent, children, inline) in [
        ("phone", "texts android", "texts android"),
        ("developer", "api tests *", ""),
        ("voice", "*", ""),
        ("you", "me friends-joining wallet", "me"),
        ("presence", "*", ""),
        ("conversations", "messages receipts archived *", "messages receipts"),
        ("alerts", "notifications sounds", "notifications sounds"),
        ("look", "appearance", "appearance"),
        ("security", "security-switches * encryption vpn blocked pay-to-dm reports both-here usage", "security-switches both-here usage"),
        ("storage", "file-cache *", ""),
        ("devices", "computers phone account-sessions rcs gmessages connections agents keyboard", ""),
        ("network", "routes-switches vpn host-relay", "routes-switches"),
        ("about-app", "language shortcuts kept updates mac-updates about mac-about browser-about developer", ""),
    ] {
        if matches!(parent, "phone" | "developer" | "voice") && !available.contains(parent) {
            continue;
        }
        let home = match parent {
            "conversations" => "messages",
            "security" => "safety",
            "voice" => "calls",
            _ => parent,
        };
        let before = parts.len();
        let mut take = |id: &str| {
            if available.remove(id) {
                parts.push(item(id, parent, !inline.split_whitespace().any(|s| s == id), true));
            }
        };
        for child in children.split_whitespace() {
            if child == "*" {
                if let Some(group) = by_home.get(home) {
                    for id in group {
                        take(id);
                    }
                }
            } else if parent != "security" || child != "vpn" || browser {
                take(child);
            }
        }
        if !matches!(parent, "phone" | "developer" | "voice") && (parts.len() != before || !matches!(parent, "storage" | "presence")) {
            listed.push(item(parent, "", false, false));
        }
        let beside = match parent {
            "alerts" => "voice",
            "devices" => "work-apps",
            _ => "",
        };
        if !beside.is_empty() && available.remove(beside) {
            listed.push(item(beside, "", false, false));
        }
    }
    for (parent, names) in [
        ("look", "manage-looks background emoji-effects emoji effects"),
        ("voice", "processing"),
        ("alerts", "plugin-quiet"),
        ("conversations", "message-marks"),
        ("alerts", "android-alerts"),
        ("security", "privacy encryption-method ip-mask app-lock"),
        ("network", "routes-relay routes-direct routes-lan routes-sms routes-lora routes-check routes-people routes-lately"),
    ] {
        for name in names.split_whitespace() {
            if available.remove(name) || name == "privacy" {
                parts.push(item(name, parent, name != "privacy", false));
            }
        }
    }
    for section in sections {
        if section.id.starts_with("inbox-") && available.remove(section.id.as_str()) {
            parts.push(item(&section.id, "devices", true, false));
        }
    }
    let mut result = Vec::new();
    for section in sections {
        if section.id == "me" {
            result.append(&mut listed);
            result.append(&mut parts);
        } else if available.contains(section.id.as_str()) {
            result.push(item(&section.id, "", false, false));
        }
    }
    result
}
