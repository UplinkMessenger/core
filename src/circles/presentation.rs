//! What a device may do with a displayed channel. An unrecognised channel is not
//! an invitation to infer a role from a different circle.
use super::{CircleRight, Rights, SpaceWriters};
use crate::{calls, wire};
use std::collections::HashSet;

wire! {
    pub struct CircleChannelView {
        pub blend: bool,
        pub rights: Option<u32>,
        pub slow: i64,
        pub read_only: bool,
        pub admins_only: bool,
        pub writers: SpaceWriters,
        pub guarded: bool,
    }
    pub struct CircleChannelRules {
        pub allowed: u32,
        pub slow: i64,
        pub read_only: bool,
        pub admins_only: bool,
        pub writers: SpaceWriters,
        pub guard_chat: bool,
        pub guard_call: bool,
    }
    pub struct CircleLoadState {
        pub reads: u32,
        pub loading: bool,
        pub notify: bool,
    }
    pub struct CircleMoveProgress {
        pub told: u32,
        pub total: u32,
        pub newly_told: Vec<String>,
        pub complete: bool,
    }
}

calls! {
    now {
        /// A space manager is exempt from slow mode. A blend has its own moderation.
        pub fn circle_channel_rules(view: CircleChannelView) -> CircleChannelRules {
            let rights = view.rights.map_or(Rights::ALL, Rights::of_bits);
            CircleChannelRules {
                allowed: rights.bits(),
                slow: if rights.has(CircleRight::Spaces) { 0 } else { view.slow },
                read_only: !view.blend && view.read_only,
                admins_only: !view.blend && view.admins_only,
                writers: if view.blend { SpaceWriters::Both } else { view.writers },
                guard_chat: !view.blend,
                guard_call: view.guarded,
            }
        }
        /// The wire order is shared by the role editor and the manifest.
        pub fn circle_right_list(bits: u32) -> Vec<CircleRight> {
            let rights = Rights::of_bits(bits);
            CircleRight::ALL.iter().copied().filter(|&r| rights.has(r)).collect()
        }
        pub fn circle_right_bits(rights: Vec<CircleRight>) -> u32 {
            Rights::of(&rights).bits()
        }
        pub fn circle_needs_signature(bits: u32) -> bool {
            Rights::of_bits(bits).signs()
        }
        pub fn circle_override_choice(allow: u32, deny: u32, right: CircleRight) -> Option<bool> {
            if Rights::of_bits(deny).has(right) { Some(false) }
            else { Rights::of_bits(allow).has(right).then_some(true) }
        }
        /// A list may arrive from more than one place. Only the first start and last finish repaint it.
        pub fn circle_list_load(empty: bool, starting: bool, reads: u32, begin: Option<bool>) -> CircleLoadState {
            let next = match begin {
                Some(true) if empty => reads.saturating_add(1),
                Some(false) => reads.saturating_sub(1),
                _ => reads,
            };
            CircleLoadState { reads: next, loading: empty && (starting || next > 0), notify: (next == 0) != (reads == 0) }
        }
        /// A finished turn names only its own circles. The total includes any reported by earlier turns.
        pub fn circle_move_progress(circles: Vec<&str>, done: Vec<&str>, answer: &str) -> CircleMoveProgress {
            let mut seen: HashSet<_> = done.into_iter().collect();
            let newly_told = answer.split(' ').filter(|seed| !seed.is_empty() && seen.insert(*seed)).map(str::to_owned).collect();
            let told = circles.iter().filter(|seed| seen.contains(**seed)).count();
            CircleMoveProgress { newly_told, told: told as u32, total: circles.len() as u32, complete: seen.len() >= circles.len() }
        }
        /// Preserve the order of asks in the account feed.
        pub fn circle_ask_rows(seed: &str, circles: Vec<&str>) -> Vec<u32> {
            circles.iter().enumerate().filter_map(|(i, &of)| (seed == of).then_some(i as u32)).collect()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::{Value, json};
    #[test]
    fn circle_adapter_matches_dart() {
        let old: Value = serde_json::from_str(include_str!("../../vectors/circle_adapter_dart.json")).unwrap();
        for row in old["space"].as_array().unwrap() {
            let b = |i: usize| row[i].as_bool().unwrap();
            let view = circle_channel_rules(CircleChannelView {
                blend: b(0),
                rights: Some(if b(1) { Rights::ALL.bits() } else { 0 }),
                slow: 10,
                writers: SpaceWriters::ALL[row[2].as_u64().unwrap() as usize],
                read_only: b(3),
                admins_only: true,
                guarded: false,
            });
            assert_eq!(json!([view.slow, view.read_only, view.admins_only, view.writers as u8]), json!(&row.as_array().unwrap()[4..]));
        }
        for row in old["override"].as_array().unwrap() {
            let rights = |i: usize| if row[i].as_bool().unwrap() { 1 } else { 0 };
            let choice = circle_override_choice(rights(0), rights(1), CircleRight::Circle);
            assert_eq!(
                row[2],
                match choice {
                    Some(false) => 0,
                    None => 1,
                    Some(true) => 2,
                }
            );
        }
        for row in old["loads"].as_array().unwrap() {
            let state = circle_list_load(row[0].as_bool().unwrap(), row[1].as_bool().unwrap(), row[2].as_u64().unwrap() as u32, None);
            assert_eq!(row[3], state.loading);
        }
        for row in old["move"].as_array().unwrap() {
            let step = circle_move_progress(vec!["near", "far"], vec![], row[0].as_str().unwrap());
            assert_eq!(json!(step.newly_told), row[1]);
        }
        for bits in 0..=Rights::ALL.bits() {
            assert_eq!(circle_right_bits(circle_right_list(bits)), bits);
            assert_eq!(circle_needs_signature(bits), bits & 7 != 0);
        }
        assert_eq!(circle_ask_rows("a", vec!["b", "a", "a"]), [1, 2]);
    }
}

#[cfg(test)]
mod carrier_tests {
    use super::super::room::Room;
    use serde_json::Value;

    #[test]
    fn circle_adapter_roster_is_delivered_once_after_each_join() {
        let old: Value = serde_json::from_str(include_str!("../../vectors/circle_adapter_dart.json")).unwrap();
        let mut room = Room::default();
        for row in old["route"].as_array().unwrap() {
            let answer = match row[0].as_str().unwrap() {
                "here" => {
                    if room.roster(true) {
                        "enter"
                    } else {
                        ""
                    }
                }
                "close" => {
                    if room.roster(false) {
                        "leave"
                    } else {
                        ""
                    }
                }
                "again" => {
                    room.roster_delivered = false;
                    ""
                }
                movement => movement,
            };
            assert_eq!(row[1], answer);
        }
    }
}
