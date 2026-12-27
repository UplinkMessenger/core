//! Device-side usage choices, launch, event identifiers and transmission deadlines.
//! The OS supplies the clock, entropy, and the handles to screens and timers.
use super::SOON;
use crate::files::{hex, is_hex};
use crate::json::Json;
use crate::{calls, json, names, patterns, wire};

names! {
    pub enum UsageConsent {Keep, Revoke, Resume}
    pub enum UsageOwnerAction {SignOut, Reset, Flush}
    pub enum UsageFocus {Stay, Launch, ReturnToApp, Leave, Send}

    pub enum UsageDelivery { Local, Skip, Sent, Failed }
}
wire! {
    pub struct UsageRoute {pub first:bool,pub active:bool,pub popup:bool,pub transparent:bool}
    pub struct UsageLayers {pub page:Option<u32>,pub sheet:Option<u32>}

    pub struct UsageStart<'a> {
        pub ran: &'a str,
        pub version: &'a str,
        pub named: bool,
        pub install: &'a str,
        pub legacy: &'a str,
        pub identified: bool,
        pub acknowledged: &'a str,
        pub sharing: bool,
        pub startup: Option<i64>,
    }
    pub struct UsageLaunch {
        pub clear:Vec<String>,pub version:bool,pub installed:bool,pub updated:bool,pub elapsed:Option<i64>,
    }
    pub struct UsageDevice {
        pub platform:String,pub os:String,pub device:String,pub mode:String,
    }
    pub struct UsageOptions {
        pub key:String,pub default_on:bool,pub keep:i64,pub soon:i64,pub heartbeat:i64,
        pub timeout:i64,pub connect:i64,pub response:u32,pub label:u32,pub parents:u32,pub widgets:u32,pub extra:u32,
    }
}

const PLUMBING: &[&str] = &[
    "Builder",
    "StatefulBuilder",
    "ListenableBuilder",
    "AnimatedBuilder",
    "ValueListenableBuilder",
    "StreamBuilder",
    "FutureBuilder",
    "TweenAnimationBuilder",
    "KeyedSubtree",
    "Container",
    "AnimatedContainer",
    "AnimatedSwitcher",
    "AnimatedOpacity",
    "AnimatedScale",
    "AnimatedPadding",
    "AnimatedAlign",
    "AnimatedSize",
    "Focus",
    "FocusScope",
    "FocusableActionDetector",
    "Actions",
    "Shortcuts",
    "GestureDetector",
    "RawGestureDetector",
    "Listener",
    "MouseRegion",
    "Scrollable",
    "SingleChildScrollView",
    "ListView",
    "GridView",
    "CustomScrollView",
    "PageView",
    "NotificationListener",
    "ScrollConfiguration",
    "RepaintBoundary",
    "Visibility",
    "SafeArea",
    "Hero",
    "Dismissible",
    "Draggable",
    "DragTarget",
    "LongPressDraggable",
    "ReorderableListView",
    "Tooltip",
    "Text",
    "RichText",
    "DefaultTextStyle",
    "IconTheme",
    "Image",
    "HapticTarget",
    "HapticsProvider",
    "GlassBackdrop",
    "FieldSlot",
    "PageStorage",
    "Title",
    "Semantics",
    "ExcludeSemantics",
    "MergeSemantics",
    "Offstage",
    "TickerMode",
    "AnimatedList",
    "SliverList",
    "Overlay",
    "OverlayPortal",
    "Directionality",
    "HoverTip",
    "RawScrollbar",
    "Scrollbar",
    "GlowingOverscrollIndicator",
    "StretchingOverscrollIndicator",
    "ExcludeFocus",
    "_SelectionKeepAlive",
    "AutomaticKeepAlive",
    "KeepAlive",
    "WindowDragArea",
    "SettingsFindableMark",
    "SettingsRise",
    "IconTap",
    "SettingRow",
    "SettingRowBox",
    "Pick",
    "GoWord",
    "_PanePage",
    "PaneRoot",
    "_Base",
    "UsageScreen",
    "UsageName",
    "Glacier",
    "_Glacier",
    "_ModalScope",
    "_OverlayEntryWidget",
    "_ActionsScope",
    "_FocusScopeWithExternalFocusNode",
    "_PageStorageScope",
    "_EdgeFade",
    "_Scrollbar",
    "_DensityPreview",
    "_ClearButton",
    "_Presence",
    "_PopoverEars",
    "_MenuPanel",
    "_MenuGlass",
    "_MenuRow",
    "_Channel",
    "_ToastItem",
];
patterns! { FRAME = r"package:ghost_messaging/[^\s:)]+\.dart:[0-9]+"; }

