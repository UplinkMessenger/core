//! Control traffic beside a call's music. The host holds platform handles, which are asynchronous.
#![expect(clippy::too_many_arguments, reason = "music_control and music_listen preserve the named audio and device readings of the player interface")]
use super::music::State;
use crate::crypto::random;
use crate::files::hex;
use crate::json::Json;
use crate::text::units;
use crate::{calls, json, names, wire};

const SECOND: i64 = 1_000_000; // microseconds, like DateTime.difference
const WINDOW: i64 = 10 * SECOND;
const ASKS: usize = 12;
const LISTENERS: u32 = 60;
const SILENT: u32 = 10;

names! {
    pub enum MusicTask { Ignore, Tell, Stop, Forget, State, Ask, Offer, Answer, Listen, Candidate, Quality }
}
wire! {
    pub struct MusicLimits {
        pub level: i64, pub beat: i64, pub poll: i64, pub way: i64,
        pub timeout: i64, pub silent: u32, pub asks: u32,
    }
    pub struct MusicControl {
        pub task: MusicTask, pub ask_times: Option<Vec<i64>>, pub replace: bool,
        pub state: Option<State>, pub mark: Option<String>, pub description: Option<String>,
        pub candidate: Option<String>, pub relay: bool, pub lossless: bool, pub slow: bool,
        pub why: Option<String>,
    }
    pub struct MusicLinkPlan {
        pub mark: String, pub relay: bool, pub wants: bool, pub can: bool, pub channel: bool,
    }
    pub struct MusicCheck {
        pub silent: u32, pub trouble: String,
    }
    pub struct MusicEarPlan {
        pub wants: bool, pub drop_link: bool, pub ask: bool, pub check: bool, pub volume: f64,
    }
    pub struct MusicPlayRequest {
        pub packet: String, pub wait: u32, pub lossless: Option<u32>,
    }
    pub struct MusicMembers {
        pub stop: bool, pub forget: bool, pub tell: Vec<String>, pub drop_links: Vec<String>,
    }
}

impl MusicControl {
    fn empty() -> Self {
        Self {
            task: MusicTask::Ignore, ask_times: None, replace: false, state: None,
            mark: None, description: None, candidate: None, relay: false, lossless: false,
            slow: false, why: None,
        }
    }
    fn allow(&mut self, mut times: Vec<i64>, now: i64) -> bool {
        times.retain(|at| now.saturating_sub(*at) < WINDOW);
        let yes = times.len() < ASKS;
        if yes { times.push(now); }
        self.ask_times = Some(times);
        yes
    }
}

fn candidate(m: &Json) -> Option<String> {
    let c = m.get("c")?;
    let line = c.get_str("candidate").filter(|s| units::length(s) <= 800)?;
    let mid = c.get_str("sdpMid").filter(|s| units::length(s) < 40).unwrap_or("");
    let at = c.get("sdpMLineIndex").and_then(Json::int).filter(|i| (0..8).contains(i)).unwrap_or(0);
    Some(json!({"candidate":line,"sdpMid":mid,"sdpMLineIndex":at}).to_string())
}

fn clear(word: &str) -> &str {
    if matches!(word, "closed" | "denied" | "failed") { "" } else { word }
}

pub(super) fn music_bar(enabled: bool, output: &str, headphones: bool, rate: i64) -> Option<String> {
    if !enabled { return Some("off".into()); }
    match output {
        "none" => Some("sink".into()),
        "callHeadset" | "speakers" => Some(output.into()),
        "unknown" if !headphones => Some("unknown".into()),
        _ if (1..44100).contains(&rate) => Some("callHeadset".into()),
        _ => None,
    }
}

pub(super) fn music_ask(dj: &str, tries: u32, player: bool, take: bool) -> MusicPlayRequest {
    let lossless = player.then_some(u32::from(take));
    let packet = json!({"k":"ask","to":dj,"n":i64::from(tries)}).and("ll", lossless.map(i64::from)).to_string();
    MusicPlayRequest { packet, wait: [4, 8, 16, 30][tries.min(3) as usize], lossless }
}

