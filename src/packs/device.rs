//! File sources, opening the two plugin folders, and the steps of a development download.
use super::{drafts::developer_problem, format::MOST};
use crate::json::{Json, Map};
use crate::text::units;
use crate::{calls, json, names, wire};

names! {
    /// The host keeps the SDK object itself. It must not reinstall an unchanged copy,
    /// since that would invalidate grants for an unrelated change on the shelf.
    pub enum PluginCopyStep { Absent, Keep, Redraw, Open }
    pub enum PluginBinding { Expired, Device, Circle }
}

wire! {
    pub struct DevelopmentSource {
        pub kind: String,
        pub url: Option<String>,
        pub path: Option<String>,
        pub name: Option<String>,
    }
    pub struct PluginFolder {
        pub withdrawn: String,
        pub ask: bool,
        pub refresh: u32,
        pub later: bool,
    }
    pub struct DevelopmentRead {
        pub action: String,
        pub address: Option<String>,
    }
    pub struct PluginDownload {
        pub connect: u32,
        pub wait: u32,
        pub most: u32,
    }
    pub struct PluginDiagnostic {
        pub line: String,
        pub at: i64,
    }
}

impl DevelopmentSource {
    fn reload(&self, desktop: bool) -> DevelopmentRead {
        let (action, address) = match self.kind.as_str() {
            "link" if self.url.is_some() => ("link", self.url.clone()),
            "file" if desktop && self.path.is_some() => ("file", self.path.clone()),
            _ => ("none", None),
        };
        DevelopmentRead { action: action.into(), address }
    }

    fn read(text: &str) -> Option<Self> {
        let source = Json::read(text)?;
        let kind = source.get_str("kind")?;
        matches!(kind, "link" | "file" | "paste" | "api").then(|| Self {
            kind: kind.into(),
            url: source.get_text("url"),
            path: source.get_text("path"),
            name: source.get_text("name"),
        })
    }

    fn kept(&self) -> String {
        let mut map = Map::default();
        map.set("kind", self.kind.clone());
        for (key, value) in [("url", &self.url), ("path", &self.path), ("name", &self.name)] {
            if let Some(text) = value {
                map.set(key, text.clone());
            }
        }
        Json::Map(map).to_string()
    }
}

fn wallet(record: &Json) -> bool {
    record.get("v").is_some_and(|v| matches!(v, Json::Int(2)) || matches!(v, Json::Real(n) if *n == 2.0))
}

fn records<'a>(source: &'a Json, key: &str) -> &'a [Json] {
    source.get(key).and_then(Json::list).unwrap_or_default()
}

fn inspect(saved: &str, shipped: &str, approvals: &[String]) -> PluginFolder {
    let saved = Json::read(saved).unwrap_or_default();
    let shipped = Json::read(shipped).unwrap_or_default();
    let merge = |name| records(&shipped, name).iter().chain(records(&saved, name)).cloned().collect::<Vec<_>>();
    let revoked = merge("revoked");
    let withdrawn = revoked.iter().any(wallet);
    let signed = approvals.iter().any(|approval| Json::read(approval).is_some_and(|it| wallet(&it)));
    let refresh = if approvals.is_empty() { 0 } else { u32::from(withdrawn) + u32::from(signed) };
    PluginFolder {
        withdrawn: json!({"revoked":Json::List(revoked),"retired":Json::List(merge("retired"))}).to_string(),
        ask: refresh != 0,
        refresh,
        later: withdrawn && approvals.is_empty(),
    }
}