fn stamp(mut ms: i64, entropy: &[u8]) -> String {
    let Ok(mut bytes): Result<[u8; 16], _> = entropy.try_into() else { return String::new() };
    for b in bytes[..6].iter_mut().rev() {
        *b = ms as u8;
        ms /= 256;
    }
    bytes[6] = (bytes[6] & 15) | 0x70;
    bytes[8] = (bytes[8] & 63) | 0x80;
    let h = hex(&bytes);
    format!("{}-{}-{}-{}-{}", &h[..8], &h[8..12], &h[12..16], &h[16..20], &h[20..])
}

calls! {
    now{
        /// An opt-in never backfills the interval without consent.
        pub fn usage_consent(was:bool,sharing:bool,enabled:bool,opened:bool)->UsageConsent{
            if was==sharing { UsageConsent::Keep }
            else if !sharing { UsageConsent::Revoke }
            else if enabled && opened { UsageConsent::Resume }
            else { UsageConsent::Keep }
        }
        /// Send the sign-out event under the old id before retiring it.
        /// Only the comparison crosses the bridge, never a username.
        pub fn usage_owner_actions(same:bool,named:bool,enabled:bool,opened:bool)->Vec<UsageOwnerAction>{
            if same {return vec![]}
            let mut actions=vec![];
            if !named {actions.push(UsageOwnerAction::SignOut)}
            actions.push(UsageOwnerAction::Reset);
            if enabled&&opened {actions.push(UsageOwnerAction::Flush)}
            actions
        }
        pub fn usage_focus(front:bool,opened:bool,away:bool,failures:u32)->UsageFocus{
            match (front,opened,away) {
                (true,false,_)=>UsageFocus::Launch,
                (true,true,true)=>UsageFocus::ReturnToApp,
                (false,_,false) if failures==0=>UsageFocus::Send,
                (false,_,false)=>UsageFocus::Leave,
                _=>UsageFocus::Stay,
            }
        }

        /// The first route is the frame. Its visible page reports independently.
        pub fn usage_layers(routes:Vec<UsageRoute>)->UsageLayers {
            let mut page=None;
            let mut sheet=None;
            for (index,route) in routes.iter().enumerate().filter(|(_,r)|r.active) {
                if route.first {page=None}
                else if route.popup || route.transparent {sheet=Some(index as u32)}
                else {page=Some(index as u32)}
            }
            UsageLayers{page,sheet}
        }
        pub fn usage_widget(runtime:&str)->Option<String>{
            let name=runtime.split('<').next()?;
            if name.starts_with("minified:") || name.starts_with("Glacier") || name.starts_with("_Glacier") || PLUMBING.contains(&name){
                return None
            }
            Some(name.to_string())
        }
        pub fn usage_elapsed(ms:i64)->bool{(0..600_000).contains(&ms)}
        /// After a sign-out or revocation a successful send can still count
        /// for local feedback but must not enter the next account's queue.
        pub fn usage_delivery(tracking:bool,current:bool,owner:bool,accepted:bool)->UsageDelivery{
            use UsageDelivery::*;
            match (tracking && current && owner,accepted) {
                (false,true)=>Local,(false,false)=>Skip,(true,true)=>Sent,(true,false)=>Failed,
            }
        }
        pub fn usage_options(store:bool)->UsageOptions {
            UsageOptions {key:if store {"analytics_store_opt_in"}else{"analytics_share"}.into(),default_on:!store,
                keep:12_000,soon:SOON,heartbeat:240_000,timeout:30_000,connect:15_000,response:64*1024,
                label:60,parents:40,widgets:240,extra:60}
        }
        pub fn usage_launch(input: UsageStart) -> UsageLaunch {
            let UsageStart { ran, version, named, install, legacy, identified, acknowledged, sharing, startup } = input;
            let installed=ran.is_empty() && install.is_empty() && legacy.is_empty() && !named;
            let mut clear=Vec::new();
            if !legacy.is_empty(){clear.push("analytics_install_id".to_owned());}
            if identified{clear.push("analytics_identified".to_owned());}
            if let Some(ids)=Json::read(acknowledged) {
                for key in super::usage_firsts(){
                    if ids.get_str(&key).is_some_and(|s|!s.is_empty() && !is_hex(s,32)){clear.push(key);}
                }
            }
            if !sharing{clear.push("analytics_pseudonym_v1".to_owned());}
            UsageLaunch{clear,version:version!=ran,installed,updated:!installed && ran!=version,elapsed:startup.filter(|&n|usage_elapsed(n))}
        }
        pub fn usage_hardware(platform:&str,mobile:bool,browser:bool,paired:bool,texts:bool,standalone:bool)->UsageDevice{
            let (platform,os)=match platform{
                "web"=>("web","Web"),"android"=>("android","Android"),"ios"=>("ios","iOS"),
                "macos"=>("mac","Mac OS X"),"windows"=>("windows","Windows"),_=>("linux","Linux"),
            };
            let mode=if browser{"browser"}else if paired{"paired"}else if texts{"own+texts"}else if standalone{"own"}else{"phone"};
            UsageDevice{platform:platform.into(),os:os.into(),device:if mobile || matches!(platform,"ios"|"android"){"Mobile"}else{"Desktop"}.into(),mode:mode.into()}
        }
        pub fn usage_country(regions:Vec<&str>)->Option<String>{
            regions.iter().map(|s|s.to_uppercase()).find(|s|s.len()==2 && s.bytes().all(|b|b.is_ascii_uppercase()))
        }
        pub fn usage_timestamp(ms:i64,entropy:&[u8])->String {stamp(ms,entropy)}
        pub fn usage_valid_owner(id:&str)->bool {is_hex(id,32)}
        pub fn usage_pseudonym(entropy:&[u8])->String {if entropy.len()==16{hex(entropy)}else{String::new()}}
        pub fn usage_due(failures:u32,due:Option<i64>,requested:i64)->bool {
            due.is_none_or(|prior|failures==0 && requested<prior)
        }
        pub fn usage_frame(stack:&str)->String {
            let clean:String=stack.chars().map(|c|if crate::text::is_gap(c){' '}else{c}).collect();
            FRAME.first(&clean).map_or_else(String::new,|r|clean[r].replacen("package:ghost_messaging/","lib/",1))
        }
        pub fn usage_error(known:Vec<&str>,kind:&str,place:&str)->Option<String>{
            let key=format!("{kind}@{place}");
            (known.len()<20 && !known.contains(&key.as_str())).then_some(key)
        }
        /// Construct a relay batch including the already pseudonymous queued events.
        pub fn usage_envelope(key:&str,at:&str,items:Vec<&str>)->Option<String> {
            let batch=items.into_iter().map(Json::read).collect::<Option<Vec<_>>>()?;
            Some(json!({"api_key":key,"sent_at":at,"batch":Json::List(batch)}).to_string())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn lifecycle_uses_only_local_state_and_consent() {
        let rows = include_str!("../../vectors/usage_state_v1.txt");
        assert_eq!(rows.lines().count(), 256);
        for (i, line) in rows.lines().enumerate() {
            let bit = |n: usize| i & (1usize << n) != 0;
            let enabled = bit(1) && bit(2);
            let consent = usage_consent(bit(0), bit(1), enabled, !bit(3));
            let actions = usage_owner_actions(bit(4), bit(5), enabled, !bit(3));
            let actions = actions
                .iter()
                .map(|a| match a {
                    UsageOwnerAction::SignOut => "out",
                    UsageOwnerAction::Reset => "reset",
                    UsageOwnerAction::Flush => "flush",
                })
                .collect::<Vec<_>>()
                .join(",");
            let focus = |front| match usage_focus(front, !bit(3), bit(6), u32::from(bit(7))) {
                UsageFocus::Stay => "stay",
                UsageFocus::Launch => "launch",
                UsageFocus::ReturnToApp => "return",
                UsageFocus::Leave => "leave",
                UsageFocus::Send => "send",
            };
            assert_eq!(format!("{consent:?}|{actions}|{}|{}", focus(false), focus(true)).to_lowercase(), line, "{i}");
        }
    }
    #[test]
    fn original_host() {
        let cases = Json::read(include_str!("../../vectors/usage_host_v1.json")).unwrap();
        for example in cases.get("traces").unwrap().list().unwrap() {
            let [trace, expected] = example.list().unwrap() else { panic!() };
            assert_eq!(usage_frame(trace.str().unwrap()), expected.str().unwrap());
        }
        let entropy: Vec<_> = (0..16).collect();
        for example in cases.get("ids").unwrap().list().unwrap() {
            let [ms, expected] = example.list().unwrap() else { panic!() };
            assert_eq!(stamp(ms.int().unwrap(), &entropy), expected.str().unwrap());
        }
        for example in cases.get("plumbing").unwrap().list().unwrap() {
            let [name, expected] = example.list().unwrap() else { panic!() };
            let name = name.str().unwrap();
            assert_eq!(name.starts_with("Glacier") || name.starts_with("_Glacier") || PLUMBING.contains(&name), expected.bool().unwrap());
        }
    }
    #[test]
    fn a_relaunch_keeps_only_current_acknowledgements() {
        let ids = r#"{"analytics_ack_first_message_at":"earlier","analytics_ack_first_friend_at":"1234567890abcdef1234567890abcdef"}"#;
        let launch = usage_launch(UsageStart {
            ran: "0.16.6",
            version: "next",
            named: false,
            install: "",
            legacy: "old",
            identified: false,
            acknowledged: ids,
            sharing: true,
            startup: Some(600_000),
        });
        assert_eq!(launch.clear, ["analytics_install_id", "analytics_ack_first_message_at"]);
        assert!(launch.updated && !launch.installed && launch.elapsed.is_none());
        assert!(!usage_due(1, Some(200), 100));
        assert!(!usage_due(0, Some(100), 200));
        assert!(usage_due(0, Some(200), 100));
    }

    #[test]
    fn navigation_and_consent_recordings() {
        let mut lines = include_str!("../../vectors/usage_routes_v1.txt").lines();
        for n in 0..256 {
            let routes = [0, 4]
                .into_iter()
                .map(|i| UsageRoute { first: n & (1 << i) != 0, popup: n & (2 << i) != 0, transparent: n & (4 << i) != 0, active: n & (8 << i) != 0 })
                .collect();
            let plan = usage_layers(routes);
            let index = |slot: Option<u32>| slot.map_or(-1, i64::from);
            assert_eq!(format!("{} {}", index(plan.sheet), index(plan.page)), lines.next().unwrap());
        }
        for n in 0..16 {
            let action = usage_delivery(n & 1 != 0, n & 2 != 0, n & 4 != 0, n & 8 != 0);
            assert_eq!(format!("{action:?}"), lines.next().unwrap());
        }
        for t in [-1, 0, 20, 599999, 600000] {
            assert_eq!(usage_elapsed(t).to_string(), lines.next().unwrap());
        }
        for widget in ["_ComposerBar", "GlacierTile", "_GlacierKey", "minified:a", "Home<String>", "Builder", "Home"] {
            assert_eq!(usage_widget(widget).as_deref().unwrap_or("-"), lines.next().unwrap());
        }
        assert!(lines.next().is_none());
    }
}