calls! {
    now {
        pub fn music_limits() -> MusicLimits {
            MusicLimits { level: 200, beat: 5000, poll: 1000, way: 2000, timeout: 4000, silent: SILENT, asks: ASKS as u32 }
        }
        /// An addressed state announcement is useful to all listeners, unlike a link negotiation.
        pub fn music_control(
            packet: &str, me: &str, from: &str, dj: Option<&str>, mine: bool, since: Option<i64>,
            speaker: bool, now: i64, mark: Option<&str>, times: Vec<i64>,
        ) -> MusicControl {
            let mut action = MusicControl::empty();
            let Some(m) = Json::read(packet) else { return action };
            let to_me = m.get_str("to") == Some(me);
            let theirs = dj == Some(from) && !mine;
            let matching = mark.is_some() && mark == m.get_str("l");
            let recent = since.is_some_and(|at| now.saturating_sub(at) < WINDOW);
            let earlier = |other: &str| from.encode_utf16().cmp(other.encode_utf16()).is_lt();
            let description = || m.get_text("sdp").filter(|s| units::length(s) <= 24000);
            match m.get_str("k") {
                Some("state") if !speaker => {
                    if theirs { action.task = MusicTask::Forget; }
                }
                Some("state") if mine => {
                    if recent && earlier(me) { action.task = MusicTask::Stop; }
                }
                Some("state") => {
                    if let Some(had) = dj.filter(|who| *who != from) {
                        if !recent || !earlier(had) { return action; }
                        action.replace = true;
                    }
                    action.state = State::read(&m, now / 1000);
                    action.task = MusicTask::State;
                }
                Some("stop") if theirs => action.task = MusicTask::Forget,
                Some("hi") if mine => {
                    if action.allow(times, now) { action.task = MusicTask::Tell; }
                }
                Some("do") if mine && to_me && speaker => {
                    if action.allow(times, now) { action.task = MusicTask::Ask; }
                }
                Some("ask") if mine && to_me => action.task = MusicTask::Offer,
                Some("ans") if mine && to_me && matching => {
                    if let Some(sdp) = description() {
                        action.task = MusicTask::Answer;
                        action.description = Some(sdp);
                        action.mark = mark.map(str::to_owned);
                    }
                }
                Some("offer") if theirs && to_me => {
                    if let (Some(link), Some(sdp)) = (m.get_text("l").filter(|s| units::length(s) <= 40), description()) {
                        action.task = MusicTask::Listen;
                        action.mark = Some(link);
                        action.relay = m.get("r").is_some_and(Json::is_one);
                        action.lossless = sdp.contains("m=application");
                        action.description = Some(sdp);
                    }
                }
                Some("ice") if to_me && matching && (mine || theirs) => {
                    if let Some(c) = candidate(&m) {
                        action.task = MusicTask::Candidate;
                        action.candidate = Some(c);
                    }
                }
                Some("ll") if to_me && matching && mine => {
                    if action.allow(times, now) {
                        action.task = MusicTask::Quality;
                        action.lossless = m.get("w").is_some_and(Json::is_one);
                        action.slow = m.get("s").is_some_and(Json::is_one);
                    }
                }
                Some("ll") if to_me && matching && theirs => {
                    action.task = MusicTask::Quality;
                    action.why = m.get_text("w");
                }
                _ => {}
            }
            action
        }
        pub fn music_link_plan(
            packet: &str, previous: Option<i64>, now: i64, linked: bool, count: u32, relay: bool, direct: bool,
        ) -> Option<MusicLinkPlan> {
            if previous.is_some_and(|at| now.saturating_sub(at) < 2 * SECOND) || !linked && count >= LISTENERS { return None; }
            let ask = Json::read(packet)?;
            let tries = ask.get("n").and_then(Json::int);
            let lossless = ask.get("ll").and_then(Json::real);
            let wants = lossless == Some(1.0);
            let can = wants || lossless == Some(0.0);
            let relay = !direct || relay && tries.is_none_or(|n| (n % 2 != 0) == wants);
            Some(MusicLinkPlan { mark: hex(&random::<8>()), relay, wants, can, channel: can && !relay })
        }
        pub fn music_check(silent: u32, trouble: &str, playing: bool, heard: bool, level: f64) -> MusicCheck {
            let silent = if playing && heard && level < 0.0005 { silent.saturating_add(1) } else { 0 };
            let trouble = if silent >= SILENT { "silent" }
                else if trouble == "silent" && silent == 0 { "" } else { trouble };
            MusicCheck { silent, trouble: trouble.into() }
        }
        pub fn music_clear(trouble: &str) -> String { clear(trouble).into() }
        pub fn music_refusal(system: bool, installed: bool, running: bool) -> Option<String> {
            if !system { Some("system".into()) } else if running { None }
            else if !installed { Some("absent".into()) } else { Some("closed".into()) }
        }
        pub fn music_members(
            here: Vec<String>, known: Vec<String>, links: Vec<String>, mine: bool,
            dj: Option<&str>, on: bool, allowed: bool,
        ) -> MusicMembers {
            let stop = mine && (!on || !allowed);
            let forget = !mine && dj.is_some_and(|id| !on || !allowed || !here.iter().any(|s| s == id));
            let (mut tell, mut drop_links) = (vec![], vec![]);
            if mine && !stop {
                drop_links = links.into_iter().filter(|id| !here.contains(id)).collect();
                tell = here.into_iter().filter(|id| !known.contains(id)).collect();
            }
            MusicMembers { stop, forget, tell, drop_links }
        }
        pub fn music_level(value: f64) -> f64 {
            if value < 0.01 { 0.0 } else { (value * 0.5).min(1.0) }
        }
        pub fn music_volume(value: &str) -> i64 {
            let text = units::trim(value);
            let unsigned = text.strip_prefix('-').or_else(|| text.strip_prefix('+')).unwrap_or(text);
            let value = if let Some(number) = unsigned.strip_prefix("0x").or_else(|| unsigned.strip_prefix("0X")) {
                u64::from_str_radix(number, 16).ok().map(|it| if text.starts_with('-') { it.wrapping_neg() as i64 } else { it as i64 })
            } else { text.parse::<i64>().ok() };
            value.unwrap_or(60).clamp(0, 100)
        }
        pub fn music_listen(
            in_call: bool, mine: bool, dj: bool, song: bool, volume: i64, on: bool,
            ear: bool, pending: bool, player: bool, output_known: bool, output: i64,
        ) -> MusicEarPlan {
            let drop_link = mine || !dj || volume == 0 || !on;
            let wants = in_call && song && !drop_link;
            let begin = wants && !ear && !pending;
            let check = begin && player && !output_known;
            MusicEarPlan { wants, drop_link: ear && drop_link, ask: begin && !check, check, volume: (volume as f64 / 100.0 * output as f64) / 100.0 }
        }
        pub fn music_say(
            forced: bool, changed: bool, previous: Option<i64>, position: i64, now: i64, playing: bool, fresh: i64,
        ) -> bool {
            let due = previous.map_or(0, |at| position.saturating_add(if playing { now.saturating_sub(at) } else { 0 }));
            forced || changed || fresh.abs_diff(due) > 3 * SECOND as u64
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn previous_player_answers() {
        let tape = Json::read(include_str!("../../vectors/music_policy_v1.json")).unwrap();
        let rows = |key| tape.get(key).unwrap().list().unwrap();
        assert_eq!(
            rows("refused"),
            [(false, true, true), (true, false, false), (true, true, false)]
                .into_iter().map(|(s, i, r)| Json::from(music_refusal(s, i, r))).collect::<Vec<_>>(),
        );
        for row in rows("volume") {
            let v = row.list().unwrap();
            assert_eq!(music_volume(&v[0].to_string()), v[1].int().unwrap());
        }
        let mut times = vec![];
        for row in rows("asks") {
            let v = row.list().unwrap();
            let mut count = 0;
            for _ in 0..14 {
                let answer = music_control(r#"{"k":"hi"}"#, "anna", "sam", Some("anna"), true, Some(0), true, v[0].int().unwrap()*1000, None, times);
                times = answer.ask_times.unwrap();
                if answer.task == MusicTask::Tell { count += 1; }
            }
            assert_eq!(count, v[1].int().unwrap());
        }
        let mut previous = None;
        for row in rows("offers") {
            let v = row.list().unwrap();
            let now = v[0].int().unwrap() * 1000;
            let packet = json!({"n": v[1].clone(), "ll": v[2].clone()});
            let mut lines = vec![];
            if let Some(plan) = music_link_plan(&packet.to_string(), previous, now, true, 1, true, true) {
                previous = Some(now);
                let mut line = String::from("offer sam");
                if plan.relay { line.push_str(" by the relay"); }
                if plan.channel { line.push_str(" with a channel"); }
                lines.push(line);
            }
            assert_eq!(Json::from(lines), v[3]);
        }
        let mut check = MusicCheck { silent: 0, trouble: String::new() };
        for (i, word) in rows("silence").iter().enumerate() {
            check = music_check(check.silent, &check.trouble, true, true, if i < 11 {0.0} else {0.0005});
            assert_eq!(word.str(), Some(check.trouble.as_str()));
        }
    }

    #[test]
    fn recipient_mark_and_limits() {
        let hear = |packet| music_control(packet,"anna","sam",Some("sam"),false,Some(0),true,10,Some("link"),vec![]);
        assert_eq!(hear(r#"{"k":"offer","to":"other","l":"link","sdp":"a"}"#).task, MusicTask::Ignore);
        assert_eq!(hear(r#"{"k":"ice","to":"anna","l":"old","c":{"candidate":"a"}}"#).task, MusicTask::Ignore);
        let c = hear(r#"{"k":"ice","to":"anna","l":"link","c":{"candidate":"a","sdpMLineIndex":8}}"#);
        assert_eq!(c.task, MusicTask::Candidate);
        assert_eq!(c.candidate.as_deref(), Some(r#"{"candidate":"a","sdpMid":"","sdpMLineIndex":0}"#));
        for (i, wait) in [4, 8, 16, 30, 30].into_iter().enumerate() {
            let ask = music_ask("sam", i as u32, false, true);
            assert_eq!(ask.wait, wait);
            assert_eq!(Json::read(&ask.packet).unwrap().get("ll"), None);
        }
        let as_dj = |from, now| music_control(r#"{"k":"state"}"#, "b", from, Some("b"), true, Some(0), true, now,None,vec![]).task;
        assert_eq!(as_dj("a", WINDOW - 1), MusicTask::Stop);
        assert_eq!(as_dj("a", WINDOW), MusicTask::Ignore);
        assert_eq!(as_dj("c", WINDOW - 1), MusicTask::Ignore);
        assert!(music_link_plan("{}", None, 0, false, LISTENERS, false, true).is_none());
        assert!(music_link_plan("{}", None, 0, true, LISTENERS, false, false).unwrap().relay);
    }
}
