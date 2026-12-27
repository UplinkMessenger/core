//! Device-side usage choices, launch, event identifiers and transmission deadlines.
//! The OS supplies the clock, entropy, and the handles to screens and timers.
use super::SOON;
use crate::files::{hex, is_hex};
use crate::json::Json;
use crate::{calls, json, patterns, wire};

wire! {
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
        pub timeout:i64,pub connect:i64,pub response:u32,pub controls:Vec<String>,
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
        pub fn usage_options(store:bool)->UsageOptions {
            UsageOptions {key:if store {"analytics_store_opt_in"}else{"analytics_share"}.into(),default_on:!store,
                keep:12_000,soon:SOON,heartbeat:240_000,timeout:30_000,connect:15_000,response:64*1024,
                controls:PLUMBING.iter().map(|s|s.to_string()).collect()}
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
            UsageLaunch{clear,version:version!=ran,installed,updated:!installed && ran!=version,elapsed:startup.filter(|&n|(0..600_000).contains(&n))}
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
}
