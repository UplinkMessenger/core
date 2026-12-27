//! What to hold while the channels change, and when a call can start.
#![expect(clippy::too_many_arguments, reason = "space_join preserves the named checks in the existing invitation adapter")]
use crate::talk::Channel;
use crate::{calls, names, wire};
use std::collections::BTreeSet;

names! {
    pub enum SpaceDelivery { Ignore, Remote, Friend, Group }
}
wire! {
    pub struct SpaceJoin {
        pub kind: String,
        pub refused: Option<String>,
        pub duplicate: bool,
    }
    pub struct SpaceRoomState {
        pub space: Channel, pub web: Option<i64>,
        pub held: Option<Channel>, pub held_web: Option<i64>,
    }
    pub struct SpaceListen {
        pub update: Vec<u32>, pub hold: Vec<u32>, pub release: Vec<String>, pub look: Vec<u32>,
    }
    pub struct SpaceHearing {
        pub relink: bool, pub leave: bool, pub quiet: bool, pub no_video: bool, pub muted: Vec<String>,
    }
}

calls! {
    now {
        pub fn space_circles_changed(before: Vec<Channel>, after: Vec<Channel>) -> bool {
            fn mark(list: Vec<Channel>) -> String {
                let mut key = String::new();
                for c in list {
                    key.push_str(&c.seed);
                    key.push_str(c.kind.word());
                    key.push_str(&c.name);
                    key.push_str(if c.blend { "true" } else { "false" });
                }
                key
            }
            mark(before) != mark(after)
        }
        pub fn space_after_invite(channel: Channel, calls: bool) -> bool { channel.kind.has_voice() && calls }
        pub fn space_join(
            channel: Channel, room: &str, active: Option<&str>, joining: Option<&str>,
            available: bool, via: Option<&str>, connected: bool, allowed: bool, out: bool,
        ) -> SpaceJoin {
            let kind = match channel.group.as_deref() { Some("call") => "friend", Some(_) => "group", None => "space" };
            let duplicate = active == Some(room) || joining == Some(room);
            let refused = if duplicate { None }
                else if !available { Some("browser") }
                else if channel.group.as_deref().is_some_and(|g| g.starts_with("discord:")) && via != Some(room) { Some("discord_route") }
                else if !connected { Some("no_relay") }
                else if !channel.kind.has_voice() { Some("no_voice") }
                else if !allowed { Some("role") }
                else if channel.blend && out { Some("blend") }
                else { None };
            SpaceJoin { kind: kind.into(), refused: refused.map(str::to_owned), duplicate }
        }
        pub fn space_delivery(tag: Option<&str>, calls: bool, group: bool, member: bool) -> SpaceDelivery {
            match tag {
                Some("rcs" | "rcc" | "rcq") => SpaceDelivery::Remote,
                Some("channel") => SpaceDelivery::Friend,
                Some("call" | "cancel" | "decline" | "answered") if calls => SpaceDelivery::Friend,
                Some("ring") if calls && group && member => SpaceDelivery::Group,
                _ => SpaceDelivery::Ignore,
            }
        }
        pub fn space_hearing(
            members: Vec<String>, silenced: Vec<String>, blocked: Vec<String>, room: bool, put_out: bool,
            heard: bool, video: bool,
        ) -> SpaceHearing {
            let mut excluded: BTreeSet<_> = silenced.into_iter().collect();
            if room { excluded.extend(blocked); }
            let muted = members.into_iter().filter(|id| excluded.contains(id.as_str())).collect();
            SpaceHearing { relink: !room, leave: room && put_out, quiet: !heard, no_video: !video, muted }
        }
        pub fn space_follow(rooms: Vec<SpaceRoomState>, listening: Vec<String>) -> SpaceListen {
            let mut watch = SpaceListen { update: vec![], hold: vec![], release: vec![], look: vec![] };
            let was: BTreeSet<_> = listening.iter().map(String::as_str).collect();
            let mut wanted = BTreeSet::new();
            for (index, room) in rooms.iter().enumerate() {
                let c = &room.space;
                if c.kind.has_voice() { watch.look.push(index as u32); }
                if c.group.is_some() { continue; }
                wanted.insert(c.seed.as_str());
                if !was.contains(c.seed.as_str()) { watch.hold.push(index as u32); }
                if room.held.as_ref().is_some_and(|old| {
                    old.kind != c.kind || old.name != c.name || old.blend != c.blend || old.owner != c.owner || room.held_web != room.web
                }) {
                    watch.update.push(index as u32);
                }
            }
            watch.release = listening.into_iter().filter(|seed| !wanted.contains(seed.as_str())).collect();
            watch
        }
        pub fn space_look_changed(previous: i64, signed_in: i64, nonempty: bool, occupied: bool) -> bool {
            previous != signed_in || nonempty || occupied
        }
        pub fn space_mark_forward(held: bool, previous: i64, at: i64) -> bool { held && at > previous }
        pub fn space_offer_new(seed: &str, own: Vec<&str>, circled: Vec<&str>, gone: Vec<&str>) -> bool {
            !own.contains(&seed) && !circled.contains(&seed) && !gone.contains(&seed)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::circles::SpaceKind;

    #[test]
    fn join_order_and_membership() {
        let answers = ["no_relay", "no_voice", "no_voice"];
        for (i, kind) in [SpaceKind::Open, SpaceKind::Text, SpaceKind::Files].into_iter().enumerate() {
            let channel = Channel { kind, group: None, ..Channel::of_group("id","old") };
            let join = space_join(channel, "room", None, None, true, None, i > 0, true, false);
            assert_eq!(join.refused.as_deref(), Some(answers[i]));
        }
        let channel = Channel::of_group("discord:room", "Discord");
        assert_eq!(space_join(channel.clone(), "room", None, None, true, None, true, true, false).refused.as_deref(), Some("discord_route"));
        assert!(space_join(channel, "room", None, Some("room"), false, None, false, false, false).duplicate);
        assert_eq!(space_delivery(Some("ring"), true, true, false), SpaceDelivery::Ignore);
        assert_eq!(space_delivery(Some("ring"), true, true, true), SpaceDelivery::Group);
        assert_eq!(space_delivery(Some("rcs"), false, false, false), SpaceDelivery::Remote);
        let hearing = space_hearing(vec!["a".into(), "b".into()], vec!["a".into()], vec!["b".into()], true, false, true, false);
        assert_eq!(hearing.muted, vec!["a","b"]);
        assert!(hearing.no_video && !hearing.quiet);
    }

    #[test]
    fn listen_once_and_let_go() {
        let group = Channel::of_group("id", "Group");
        let one = Channel { group: None, ..Channel::of_group("one", "Room") };
        let two = Channel { group: None, kind: SpaceKind::Text, ..Channel::of_group("two", "Chat") };
        let room = |space| SpaceRoomState { space, web: None, held: None, held_web: None };
        let plan = space_follow(
            vec![room(group), SpaceRoomState { held: Some(one.clone()), web: Some(1), ..room(one.clone()) }, room(two)],
            vec![one.seed, "gone".into()],
        );
        assert_eq!(plan.look, vec![0, 1]);
        assert_eq!(plan.update, vec![1]);
        assert_eq!(plan.release, vec!["gone"]);
        assert_eq!(plan.hold, vec![2]);
    }
}
