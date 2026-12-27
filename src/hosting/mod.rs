//! How the app runs a relay on this device. The host opens files, doors, sockets and platform services.
pub(crate) mod control;
pub(crate) mod device;
pub(crate) mod kept;
pub(crate) mod manage;
pub(crate) mod runtime;
pub(crate) mod screen;

use crate::json::{Json, Map};
use crate::text::units;
use crate::{calls, json, names, wire};

const GB: i64 = 1_000_000_000;

wire! {
    pub struct HostWeight {
        pub room: String,
        pub weight: i64,
    }
    pub struct HostingLimits {
        pub disk: i64,
        pub up: i64,
        pub down: i64,
        pub month: i64,
        pub reset_day: i64,
        pub wifi_only: bool,
        pub drive: String,
        pub direct_when_down: bool,
        pub public: bool,
        pub storage_pay: bool,
        pub shares: Vec<HostWeight>,
    }
    pub struct HostingBudget {
        pub history: i64,
        pub held: i64,
        pub files: i64,
        pub shares: Vec<i64>,
    }
    pub struct HostingOptions {
        pub quick: bool,
        pub lan: bool,
        pub in_use: bool,
        pub shared: bool,
        pub public: bool,
        pub handed_away: bool,
        pub direct_when_down: bool,
        pub built: bool,
        pub direct_on: bool,
        pub route_on: bool,
    }
    pub struct HostingRoutes {
        pub circles_only: bool,
        pub direct: bool,
    }
}

names! {
    pub enum HostPreparation { Configured, Elsewhere, CheckLimits, NoSpace, Existing, Fresh }
    pub enum HostAdjustment { Same, Traffic, Direct, Restart }
}

fn number(v: &Json) -> Option<i64> {
    if v.real().is_some_and(|n| n.is_finite() && n >= 0.0) { v.whole() } else { None }
}

fn weights(v: &Json) -> Vec<HostWeight> {
    let mut out = v.members().iter().filter_map(|(k, n)| Some(HostWeight { room: k.clone(), weight: number(n)? })).collect::<Vec<_>>();
    out.sort_by(|a, b| units::order(&a.room, &b.room));
    out
}

fn limits(text: &str) -> Option<HostingLimits> {
    let j = Json::read(text)?;
    let read = |key: &str| j.get(key).and_then(number);
    let flag = |key: &str| j.get(key).and_then(Json::bool) == Some(true);
    let disk = read("disk")?;
    let reset_day = read("resetDay")?;
    if !j.get("v")?.is_one() || disk < GB || !(1..=28).contains(&reset_day) {
        return None;
    }
    Some(HostingLimits {
        disk,
        reset_day,
        up: read("up")?,
        down: read("down")?,
        month: read("month")?,
        wifi_only: flag("wifiOnly"),
        drive: j.get_text("drive").unwrap_or_default(),
        direct_when_down: flag("directWhenDown"),
        public: flag("public"),
        storage_pay: flag("storagePay"),
        shares: j.get("shares").map(weights).unwrap_or_default(),
    })
}

fn encode(l: &HostingLimits) -> String {
    let mut shares = Map::default();
    for w in &l.shares {
        shares.set(&w.room, w.weight);
    }
    let mut j = json!({"v":1,"disk":l.disk,"up":l.up,"down":l.down,"month":l.month,"resetDay":l.reset_day,
        "wifiOnly":l.wifi_only,"drive":l.drive.as_str(),"directWhenDown":l.direct_when_down,"public":l.public,
        "shares":Json::from(shares).sorted()})
    .into_map();
    if l.storage_pay {
        j.set("storagePay", true);
    }
    Json::from(j).to_string()
}

fn divide(disk: i64, weights: &[i64]) -> Vec<i64> {
    let sum = weights.iter().map(|n| i128::from((*n).max(0))).sum::<i128>();
    if sum == 0 {
        return vec![0; weights.len()];
    }
    let mut out = weights.iter().map(|w| (i128::from(disk.max(0)) * i128::from((*w).max(0)) / sum) as i64).collect::<Vec<_>>();
    let unclaimed = disk.max(0) - out.iter().sum::<i64>();
    if let Some(i) = weights.iter().position(|w| *w > 0) {
        out[i] += unclaimed;
    }
    out
}

fn budget(disk: i64, weights: &[i64]) -> HostingBudget {
    let disk = disk.max(0);
    let history = (disk / 5).min(100 * GB);
    let held = (disk / 10).min(50 * GB);
    HostingBudget { history, held, files: disk - history - held, shares: divide(disk, weights) }
}

