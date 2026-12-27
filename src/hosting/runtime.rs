//! Host lifecycle. Replies to asynchronous address or runner probes must still match the current settings.
use crate::json::Json;
use crate::relays::address::{canonical, is_ghost_relay, tidy};
use crate::text::units;
use crate::{calls, names, wire};

names! {
    pub enum HostingAction { Idle, Start, Pause, PauseLater, StopWatching, CheckAddress }
    pub enum HostMove { Wait, HandOver, SendSettings, TakeBack, CheckSettings, Start }
    pub enum HostChannel { Idle, Open, Close, CheckNode }
}
wire! {
    /// Milliseconds. The host owns each clock and reports when it fires.
    pub struct HostTimings {
        pub handover:i64,
        pub away:i64,
        pub look:i64,
        pub addresses:i64,
        pub door:i64,
        pub dial:i64,
        pub hop:i64,
        pub recheck:i64,
        pub write:i64,
    }
    /// Bounds for the device relay, including its federation and local door.
    pub struct HostDefaults {
        pub port:i64,
        pub connections:i64,
        pub held:i64,
        pub history:i64,
        pub wire_most:i64,
        pub wire_each:i64,
        pub signs:i64,
        pub new_signs:i64,
        pub homes_own:i64,
        pub homes_others:i64,
        pub door_most:i64,
        pub door_each:i64,
        pub door_through:i64,
        pub via_queue:i64,
        pub links:i64,
        pub peers:i64,
        pub addresses:i64,
    }
    pub struct HostObservation {
        pub configured:bool,
        pub phone:bool,
        pub wifi_only:bool,
        pub on:bool,
        pub background:bool,
        pub running:bool,
        pub away:bool,
        pub online:Option<bool>,
    }
    pub struct HostPosition {
        pub home:bool,
        pub running:bool,
        pub starting:bool,
        pub away:bool,
        pub holding:bool,
        pub used:bool,
        pub at:i64,
        pub sent:String,
    }
    pub struct HostCounters {
        pub month:String,
        pub capped:bool,
        pub low:bool,
    }
}

pub(super) const TIMINGS: HostTimings = HostTimings {
    handover: 15_000,
    away: 60_000,
    look: 2_000,
    addresses: 30_000,
    door: 5_000,
    dial: 10_000,
    hop: 5_000,
    recheck: 5_000,
    write: 30_000,
};

pub(super) const DEFAULTS: HostDefaults = HostDefaults {
    port: 7787,
    connections: 200,
    held: 24 << 20,
    history: 8 << 20,
    wire_most: 16 << 20,
    wire_each: 4 << 20,
    signs: 2000,
    new_signs: 200,
    homes_own: 1000,
    homes_others: 1000,
    door_most: 64,
    door_each: 8,
    door_through: 3,
    via_queue: 8 << 20,
    links: 4,
    peers: 16,
    addresses: 4,
};

fn network(s: HostObservation) -> HostingAction {
    use HostingAction::*;
    if !s.on || !s.configured || !(s.wifi_only || s.phone) {
        return StopWatching;
    }
    match s.online {
        None => CheckAddress,
        Some(_) if s.background => Idle,
        Some(false) if s.running => Pause,
        Some(true) if s.away && !s.running => Start,
        _ => Idle,
    }
}

fn resumed(enabled: bool, running: bool, holding: bool) -> HostMove {
    if enabled && !running {
        HostMove::Start
    } else if running && holding {
        HostMove::CheckSettings
    } else {
        HostMove::Wait
    }
}

fn movement(s: HostPosition) -> HostMove {
    use HostMove::*;
    if s.home {
        if s.away { TakeBack } else { resumed(false, s.running, s.holding) }
    } else if s.running {
        HandOver
    } else if !s.starting && s.at != 0 && s.used && s.sent != s.at.to_string() {
        SendSettings
    } else {
        Wait
    }
}

fn events(before: HostCounters, after: HostCounters) -> Vec<String> {
    let mut out = Vec::new();
    if after.capped && !before.capped {
        out.push("capReached".into())
    }
    if !before.month.is_empty() && before.month != after.month {
        out.push("monthStarted".into())
    }
    if before.low != after.low {
        out.push(if after.low { "diskLow" } else { "diskOk" }.into())
    }
    out
}

fn remembered(raw: &str, nonce: &str, now: i64) -> Option<String> {
    let mut seen = Json::read(raw).unwrap_or_default().into_map();
    if seen.get(nonce).is_some() {
        return None;
    }
    seen.0.retain(|(_, at)| at.int().is_some_and(|t| t.abs_diff(now) <= 600_000));
    if seen.0.len() >= 4096 {
        seen.0.drain(..seen.0.len() - 4095);
    }
    seen.set(nonce, now);
    Some(Json::from(seen).to_string())
}

