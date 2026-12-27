//! Host lifecycle. Replies to asynchronous address or runner probes must still match the current settings.
use crate::json::Json;
use crate::relays::address::{canonical, is_ghost_relay, tidy};
use crate::text::units;
use crate::{calls, names, wire};

names! {
    pub enum HostingAction { Idle, Start, Pause, PauseLater, StopWatching, CheckAddress }
    pub enum HostMove { Wait, HandOver, SendSettings, TakeBack, CheckSettings }
}
wire! {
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

fn movement(s: HostPosition) -> HostMove {
    use HostMove::*;
    if s.home {
        if s.away {
            TakeBack
        } else if s.running && s.holding {
            CheckSettings
        } else {
            Wait
        }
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
        pub fn hosting_port(port:i64)->bool {(1024..=65535).contains(&port)}
        pub fn hosting_hub(typed:&str,default_via:&str,plain:bool)->Option<String>{
            let url=tidy(typed)?;
            if is_ghost_relay(&url)||(!url.is_empty() && !url.starts_with("wss://") && !(plain&&url.starts_with("ws://"))){return None}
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
