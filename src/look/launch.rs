//! Desktop startup and the link's transitions. Rendering and platform handles
//! are host-owned. A failed startup still permits the next reconnection.
use crate::json::Json;
use crate::linked::word;
use crate::{calls, names, wire};
use std::collections::BTreeMap;

names! {
    pub enum DeskLocalService { People, PhoneAccount, PairedSpaces, OwnFriends, PhoneFriends, Handover, Wake }
    pub enum DeskDestination { Wizard, Wait, Offer, Paired, Restart, Removed, Added, Welcome, Alone }
}

wire! {
    /// Services and presentation settings at startup.
    pub struct DeskLaunch<'a> {
        pub alone: bool,
        pub own: bool,
        pub phone: bool,
        pub initial: &'a str,
        pub mac: bool,
        pub ios: bool,
        pub splash: bool,
        pub motion: &'a str,
        pub username: &'a str,
    }
    /// Current pairing and account status when choosing the home screen.
    pub struct DeskHomeState<'a> {
        pub phase: Option<&'a str>,
        pub phone: bool,
        pub standalone: bool,
        pub paired: bool,
        pub own: bool,
        pub signed_in: bool,
        pub offered: Option<bool>,
        pub ended: bool,
        pub texts: bool,
        pub named: bool,
    }
    pub struct DeskSchedule {
        pub services:Vec<DeskLocalService>,
        pub first:bool,
        pub pace:bool,
        pub spacing:u32,
        pub games:u32,
        pub folders:u32,
        pub packs:u32,
    }
    pub struct DeskHomeChoice {
        pub destination:DeskDestination,
        pub dismiss:bool,
        pub restart_ms:u32,
    }
    pub struct DeskInboxLink {
        pub online:bool,
        pub starting:bool,
        pub pull:bool,
    }
    pub struct DeskRemoved {
        pub id:String,
        pub at:i64,
    }
    pub struct DeskRoster {
        pub same:bool,
        pub buddies:Option<String>,
        pub gone:Vec<DeskRemoved>,
        pub stamp:Option<String>,
    }
    pub struct DeskPhoneCopy {
        pub same:bool,
        pub account:bool,
        pub lists:Option<String>,
        pub key:String,
        pub valid:bool,
        pub address:bool,
    }
}