calls! {
    now {
        pub fn hosting_timings()->HostTimings {TIMINGS}
        pub fn hosting_defaults()->HostDefaults {DEFAULTS}
        pub fn hosting_moved_keys()->Vec<String>{
            ["relay_host_lan","relay_host_port","relay_host_via","relay_host_helpers","relay_host_id"].into_iter().map(String::from).collect()
        }
        /// A failed start can recover automatically from an incoming transfer only on a shared seat.
        pub fn hosting_retry_after(seat:bool,pass_unavailable:bool)->Option<i64>{
            (seat && pass_unavailable).then_some(TIMINGS.look)
        }
        /// Re-sample the hub and lock after notifying listeners that the relay has moved back.
        pub fn hosting_resumed(enabled:bool,running:bool,holding:bool)->HostMove {resumed(enabled,running,holding)}
        /// Opening the channel can synchronously change the node. Ask again after opening it.
        pub fn hosting_channel(wanted:bool,open:bool,on:bool,upping:bool)->HostChannel {
            use HostChannel::*;
            match (wanted,open) {
                (true,false)=>Open,
                (false,true)=>Close,
                (true,true) if on && !upping=>CheckNode,
                _=>Idle,
            }
        }
        pub fn hosting_can_forward(open:bool,running:bool,on:bool,helpers_only:bool,direct_when_down:bool)->bool {
            open && running && on && !helpers_only && direct_when_down
        }
        pub fn hosting_port_taken(error:Option<i64>)->bool {matches!(error, Some(48|98|10048))}
        pub fn hosting_port(port:i64)->bool {(1024..=65535).contains(&port)}
        pub fn hosting_hub(typed:&str,default_via:&str,plain:bool)->Option<String>{
            let url=tidy(typed)?;
            let allowed = url.is_empty() || url.starts_with("wss://") || plain && url.starts_with("ws://");
            if is_ghost_relay(&url) || !allowed { return None; }
            Some(if url==default_via{String::new()}else{url})
        }
        pub fn hosting_saved_hub(text:&str,default_via:&str)->String{
            canonical(text).filter(|s|s.ends_with("/hub")).unwrap_or_else(||default_via.to_owned())
        }
        pub fn hosting_actions(before:HostCounters,after:HostCounters)->Vec<String>{events(before,after)}
        pub fn hosting_move(state:HostPosition)->HostMove{movement(state)}
        pub fn hosting_network(state:HostObservation)->HostingAction{network(state)}
        pub fn hosting_background(away:bool,running:bool,starting:bool,on:bool)->HostingAction{
            use HostingAction::*;
            if away && (running||starting){PauseLater}else if !away && on && !running{Start}else{Idle}
        }
        pub fn hosting_seen(raw:&str,nonce:&str,now:i64)->Option<String>{remembered(raw,nonce,now)}
        pub fn hosting_device_name(name:&str)->String{units::start(units::trim(name),60)}
        pub fn hosting_known(raw:&str)->Vec<String>{super::kept::chosen(raw).into_iter().filter(|s|units::length(s)==64).collect()}
        pub fn hosting_select(raw:&str,room:&str,on:bool)->Option<String>{
            let mut all=super::kept::chosen(raw);
            all.retain(|s|units::length(s)==64);
            if all.iter().any(|s|s==room)==on{return None}
            if on {all.push(room.to_owned());}else{all.retain(|s|s!=room);}
            all.sort_by(|a,b|units::order(a,b));
            Some(Json::List(all.into_iter().map(Json::from).collect()).to_string())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn network_replies_do_not_restart_an_app_in_background() {
        let make = |bg, on| HostObservation {
            configured: true,
            phone: true,
            wifi_only: false,
            on,
            background: bg,
            running: false,
            away: true,
            online: Some(true),
        };
        assert!(matches!(network(make(true, true)), HostingAction::Idle));
        assert!(matches!(network(make(false, false)), HostingAction::StopWatching));
        assert!(matches!(network(make(false, true)), HostingAction::Start));
    }
    #[test]
    fn a_move_is_given_only_once_even_when_the_receiver_is_stopped() {
        let make = |sent: &str| HostPosition {
            home: false,
            running: false,
            starting: false,
            away: true,
            holding: false,
            used: true,
            at: 10,
            sent: sent.into(),
        };
        assert!(matches!(movement(make("9")), HostMove::SendSettings));
        assert!(matches!(movement(make("10")), HostMove::Wait));
    }
    #[test]
    fn repeat_requests_do_not_spend_another_try() {
        let kept = remembered("{}", "A", 20).unwrap();
        assert!(remembered(&kept, "A", 20).is_none());
        let kept = remembered(&kept, "B", 600_021).unwrap();
        assert_eq!(kept, r#"{"B":600021}"#);
    }
}