calls! {
    now {
        /// `held` is the pause flag of the current object, absent if none.
        pub fn plugin_store_copy(hash: &str, previous: Option<&str>, held: Option<bool>, paused: bool, readable: bool) -> PluginCopyStep {
            match held.filter(|_| previous == Some(hash)) {
                Some(was) if was == paused => PluginCopyStep::Keep,
                Some(_) => PluginCopyStep::Redraw,
                None if readable => PluginCopyStep::Open,
                None => PluginCopyStep::Absent,
            }
        }
        /// Development can keep running an older copy after the newest failed.
        /// Even a byte-identical reload supplies a fresh SDK object.
        pub fn plugin_draft_copy(runs: bool, valid: bool, same: bool, held: Option<bool>, paused: bool) -> PluginCopyStep {
            match () {
                _ if !runs => PluginCopyStep::Absent,
                _ if valid && (!same || held != Some(paused)) => PluginCopyStep::Open,
                _ if held.is_some() => PluginCopyStep::Keep,
                _ => PluginCopyStep::Absent,
            }
        }
        /// A pending action observes registry replacements too. Preference handles
        /// observe only removal or revocation of their own plugin.
        pub fn plugin_binding(
            installed: Option<i64>, version: i64, generation: Option<i64>, current: Option<i64>, present: bool, circle: bool,
        ) -> PluginBinding {
            if !present || generation != current || installed.is_some_and(|v| v != version) {
                PluginBinding::Expired
            } else if circle {
                PluginBinding::Circle
            } else {
                PluginBinding::Device
            }
        }

        pub fn plugin_folder(saved: &str, shipped: &str, approvals: Vec<String>) -> PluginFolder {
            inspect(saved, shipped, &approvals)
        }
        pub fn plugin_withdrawals_need_team(raw: &str) -> bool {
            Json::read(raw).is_some_and(|record| records(&record, "revoked").iter().any(wallet))
        }
        pub fn plugin_source_read(raw: &str) -> Option<DevelopmentSource> {
            DevelopmentSource::read(raw)
        }
        pub fn plugin_source_write(source: DevelopmentSource) -> String {
            source.kept()
        }
        pub fn plugin_reload(source: DevelopmentSource, desktop: bool) -> DevelopmentRead {
            source.reload(desktop)
        }
        pub fn plugin_development_problem(allowed: bool, enabled: bool) -> Option<String> {
            developer_problem(allowed, enabled).map(Into::into)
        }
        pub fn plugin_download() -> PluginDownload {
            PluginDownload { connect: 10, wait: 20, most: MOST as u32 }
        }
        pub fn plugin_download_allowed(scheme: &str, host: &str, desktop: bool) -> bool {
            match scheme {
                "https" => !host.is_empty(),
                "http" => host == "127.0.0.1" || desktop && matches!(host, "localhost" | "::1"),
                _ => false,
            }
        }
        pub fn plugin_download_step(status: i32, redirect: bool, location: bool, hops: u32) -> String {
            if redirect {
                if location && hops < 3 { "follow" } else { "stop" }
            } else if status == 200 {
                "read"
            } else {
                "failed"
            }
            .into()
        }
        pub fn plugin_diagnostics(recent: Vec<PluginDiagnostic>, line: &str, at: i64, forced: bool) -> Option<Vec<PluginDiagnostic>> {
            let line = units::cut(line, 300);
            if !forced && recent.first().is_some_and(|d| d.line == line && at.saturating_sub(d.at) < 5000000) {
                return None;
            }
            let mut recent = recent;
            recent.truncate(19);
            recent.insert(0, PluginDiagnostic { at, line: line.into() });
            Some(recent)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn shelf_changes_keep_live_objects_and_expire_stale_actions() {
        let data = Json::read(include_str!("../../vectors/plugin_mount_v1.json")).unwrap();
        let stored = records(&data, "stored");
        let drafts = records(&data, "drafts");
        let guards = records(&data, "guards");
        assert_eq!((stored.len(), drafts.len(), guards.len()), (128, 128, 128));
        for i in 0usize..128 {
            let bit = |n: usize| i & (1usize << n) != 0;
            let held = bit(0).then_some(bit(3));
            let store = plugin_store_copy("a", Some(if bit(2) { "a" } else { "b" }), held, bit(5), bit(1));
            let draft = plugin_draft_copy(bit(4), bit(1), bit(0) && bit(2), held, bit(5));
            assert_eq!(Some(store), PluginCopyStep::named(stored[i].str().unwrap()));
            assert_eq!(Some(draft), PluginCopyStep::named(drafts[i].str().unwrap()));
            let access = plugin_binding(Some(1), if bit(0) { 1 } else { 2 }, Some(if bit(1) { 0 } else { 1 }), Some(1), bit(2), bit(5));
            let allowed = match access {
                PluginBinding::Expired => false,
                PluginBinding::Device => bit(3),
                PluginBinding::Circle => bit(4) && bit(6),
            };
            assert_eq!(Some(allowed), guards[i].bool());
        }
        assert_eq!(plugin_binding(None, 8, None, None, true, false), PluginBinding::Device);
        assert_eq!(plugin_binding(None, 8, None, Some(1), true, false), PluginBinding::Expired);
    }

    #[test]
    fn the_same_sources_and_links_as_the_device() {
        let data = Json::read(include_str!("../../vectors/plugin_device_v1.json")).unwrap();
        for item in records(&data, "sources") {
            let [desktop, json, allowed] = item.list().unwrap() else { panic!() };
            let source = plugin_source_read(&json.to_string()).unwrap();
            assert_eq!(plugin_reload(source.clone(), desktop.bool().unwrap()).action != "none", allowed.bool().unwrap());
            assert_eq!(plugin_source_write(source), json.to_string());
        }
        for item in records(&data, "links") {
            let [desktop, scheme, host, allowed] = item.list().unwrap() else { panic!() };
            assert_eq!(plugin_download_allowed(scheme.str().unwrap(), host.str().unwrap(), desktop.bool().unwrap()), allowed.bool().unwrap());
        }
        for item in records(&data, "errors") {
            let [line, cut] = item.list().unwrap() else { panic!() };
            let recent = plugin_diagnostics(vec![], line.str().unwrap(), 0, false).unwrap();
            assert_eq!(recent[0].line, cut.str().unwrap());
            assert!(plugin_diagnostics(recent.clone(), line.str().unwrap(), 4999999, false).is_none());
            assert_eq!(plugin_diagnostics(recent, line.str().unwrap(), 5000000, false).unwrap().len(), 2);
        }
    }

    #[test]
    fn a_wallet_withdrawal_waits_only_when_no_copy_needs_checking() {
        let wallet = r#"{"revoked":[{"v":2}]}"#;
        let scan = inspect(wallet, "null", &[]);
        assert!(!scan.ask && scan.later);
        let scan = inspect("null", wallet, &[r#"{"v":2}"#.into()]);
        assert!(scan.ask && !scan.later);
        assert_eq!(scan.refresh, 2);
        assert!(plugin_withdrawals_need_team(&scan.withdrawn));
        assert_eq!(plugin_download_step(302, true, true, 2), "follow");
        assert_eq!(plugin_download_step(302, true, true, 3), "stop");
        assert_eq!(plugin_download_step(302, true, false, 0), "stop");
        assert_eq!(plugin_download_step(200, false, false, 0), "read");
        assert_eq!(plugin_download_step(404, false, false, 0), "failed");
    }
}