calls! {
    now {
        pub fn desk_discovery(enabled:Option<bool>, preference:Option<&str>, mac:bool, ios:bool) -> bool {
            enabled.unwrap_or(preference!=Some("off") && (mac || ios))
        }
        pub fn desk_review_allowed(review:bool, mac:bool, adopted:bool, vault:bool, default_dir:bool) -> bool {
            review && mac && !adopted && !vault && default_dir
        }
        pub fn desk_schedule(launch: DeskLaunch<'_>) -> DeskSchedule {
            use DeskLocalService::*;
            let DeskLaunch { alone, own, phone, initial, mac, ios, splash, motion, username } = launch;
            let mut services=vec![];
            if alone {
                services.push(People);
                if phone {services.push(PhoneAccount)}
            } else {
                services.extend([PairedSpaces, if own {OwnFriends} else {PhoneFriends},Handover]);
            }
            if alone || own {services.push(Wake)}
            let first=!initial.is_empty();
            let pace=mac && !first && splash && motion!="off" && !(alone && username.is_empty());
            DeskSchedule {services,first,pace,spacing:if ios {0} else if pace {500} else {300},games:if pace {6} else {1},folders:3,packs:5}
        }
        pub fn desk_destination(state: DeskHomeState<'_>) -> DeskHomeChoice {
            use DeskDestination::*;
            let DeskHomeState { phase, phone, standalone, paired, own, signed_in, offered, ended, texts, named } = state;
            let dismiss=phase==Some("done");
            let linked=phone && (phase.is_none() || dismiss);
            let destination=if !standalone {
                if !linked {Wizard}
                else if paired && own && !signed_in && offered!=Some(true) {if offered.is_none() {Wait} else {Offer}}
                else {Paired}
            } else if ended {Restart}
            else if texts && !phone && phase.is_none() {Removed}
            else if linked && !texts {Added}
            else if !named {Welcome}
            else {Alone};
            DeskHomeChoice {destination,dismiss,restart_ms:900}
        }
        /// The initial pull covers every reconnect while the adapters start.
        pub fn desk_inbox_link(prior:Option<DeskInboxLink>, online:bool, started:Option<bool>) -> DeskInboxLink {
            let starting=started.is_none() && prior.as_ref().is_none_or(|v|v.starting);
            let pull=started.unwrap_or_else(||!starting && online && prior.is_some_and(|v|!v.online));
            DeskInboxLink{online,starting,pull}
        }
        pub fn desk_handover_ready(scalar:&str) -> bool {
            scalar.encode_utf16().count()==64
        }
        pub fn desk_handover_poll() -> u32 {60}
        pub fn desk_handover_changed(thread:i64, supported:bool, available:bool) -> bool {
            thread == -1 && supported != available
        }
        /// A check only accepts a numeric 1. Old phones may encode removals as nested JSON.
        pub fn desk_roster(reply:&str, local:Vec<DeskRemoved>) -> DeskRoster {
            let response=Json::read(reply).unwrap_or_default();
            let mut gone:BTreeMap<_,_>=local.into_iter().map(|v|(v.id,v.at)).collect();
            let removed=response.get("gone");
            let nested=removed.and_then(Json::str).and_then(Json::read);
            for (id,when) in nested.as_ref().or(removed).map(Json::members).unwrap_or_default() {
                if let Some(at)=when.int() {
                    let value=gone.entry(id.clone()).or_insert(at);
                    *value=(*value).max(at);
                }
            }
            let buddies=word(response.get("buddies"));
            DeskRoster{
                same:response.get("same").is_some_and(Json::is_one),
                buddies:(!buddies.is_empty()).then_some(buddies),
                gone:gone.into_iter().map(|(id,at)|DeskRemoved{id,at}).collect(),stamp:response.get_text("stamp"),
            }
        }
        pub fn desk_phone_copy(reply:&str, mine:Option<&str>, signed_in:bool) -> DeskPhoneCopy {
            let response=Json::read(reply).unwrap_or_default();
            let account=response.get("account").filter(|a|a.map().is_some());
            let same=mine.is_some() && response.get("me").and_then(|v|v.get_str("id"))==mine;
            let lists=account.filter(|_|!signed_in).and_then(|v|v.get_text("l"));
            let key=word(account.and_then(|v|v.get("m")));
            let address=!word(account.and_then(|v|v.get("a"))).is_empty();
            DeskPhoneCopy{same,account:account.is_some(),lists,valid:desk_handover_ready(&key),key,address}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn people_and_optional_services_keep_the_recorded_launch_order() {
        use DeskLocalService::*;
        let mac = DeskLaunch {
            alone: true,
            own: false,
            phone: true,
            initial: "account",
            mac: true,
            ios: false,
            splash: true,
            motion: "on",
            username: "reader",
        };
        let cold = desk_schedule(mac.clone());
        assert_eq!(cold.services, [People, PhoneAccount, Wake]);
        assert_eq!((cold.first, cold.spacing, cold.games, cold.folders, cold.packs), (true, 300, 1, 3, 5));
        let warm = desk_schedule(DeskLaunch { alone: false, own: true, initial: "", username: "", ..mac });
        assert_eq!(warm.services, [PairedSpaces, OwnFriends, Handover, Wake]);
        assert_eq!((warm.pace, warm.spacing, warm.games), (true, 500, 6));
        let paired =
            desk_schedule(DeskLaunch { alone: false, initial: "", mac: false, ios: true, splash: false, motion: "off", username: "", ..mac });
        assert_eq!(paired.services, [PairedSpaces, PhoneFriends, Handover]);
        assert_eq!(paired.spacing, 0);
    }

    #[test]
    fn destinations_track_adoption_and_account_prompts() {
        use DeskDestination::*;
        let paired = DeskHomeState {
            phase: None,
            phone: true,
            standalone: false,
            paired: true,
            own: true,
            signed_in: false,
            offered: None,
            ended: false,
            texts: false,
            named: false,
        };
        assert_eq!(desk_destination(paired.clone()).destination, Wait);
        let ready = desk_destination(DeskHomeState { phase: Some("done"), offered: Some(false), ..paired });
        assert_eq!((ready.dismiss, ready.destination), (true, Offer));
        let alone = DeskHomeState { standalone: true, paired: false, signed_in: true, named: true, ..paired };
        assert_eq!(desk_destination(DeskHomeState { ended: true, ..alone }).destination, Restart);
        assert_eq!(desk_destination(DeskHomeState { phone: false, texts: true, ..alone }).destination, Removed);
        assert_eq!(desk_destination(alone.clone()).destination, Added);
        assert_eq!(desk_destination(DeskHomeState { phone: false, named: false, ..alone }).destination, Welcome);
    }
    #[test]
    fn a_failed_start_does_not_swallow_the_next_connection() {
        let before = desk_inbox_link(None, false, None);
        let up = desk_inbox_link(Some(before), true, None);
        assert!(!up.pull);
        let failed = desk_inbox_link(Some(up), true, Some(false));
        assert!(!failed.pull);
        let down = desk_inbox_link(Some(failed), false, None);
        let again = desk_inbox_link(Some(down), true, None);
        assert!(again.pull);
        assert!(!desk_inbox_link(Some(again), true, None).pull);
    }
    #[test]
    fn matching_phone_can_add_and_revoke_account_copies() {
        let response = r#"{"account":{"l":"lists","a":"user"},"me":{"id":"phone"},"gone":{"one":12,"two":4,"bad":false}}"#;
        let local = vec![DeskRemoved { id: "one".into(), at: 17 }];
        let merged = desk_roster(response, local);
        assert_eq!(merged.gone.iter().map(|v| v.at).collect::<Vec<_>>(), [17, 4]);
        assert!(!merged.same);
        let incoming = desk_phone_copy(response, Some("phone"), false);
        assert!(incoming.same && incoming.address && !incoming.valid);
        assert_eq!(incoming.lists.as_deref(), Some("lists"));
        let other = desk_phone_copy(response, Some("other"), true);
        assert!(!other.same && other.lists.is_none());
        assert!(desk_handover_ready(&"a".repeat(64)));
        assert!(!desk_handover_ready(""));
        assert!(!desk_handover_changed(44, false, true));
        assert!(desk_handover_changed(-1, false, true));
    }
}
