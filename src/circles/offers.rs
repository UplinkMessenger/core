//! Offering a local or paired relay. The host supplies its current handles and
//! observations after each await. Never revive a deliberately paused selection.
use super::relays::{CircleRelayState, room_hash};
use crate::files::hex;
use crate::hosting::{HostingLimits, hosting_budget};
use crate::relays::address::canonical;
use crate::talk::Channel;
use crate::{calls, names, wire};
use std::collections::{BTreeMap, BTreeSet};

names! {
    pub enum CircleSweep { Run, Wait, Finish }
    pub enum CircleSwitch { Begin, Prepared, Started, Applied }
    pub enum CircleOperation { Left, SignIn, Prepare, Load, Unavailable, Start, Failed, Choose, Finish }
    pub enum CircleHosting { Chosen, Waiting, Accepted, Declined }
}
wire! {
    pub struct CircleHost {
        pub enabled: bool,
        pub present: bool,
        pub signed_in: bool,
        pub current: bool,
        pub away: bool,
        pub on: bool,
        pub was_on: bool,
        pub empty: bool,
        pub failed: bool,
        pub circles_only: bool,
    }
    pub struct CircleOperationPlan {
        pub action: CircleOperation,
        pub stop: bool,
    }
    pub struct CircleHostedGrant<'a> {
        pub room: &'a str,
        pub relay: &'a str,
        pub address: &'a str,
        pub host: &'a str,
        pub said: &'a str,
    }
    pub struct CircleGrantList {
        pub grants: Vec<String>,
        pub keeper: bool,
    }
    pub struct CircleHostShare {
        pub room: String,
        pub disk: i64,
        pub chosen: bool,
    }
    pub struct CircleAlarm {
        pub delay: Option<i64>,
        pub remotes: bool,
    }
    pub struct CircleSweepPlan {
        pub action: CircleSweep,
        pub total: i64,
    }
    pub struct CircleRelayTiming {
        pub every: i64,
        pub delay: i64,
    }
}

calls! {
    now {
        pub fn circle_relay_timing() -> CircleRelayTiming {
            CircleRelayTiming { every: 10 * crate::time::MINUTE, delay: 2000 }
        }
        /// Local notifications never cancel a remote sweep, or defer a timer already started.
        pub fn circle_relay_alarm(waiting: Option<CircleAlarm>, remotes: bool) -> CircleAlarm {
            CircleAlarm {
                delay: waiting.is_none().then(|| circle_relay_timing().delay),
                remotes: remotes || waiting.is_some_and(|a| a.remotes),
            }
        }
        /// A request during a sweep joins its result. A burst schedules only one extra pass.
        /// The caller retains the plan beside the pending host handle until Finish.
        pub fn circle_relay_sweep(plan: Option<CircleSweepPlan>, posted: Option<i64>) -> CircleSweepPlan {
            use CircleSweep::*;
            let Some(plan) = plan else {return CircleSweepPlan {action: Run, total: 0}};
            let Some(count) = posted else {return CircleSweepPlan {action: Wait, ..plan}};
            CircleSweepPlan {
                action: if plan.action == Wait {Run} else {Finish},
                total: plan.total.saturating_add(count),
            }
        }
        pub fn circle_relay_stop(empty: bool, on: bool, circles_only: bool) -> bool {
            empty && on && circles_only
        }
        pub fn circle_relay_switch(stage: CircleSwitch, host: CircleHost) -> CircleOperationPlan {
            use CircleOperation::*;
            use CircleSwitch::*;
            let stop = circle_relay_stop(host.empty, host.on, host.circles_only);
            let (action, stop) = match stage {
                Begin if !host.present => (Left, false),
                Begin if !host.enabled => (Load, false),
                Begin if !host.signed_in => (SignIn, false),
                Begin => (Prepare, false),
                Prepared if !host.current => (Unavailable, false),
                Prepared if !host.away && ((!host.on && host.empty) || host.failed) => (Start, false),
                Started if host.failed => (Failed, !host.was_on),
                Started if !host.current => (Unavailable, stop),
                Prepared | Started => (Choose, false),
                Applied => (Finish, !host.enabled && stop),
            };
            CircleOperationPlan { action, stop }
        }
        /// The room of the circle, and the call, chat and file rooms of its banner and spaces.
        pub fn circle_relay_rooms(room: &str, channels: Vec<Channel>) -> Vec<String> {
            let mut rooms = vec![room_hash(room)];
            for channel in channels {
                rooms.push(room_hash(&channel.room()));
                rooms.push(room_hash(&channel.chat_room()));
                rooms.push(room_hash(&hex(&super::record::derived(&channel.seed, "files room")[..16])));
            }
            let mut seen = BTreeSet::new();
            rooms.retain(|r| seen.insert(r.clone()));
            rooms
        }
        pub fn circle_relay_hub(via: &str) -> Option<String> {
            canonical(via).filter(|v| v.ends_with("/hub"))
        }
        pub fn circle_host_state(state: Option<CircleRelayState>, ended: bool) -> CircleHosting {
            use CircleHosting::*;
            if ended {return Declined;}
            match state {
                Some(CircleRelayState::Offered) => Waiting,
                Some(CircleRelayState::Accepted) => Accepted,
                Some(CircleRelayState::Declined) => Declined,
                _ => Chosen,
            }
        }
        /// The public share follows all chosen circles. The first circle keeps any rounding remainder.
        pub fn circle_offer_shares(limits: HostingLimits, chosen: Vec<&str>, rooms: Vec<String>) -> Vec<CircleHostShare> {
            let saved: BTreeMap<_, _> = limits.shares.into_iter().map(|s| (s.room, s.weight)).collect();
            let keys = chosen.into_iter().chain(limits.public.then_some("public")).collect::<Vec<_>>();
            let weights = keys.iter().map(|key| saved.get(*key).copied().unwrap_or(1)).collect();
            let shares = keys.into_iter().zip(hosting_budget(limits.disk, weights).shares).collect::<BTreeMap<_,_>>();
            rooms.into_iter().map(|room| {
                let disk = shares.get(room.as_str()).copied();
                CircleHostShare {room, disk: disk.unwrap_or_default(), chosen: disk.is_some()}
            }).collect()
        }
        /// Only grants for this exact address and identity may go to the relay.
        pub fn circle_host_grants(chosen: Vec<&str>, live: Vec<CircleHostedGrant>, relay: &str, address: &str, me: &str, paid: bool) -> CircleGrantList {
            let chosen: BTreeSet<_> = chosen.into_iter().collect();
            let grants:Vec<String> = live.into_iter().filter(|g| chosen.contains(g.room) && g.relay==relay && g.address==address && (g.host.is_empty() || g.host==me))
                .map(|g|g.said.to_owned()).collect();
            CircleGrantList {keeper: paid && !grants.is_empty(), grants}
        }
    }
}
