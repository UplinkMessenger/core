//! Program names from the device. A library folder names the game unless the person named the program themselves.
use crate::{calls, wire};
use crate::time::{SECOND, HOUR, DAY};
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

wire! {
    pub struct GameScan {
        pub games: Vec<String>,
        pub bundles: Vec<String>,
    }
    pub struct GameSeen {
        pub name: String,
        pub at: i64,
    }
    pub struct GameList {
        pub current: Option<String>,
        pub seen: Vec<GameSeen>,
    }
    pub struct GamePlaying {
        pub name: String,
        pub since: i64,
        pub music: bool,
        pub artist: String,
        pub length: i64,
    }
    pub struct GameNotice {
        pub mine: Option<GamePlaying>,
        pub friends: bool,
        pub spaces: bool,
        pub tell_friends: bool,
        pub tell_spaces: bool,
        pub told: Option<i64>,
    }
}

fn line(s: &str) -> String {
    let text = s.replace(['\u{2028}', '\u{2029}', '\x7f'], " ").replace(|c: char| c < ' ', " ");
    units::trim(&text).chars().take(60).collect()
}

fn continues(game: &GamePlaying, was: &GamePlaying) -> bool {
    game.name == was.name && game.music == was.music
        && (!game.music || game.artist == was.artist && game.since.abs_diff(was.since) < (5 * SECOND) as u64)
}

calls! {
    now {
        pub fn game_program(path: &str, extra: Vec<&str>) -> Option<String> {
            game(path, &extra)
        }
        pub fn game_bundle(path: &str) -> Option<String> {
            bundle(path).map(String::from)
        }
        pub fn game_player(id: &str) -> bool {
            music_app(id)
        }
        /// Only the names reach presence. Unrecognised Mac programs need a local lookup in their Info.plist.
        pub fn game_scan(paths: Vec<&str>, extra: Vec<&str>, mac: bool) -> GameScan {
            let mut games = Vec::new();
            let mut bundles = Vec::new();
            let mut asked = HashSet::new();
            for path in paths {
                if let Some(name) = game(path, &extra) {
                    games.push(name);
                } else if mac && let Some(app) = bundle(path) && asked.insert(app) {
                    bundles.push(app.to_owned());
                }
            }
            GameScan { games, bundles }
        }
        pub fn game_list(seen: Vec<GameSeen>, found: Vec<&str>, hidden: Vec<&str>, now: i64) -> GameList {
            let mut running = Running(seen.into_iter().map(|g| (g.name, g.at)).collect());
            let current = running.newest(&found, &hidden, now).map(str::to_owned);
            let seen = running.0.into_iter().map(|(name, at)| GameSeen { name, at }).collect();
            GameList { current, seen }
        }
        pub fn game_heard(name: &str, since: Option<i64>, music: bool, artist: &str, length: i64, now: i64) -> Option<GamePlaying> {
            let name = line(name);
            if name.is_empty() { return None; }
            let since = since.filter(|&time| (0..=7 * DAY).contains(&now.saturating_sub(time))).unwrap_or(now);
            let length = if music && (1..=3 * HOUR).contains(&length) { length } else { 0 };
            Some(GamePlaying { name, since, music, length, artist: if music { line(artist) } else { String::new() } })
        }
        pub fn game_same_song(song: GamePlaying, previous: GamePlaying) -> bool {
            song.music && continues(&song, &previous)
        }
        /// A change of audience also clears the old audience's last announcement.
        pub fn game_notice(
            found: Option<GamePlaying>, previous: Option<GamePlaying>, game_friends: bool, game_spaces: bool,
            music_friends: bool, music_spaces: bool, was_friends: bool, was_spaces: bool, told: Option<i64>, again: i64, now: i64,
        ) -> GameNotice {
            let same = match (&found, &previous) {
                (Some(new), Some(old)) => continues(new, old),
                (None, None) => true,
                _ => false,
            };
            let mut mine = if same { previous } else { found };
            let (friends, spaces) = match &mut mine {
                None => (false, false),
                Some(song) if song.music => {
                    if song.length > 3 * HOUR { song.length = 0; }
                    (music_friends, music_spaces)
                }
                _ => (game_friends, game_spaces),
            };
            let due = mine.is_some() && told.is_some_and(|at| now.saturating_sub(at) >= again);
            let say = due || !same || friends != was_friends || spaces != was_spaces;
            GameNotice {
                mine, friends, spaces, tell_friends: say && (friends || was_friends),
                tell_spaces: say && (spaces || was_spaces), told: if say { Some(now) } else { told },
            }
        }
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
