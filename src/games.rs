//! Program names from the device. A library folder names the game unless the person named the program themselves.
#![allow(dead_code)] // until the app asks it
use crate::text::units;
use std::collections::{HashMap, HashSet};

const LIBRARIES: &[&str] = &[
    "/steamapps/common/", "/epic games/", "/gog games/", "/gog galaxy/games/", "/xboxgames/",
    "/riot games/", "/ubisoft game launcher/games/", "/ea games/", "/origin games/",
];
const SKIP: &[&str] = &[
    "steamworks shared", "steamvr", "steam controller configs", "launcher", "epic online services", "directxredist",
    "riot client", "proton", "steamlinuxruntime", "wallpaper_engine", "wallpaper engine", "lively wallpaper", "desktop mate",
    "bongo cat", "banana", "lossless scaling", "fpsmonitor", "fps monitor", "displayfusion", "duet display", "spacedesk",
    "soundpad", "voicemod", "voicemeeter", "mixitup", "virtual desktop streamer", "ovr toolkit", "ovr advanced settings",
    "fpsvr", "xsoverlay", "vr performance toolkit", "blender", "aseprite", "krita", "obs studio", "pixel composer",
    "rpg maker mv", "rpg maker mz", "gamemaker studio 2", "source filmmaker", "substance painter", "mouse jiggler",
];
const HELPERS: &[&str] = &[
    "crash", "report", "helper", "updater", "unins", "install", "setup", "redist", "easyanticheat", "anticheat",
    "battleye", "launcher", "webhelper", "cefprocess", "overlay", "service",
];
const PLAYERS: &[&str] = &[
    "spotify", "deezer", "applemusic", "tidal", "amazon music", "amazonmusic", "zunemusic", "foobar2000", "musicbee",
    "aimp", "winamp", "itunes", "cider", "qobuz", "soundcloud", "pandora", "youtubemusic", "youtube music",
];

fn music_app(id: &str) -> bool {
    if id.is_empty() || units::length(id) > 200 {
        return false;
    }
    let id = id.to_lowercase();
    PLAYERS.iter().any(|&name| id.contains(name))
}

fn known(name: &str) -> Option<&'static str> {
    Some(match name {
        "runelite" | "osclient" | "old school runescape" => "Old School RuneScape",
        "rs2client" => "RuneScape",
        "minecraft" | "minecraft.windows" | "minecraftlauncher" => "Minecraft",
        "leagueclient" | "league of legends" => "League of Legends",
        "valorant-win64-shipping" => "VALORANT",
        "fortniteclient-win64-shipping" => "Fortnite",
        "robloxplayerbeta" | "roblox" => "Roblox",
        "overwatch" => "Overwatch 2",
        "wow" | "world of warcraft" => "World of Warcraft",
        "diablo iv" => "Diablo IV",
        "hearthstone" => "Hearthstone",
        "genshinimpact" => "Genshin Impact",
        "starrail" => "Honkai: Star Rail",
        "ffxiv_dx11" => "Final Fantasy XIV",
        "gta5" => "Grand Theft Auto V",
        "rocketleague" => "Rocket League",
        "eldenring" => "Elden Ring",
        "pathofexile" | "pathofexile_x64" => "Path of Exile",
        "osu!" => "osu!",
        "factorio" => "Factorio",
        "dwarf fortress" => "Dwarf Fortress",
        _ => return None,
    })
}

fn bundle(path: &str) -> Option<&str> {
    if ["/System/", "/usr/", "/Library/Apple/"].iter().any(|&root| path.starts_with(root)) {
        return None;
    }
    Some(&path[..path.find(".app/")? + 4])
}

fn title(name: &str) -> &str {
    let lower = name.to_ascii_lowercase();
    if lower.ends_with(".exe") || lower.ends_with(".app") { &name[..name.len() - 4] } else { name }
}

fn game(path: &str, extra: &[&str]) -> Option<String> {
    let path = path.replace('\\', "/");
    let file = path.rsplit('/').next()?;
    let stem = file.to_lowercase();
    let stem = stem.strip_suffix(".exe").unwrap_or(&stem);
    let app = bundle(&path).and_then(|p| p.rsplit('/').next()).map(title);
    let name = app.map(str::to_lowercase);
    for &also in extra {
        let n = title(also).to_lowercase();
        if !n.is_empty() && (n == stem || Some(&n) == name.as_ref()) {
            return Some(app.unwrap_or_else(|| title(file)).into());
        }
    }
    // Folding only the ASCII separators preserves byte offsets for a path containing non-ASCII folder names.
    let lower = path.to_ascii_lowercase();
    for &library in LIBRARIES {
        let Some(at) = lower.find(library) else { continue };
        let Some((folder, _)) = path[at + library.len()..].split_once('/') else { continue };
        if folder.is_empty() {
            continue;
        }
        let word = folder.to_lowercase();
        if SKIP.contains(&word.as_str()) || word.starts_with("proton ") || word.starts_with("steamlinuxruntime")
            || HELPERS.iter().any(|&part| stem.contains(part))
        {
            return None;
        }
        return Some(folder.into());
    }
    if (lower.contains("/minecraft/runtime/") || lower.contains("/.minecraft/runtime/")) && stem.starts_with("java") {
        return Some("Minecraft".into());
    }
    known(stem).or_else(|| known(name.as_deref()?)).map(str::to_owned)
}

#[derive(Default)]
struct Running(HashMap<String, i64>);

impl Running {
    fn newest(&mut self, found: &[&str], hidden: &[&str], now: i64) -> Option<&str> {
        let hidden: HashSet<_> = hidden.iter().map(|name| name.to_lowercase()).collect();
        let visible: HashSet<_> = found.iter().copied().filter(|name| !hidden.contains(&name.to_lowercase())).collect();
        self.0.retain(|name, _| visible.contains(name.as_str()));
        for game in visible {
            self.0.entry(game.into()).or_insert(now);
        }
        self.0.iter().min_by(|(a, x), (b, y)| y.cmp(x).then_with(|| units::order(a, b))).map(|(name, _)| name.as_str())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::json::Json;

    #[test]
    fn names_and_libraries() {
        let cases = Json::read(include_str!("../vectors/small_v1.json")).unwrap();
        for row in cases.get("games").unwrap().list().unwrap() {
            let r = row.list().unwrap();
            let extra = r[1].list().unwrap().iter().map(|s| s.str().unwrap()).collect::<Vec<_>>();
            assert_eq!(game(r[0].str().unwrap(), &extra).as_deref(), r[2].str());
        }
        for row in cases.get("players").unwrap().list().unwrap() {
            let r = row.list().unwrap();
            assert_eq!(r[0].str().is_some_and(music_app), r[1].bool().unwrap());
        }
        assert!(!music_app(&format!("Spotify{}", "🎧".repeat(97))));
    }

    #[test]
    fn a_newer_game_wins_until_it_leaves() {
        let mut running = Running::default();
        assert_eq!(running.newest(&["B", "A"], &[], 10), Some("A"));
        assert_eq!(running.newest(&["B", "A", "C"], &[], 20), Some("C"));
        assert_eq!(running.newest(&["B", "A", "C"], &["c"], 30), Some("A"));
        assert_eq!(running.newest(&[], &[], 40), None);
    }
}
