//! Decisions made before opening a listener, changing a credential or advertising a city.
use crate::json::Json;
use crate::text::units;
use crate::{calls, json, names, wire};

wire! {
    pub struct HostedPlace {
        pub city: String,
        pub lat: f64,
        pub lon: f64,
    }
    pub struct HostRouteGrant {
        pub relay: String,
        pub direct: Option<String>,
    }
    pub struct HostHop {
        pub room: String,
        pub relay: String,
    }
}
names! {
    pub enum HostPass { Unavailable, Require, Clear, Unchanged }
}

fn local(interface: &str, addr: &[u8]) -> bool {
    let name = interface.to_lowercase();
    !["rmnet", "ccmni", "pdp", "clat", "v4-", "wwan"].iter().any(|p| name.starts_with(p))
        && matches!(addr, [10, _, _, _] | [172, 16..=31, _, _] | [192, 168, _, _])
}

fn coordinate(s: &str, degrees: usize) -> Option<f64> {
    if !s.is_ascii() || ![degrees + 3, degrees + 5].contains(&s.len()) || !s[1..].bytes().all(|c| c.is_ascii_digit()) {
        return None;
    }
    let sign = match s.as_bytes()[0] {
        b'+' => 1.0,
        b'-' => -1.0,
        _ => return None,
    };
    let n = degrees + 1;
    let seconds = if s.len() == n + 4 { s[n + 2..].parse::<f64>().ok()? } else { 0.0 };
    Some(sign * (s[1..n].parse::<f64>().ok()? + s[n..n + 2].parse::<f64>().ok()? / 60.0 + seconds / 3600.0))
}

fn place(city: String, s: &str) -> Option<HostedPlace> {
    let idx = s.char_indices().skip(1).find(|(_, c)| matches!(c, '+' | '-'))?.0;
    Some(HostedPlace { city, lat: coordinate(&s[..idx], 2)?, lon: coordinate(&s[idx..], 3)? })
}

fn credential(required: Option<bool>, present: bool) -> HostPass {
    match (required, present) {
        (Some(true), false) => HostPass::Unavailable,
        (Some(a), b) if a == b => HostPass::Unchanged,
        (_, true) => HostPass::Require,
        (_, false) => HostPass::Clear,
    }
}

calls! {
    now {
        pub fn hosting_room(room:&str)->String { crate::files::hex(&crate::crypto::sha256(room.as_bytes())) }
        pub fn hosting_lan(interface:&str, address:&[u8])->bool {local(interface,address)}
        pub fn hosting_admit(local:bool,open:i64,most:i64,mine:i64,each:i64)->bool {
            local && open<most && mine<each
        }
        pub fn hosting_bridge(active:i64,connected:bool,enabled:bool)->bool {
            enabled && active<8 && !connected
        }
        pub fn hosting_hop(room:&str,relay:&str)->Vec<u8> {
            json!({"v":1,"room":room,"relay":relay}).to_string().into_bytes()
        }
        pub fn hosting_incoming(frame:&[u8])->Option<HostHop>{
            if frame.len()>256{return None}
            let j=Json::read(std::str::from_utf8(frame.strip_prefix(&[0xef,0xbb,0xbf]).unwrap_or(frame)).ok()?)?;
            let room=j.get_text("room")?;
            let relay=j.get_text("relay")?;
            if !j.get("v")?.is_one() || units::length(&room)!=64 || units::length(&relay)!=32 {return None}
            Some(HostHop{room,relay})
        }
        pub fn hosting_target(enabled:bool, selected:bool, own:Option<&str>, node:Option<&str>, target:&str, grants:Vec<HostRouteGrant>)->Option<String>{
            if !enabled || !selected || own==Some(target){return None}
            let node=node?;
            if !grants.iter().any(|g| Some(g.relay.as_str())==own && g.direct.as_deref()==Some(node)) {return None}
            grants.into_iter().find(|g|g.relay==target && g.direct.as_deref()!=Some(node))?.direct
        }
        pub fn hosting_zone(link:&str)->Option<String> {
            let (_,zone)=link.split_once("zoneinfo/")?;
            (!zone.is_empty()).then(||zone.to_owned())
        }
        pub fn hosting_coordinates(value:&str)->Option<HostedPlace>{place(String::new(),value)}
        pub fn hosting_place(table:&str,zone:&str)->Option<HostedPlace>{
            for row in table.split(['\r','\n']).filter(|r|!r.starts_with('#')){
                let mut f=row.split('\t').skip(1);
                let (Some(geo),Some(name))=(f.next(),f.next()) else {continue};
                if units::trim(name)==zone {return place(zone.rsplit('/').next()?.replace('_'," "),units::trim(geo))}
            }
            None
        }
        pub fn hosting_policy(text:&str)->Option<bool> {
            let j=Json::read(text)?;
            if !j.get("v")?.is_one(){return None}
            j.get("required")?.bool()
        }
        pub fn hosting_mark(required:bool)->String{ json!({"v":1,"required":required}).to_string() }
        pub fn hosting_credential(required:Option<bool>,present:bool)->HostPass{credential(required,present)}
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn no_mobile_or_public_door() {
        assert!(local("en0", &[172, 31, 4, 2]));
        assert!(!local("wlan0", &[172, 32, 4, 2]));
        assert!(!local("v4-rmnet", &[10, 0, 2, 1]));
        assert!(!local("wlan0", &[127, 0, 0, 1]));
        assert!(!local("en0", &[10; 16]));
    }
    #[test]
    fn zone_table_uses_degrees_minutes_and_optional_seconds() {
        let ny = place("New York".into(), "+404251-0740023").unwrap();
        assert!(ny.lat > 40.71 && ny.lon < -74.);
        assert!(place("".into(), "+3544+13941").is_some());
        assert!(place("".into(), "+3544-1394").is_none());
    }
    #[test]
    fn an_unavailable_pass_cannot_be_adopted_as_an_empty_pass() {
        assert!(matches!(credential(Some(true), false), HostPass::Unavailable));
        assert!(matches!(credential(None, true), HostPass::Require));
        assert!(matches!(credential(Some(true), true), HostPass::Unchanged));
    }
}
