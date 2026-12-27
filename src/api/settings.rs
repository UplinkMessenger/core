//! Choices offered with the local API, diagnostics and the feedback form.
use crate::json::{Json, Map};
use crate::text::units;
use crate::{calls, json, names, wire};

names! {
    pub enum TestTimeUnit { Milliseconds, Seconds, Minutes }
    pub enum SyncNeed { Connection, Spaces, Ready, Wait }
}
wire! {
    pub struct FeedbackNudge {
        pub count: i64,
        pub due: bool,
        pub keep: bool,
        pub changed: bool,
    }
    pub struct FeedbackPage {
        pub username: Option<String>,
        pub send: bool,
        pub add: bool,
    }
    pub struct FeedbackShot {
        pub keep: bool,
        pub name: String,
        pub most: i64,
        pub resize: Vec<i64>,
    }
    pub struct TestSummary {
        pub failed: i64,
        pub passed: i64,
        pub ran: bool,
    }
    pub struct TestTime {
        pub units: TestTimeUnit,
        pub value: String,
    }
}
calls! {
    now {
        pub fn feedback_nudge(kept: &str, done: bool, sent: bool) -> FeedbackNudge {
            let keep = sent && !done;
            let count = units::trim(kept).parse::<i64>().unwrap_or(0).saturating_add(i64::from(keep));
            FeedbackNudge { count, due: !done && count >= 5, keep, changed: keep && count == 5 }
        }
        pub fn feedback_page(username: Option<&str>, text: &str, sending: bool, picking: bool, shots: i64) -> FeedbackPage {
            let username = username.map(units::trim).map(|name| name.strip_prefix('@').unwrap_or(name)).filter(|n| !n.is_empty()).map(String::from);
            FeedbackPage { username, send: !sending && !picking && !units::trim(text).is_empty(), add: !picking && shots < 3 }
        }
        pub fn feedback_shot(name: &str, mime: &str, size: i64) -> FeedbackShot {
            let most = 2400 * 1024;
            let keep = matches!(mime,"image/png"|"image/jpeg"|"image/webp"|"image/gif") && size <= most;
            let base = name.rsplit_once('.').map_or(name, |(base,_)|base);
            FeedbackShot { keep, most, name: if keep {name.into()} else {format!("{base}.png")}, resize: vec![2400,1800,1400,1080,800] }
        }
        pub fn api_agent_config(name: &str, token: &str, port: i64) -> String {
            let server = name.to_lowercase().split(|c: char|!c.is_ascii_alphanumeric()).filter(|s|!s.is_empty()).collect::<Vec<_>>().join("-");
            let url = format!("http://127.0.0.1:{port}");
            let mut servers = Map::default();
            servers.set(&format!("uplink-{server}"),json!({
                "command":"node", "args":vec!["tool/uplink-agent-mcp.mjs"], "env":json!({"UPLINK_AGENT_URL":url,"UPLINK_AGENT_TOKEN":token})
            }));
            let mut out = String::new();
            super::export::pretty(&json!({"mcpServers":Json::Map(servers)}), &mut out,0);
            out
        }
        pub fn api_agent_hours() -> Vec<Option<i64>> { vec![None, Some(24), Some(7*24), Some(30*24)] }
        pub fn api_agent_name(text: &str) -> Option<String> {
            let text=units::trim(text);
            (!text.is_empty()).then(||text.into())
        }
        pub fn diagnostics_tests(passed: Vec<i64>, failed: Vec<i64>) -> TestSummary {
            let sum = |v:Vec<i64>|v.into_iter().fold(0i64,i64::saturating_add);
            TestSummary { ran: !passed.is_empty() || !failed.is_empty(), passed:sum(passed), failed:sum(failed) }
        }
        pub fn diagnostics_time(ms:i64) -> TestTime {
            let (units,value) = match ms {
                60_000.. => (TestTimeUnit::Minutes, (ms as f64 / 60_000.).round().to_string()),
                10_000.. => (TestTimeUnit::Seconds, (ms as f64 / 1000.).round().to_string()),
                1_000.. => (TestTimeUnit::Seconds, format!("{:.1}", (((ms as f64 / 1000.) * 10.).round())/10.)),
                _ => (TestTimeUnit::Milliseconds, ms.to_string())
            };
            TestTime {units,value}
        }
        pub fn diagnostics_sync(online: bool, circles: bool, spaces: bool, ready: bool, chosen: bool) -> SyncNeed {
            match () {
                _ if chosen && (!online || !circles && !ready) => SyncNeed::Wait,
                _ if !online => SyncNeed::Connection,
                _ if !circles && !spaces => SyncNeed::Spaces,
                _ => SyncNeed::Ready,
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn feedback_after_five() {
        assert!(feedback_nudge("4", false, true).changed);
        assert!(!feedback_nudge("5", true, true).due);
        assert!(!feedback_nudge("5", true, true).keep);
        let page = feedback_page(Some("  @someone "), " ", false, false, 3);
        assert!(!page.send && !page.add);
        assert_eq!(page.username.as_deref(), Some("someone"));
        assert_eq!(feedback_shot("shot.jpg", "image/jpeg", 3_000_000).name, "shot.png");
    }

    #[test]
    fn config_uses_the_gateway_here() {
        let config = api_agent_config(" --A b--- ", "local", 8765);
        let server = Json::read(&config).unwrap();
        let env = server.get("mcpServers").unwrap().get("uplink-a-b").unwrap().get("env").unwrap();
        assert_eq!(env.get_str("UPLINK_AGENT_URL"), Some("http://127.0.0.1:8765"));
    }
}