fn public_disk(raw: &Json) -> i64 {
    let total = raw.get("disk").and_then(Json::int).filter(|n| *n > 0).unwrap_or(1 << 30);
    if let Some(shares) = raw.get("shares").and_then(Json::map).filter(|m| !m.0.is_empty()) {
        let weight = |v: &Json| v.real().filter(|w| *w >= 0.0).unwrap_or(1.0);
        let all = shares.0.iter().map(|(_, v)| weight(v)).sum::<f64>();
        let mine = shares.get("public").map(weight);
        let sum = all + if mine.is_none() { 1.0 } else { 0.0 };
        return if sum > 0.0 { (total as f64 * mine.unwrap_or(1.0) / sum).floor() as i64 } else { 0 };
    }
    (i128::from(total) * 70 / 200) as i64
}

fn prepare(configured: bool, elsewhere: bool, unreadable: bool, free: Option<i64>, total: i64, fresh: bool) -> HostPreparation {
    use HostPreparation::*;
    if configured {
        Configured
    } else if elsewhere {
        Elsewhere
    } else if unreadable {
        CheckLimits
    } else if free.is_some_and(|free| free < GB || i128::from(free) * 20 <= i128::from(total)) {
        NoSpace
    } else if fresh {
        Fresh
    } else {
        Existing
    }
}

calls! {
    now {
        pub fn hosting_limits(text:&str) -> Option<HostingLimits> { limits(text) }
        pub fn hosting_write(limits:HostingLimits) -> String { encode(&limits) }
        pub fn hosting_weights(text:&str) -> Vec<HostWeight> { Json::read(text).as_ref().map(weights).unwrap_or_default() }
        pub fn hosting_budget(disk:i64,weights:Vec<i64>) -> HostingBudget { budget(disk,&weights) }
        pub fn hosting_public_disk(text:&str) -> i64 { public_disk(&Json::read(text).unwrap_or(Json::Null)) }
        pub fn hosting_share(text:&str,on:bool) -> String {
            let mut m=Json::read(text).filter(|v|!v.members().is_empty()).unwrap_or_else(||json!({
                "v":1,"disk":1_i64<<30,"up":0,"down":0,"month":0,"resetDay":1,"wifiOnly":false,"drive":""
            })).into_map();
            m.set("public",on);
            Json::from(m).to_string()
        }
        pub fn hosting_routes(state:HostingOptions) -> HostingRoutes {
            let direct=state.built && (!state.quick || state.direct_when_down) && (state.direct_on || state.route_on);
            let circles_only=state.quick && !state.lan && !state.in_use && !state.shared && !state.public && !state.handed_away;
            HostingRoutes{circles_only,direct}
        }
        pub fn hosting_prepare(configured:bool,elsewhere:bool,unreadable:bool,free:Option<i64>,total:i64,fresh:bool) -> HostPreparation {
            prepare(configured,elsewhere,unreadable,free,total,fresh)
        }
        pub fn hosting_adjust(before:Option<HostingLimits>, after:HostingLimits, running:bool, metered:bool, quick:bool) -> HostAdjustment {
            use HostAdjustment::*;
            if before.as_ref().is_some_and(|l|encode(l)==encode(&after)) {return Same}
            if running && (!metered || before.as_ref().is_none_or(|l| l.disk!=after.disk || l.drive!=after.drive)) {return Restart}
            if running && quick && before.as_ref().is_none_or(|l| l.direct_when_down!=after.direct_when_down) {Direct} else {Traffic}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rounding_goes_to_first_nonzero_share() {
        assert_eq!(divide(10, &[0, 1, 1, 1]), [0, 4, 3, 3]);
        assert_eq!(divide(123, &[0, 0]), [0, 0]);
        assert_eq!(divide(i64::MAX, &[1, 2, 3]).iter().sum::<i64>(), i64::MAX);
        let b = budget(1_000 * GB, &[]);
        assert_eq!((b.history, b.held, b.files), (100 * GB, 50 * GB, 850 * GB));
    }
    #[test]
    fn an_unreadable_record_is_not_a_new_relay() {
        assert!(matches!(prepare(false, false, true, None, 0, true), HostPreparation::CheckLimits));
        assert!(matches!(prepare(false, false, false, Some(GB), 20 * GB, true), HostPreparation::NoSpace));
        assert!(matches!(prepare(false, false, false, Some(GB + 1), 20 * GB, true), HostPreparation::Fresh));
    }
    #[test]
    fn limits_reopen_in_order_with_zero_weights_intact() {
        let text = r#"{"v":1,"disk":1000000000,"up":0,"down":0,"month":0,"resetDay":28,"wifiOnly":true,"drive":"","directWhenDown":false,"public":true,"shares":{"a":0,"b":3},"storagePay":true}"#;
        assert_eq!(encode(&limits(text).unwrap()), text);
        assert!(limits(&text.replace(":28", ":29")).is_none());
    }
}
