//! The helper's workspace replies. The UI draws the rows and supplies localized errors.
use super::{Account, LinkedService, flag, word};
use crate::json::Json;
use crate::{calls, names, wire};

names! {
    pub enum ArchiveFault { Invalid, Repeated }
}
wire! {
    pub struct ThreadAccess<'a> {
        pub actions: bool,
        pub ready: bool,
        pub current: bool,
        pub revoked: bool,
        pub member: Option<bool>,
        pub actor: &'a str,
        pub me: &'a str,
        pub connected: bool,
        pub synced: bool,
        pub hidden: bool,
    }
    pub struct ThreadChannel {
        pub network: Option<LinkedService>,
        pub member: bool,
        pub writable: bool,
        pub thread: bool,
        pub archived: bool,
        pub normal: bool,
        pub restricted: bool,
        pub announce: bool,
        pub private: bool,
    }
    pub struct LinkedWorkspaceQueries {
        pub roles: bool,
        pub threads: bool,
        pub voice: bool,
    }
    pub struct ThreadPage {
        pub fault: Option<ArchiveFault>,
        pub threads: Vec<String>,
        pub next: String,
    }
    pub struct WorkspaceIcon {
        pub name: String,
        pub url: String,
        pub alias: String,
    }
    pub struct WorkspaceNotice {
        pub chat: String,
        pub message: String,
        pub change: String,
        pub revision: String,
        pub account: String,
        pub team: String,
        pub purge: bool,
        pub allowed: bool,
    }
    pub struct WorkspaceRead {
        pub id: String,
        pub team: Option<String>,
        pub unread: u32,
        pub member: Option<bool>,
        pub archived: bool,
    }
}

calls! {
    now {
        /// Hiding a server takes it off the rail. A voice channel there can still be in use.
        pub fn linked_workspace_queries(
            network: Option<LinkedService>, mentions: bool, synced: bool, hidden: bool, ready: bool,
        ) -> LinkedWorkspaceQueries {
            let visible = mentions && synced && !hidden;
            let discord = network == Some(LinkedService::Discord);
            LinkedWorkspaceQueries {
                roles: visible && network.is_some_and(LinkedService::has_workspaces),
                threads: visible && discord,
                voice: discord && synced && ready,
            }
        }
        /// Check the account that owns the channel before and after asking for a thread.
        pub fn linked_thread_access(check: ThreadAccess) -> bool {
            check.actions && check.ready && check.current && !check.revoked && check.member != Some(false)
                && !check.actor.is_empty() && check.actor == check.me && check.connected && check.synced && !check.hidden
        }
        pub fn linked_can_broadcast(threads: bool, target: Option<&str>, channel: bool) -> bool {
            threads && target.is_some() && channel
        }
        /// Restarting a helper would interrupt a call or a server copy between requests.
        pub fn linked_talking(voice: bool, cloned_ago: Option<i64>) -> bool {
            voice || cloned_ago.is_some_and(|age| age < 120_000)
        }
        /// A channel in the directory need not have a loaded conversation yet.
        pub fn linked_can_start(channel: ThreadChannel) -> bool {
            channel.network == Some(LinkedService::Discord) && channel.member && channel.writable && !channel.thread
                && !channel.archived && if channel.private { channel.restricted && !channel.announce } else { channel.normal }
        }
        pub fn linked_unread_in(
            network: Option<LinkedService>,
            team: &str,
            active: bool,
            chats: Vec<WorkspaceRead>,
            lost: Vec<String>,
        ) -> Vec<String> {
            if !active || network != Some(LinkedService::Slack) || lost.iter().any(|id| id == team) {
                return vec![];
            }
            let lost: std::collections::HashSet<_> = lost.into_iter().collect();
            chats
                .into_iter()
                .filter(|c| {
                    c.unread > 0 && c.team.as_deref() == Some(team) && !lost.contains(&c.id) && c.member.is_none_or(|member| member && !c.archived)
                })
                .map(|c| c.id)
                .collect()
        }
        pub fn linked_archive_page(page: &str, team: &str, parent: &str, private: bool, cursor: &str) -> ThreadPage {
            let page = Json::read(page).unwrap_or(Json::Null);
            let Some(rows) = page.get("threads").and_then(Json::list) else {
                return ThreadPage { fault: Some(ArchiveFault::Invalid), threads: vec![], next: String::new() };
            };
            let next = word(page.get("next"));
            let fault = (!next.is_empty() && next == cursor).then_some(ArchiveFault::Repeated);
            let threads = rows
                .iter()
                .filter(|r| {
                    r.get_str("kind") == Some("thread")
                        && flag(r.get("archived"))
                        && flag(r.get("private")) == private
                        && r.get_str("id").is_some_and(|id| (1..=20).contains(&id.len()) && id.bytes().all(|b| b.is_ascii_digit()))
                        && format!("guild:{team}:{}", word(r.get("parent"))) == parent
                })
                .map(Json::to_string)
                .collect();
            ThreadPage { fault, threads, next }
        }
        pub fn linked_thread_directory(page: &str) -> Vec<String> {
            let Some(Json::List(rows)) = Json::read(page) else { return vec![] };
            rows.iter().filter(|r| r.get_str("id").is_some()).map(Json::to_string).collect()
        }
        pub fn linked_workspace_icons(page: &str) -> Vec<WorkspaceIcon> {
            let Some(Json::List(rows)) = Json::read(page) else { return vec![] };
            rows.iter()
                .filter(|r| r.map().is_some())
                .map(|r| WorkspaceIcon { name: word(r.get("name")), url: word(r.get("url")), alias: word(r.get("alias")) })
                .collect()
        }
    }
}

/// A Discord child can refer both to a message in the child and to the message in the parent.
fn linked_observed(line: &str, fresh: bool) -> Vec<WorkspaceNotice> {
    let Some(m) = Json::read(line) else { return vec![] };
    let chat = word(m.get("chat"));
    let value = |name: &str| m.get(name).cloned().unwrap_or(Json::Null);
    let target = word(m.get("target"));
    let change = |message: String, kind: &str, revision: Vec<Json>| WorkspaceNotice {
        chat: chat.clone(),
        message,
        change: kind.into(),
        revision: Json::List(revision).to_string(),
        account: String::new(),
        team: String::new(),
        purge: false,
        allowed: false,
    };
    let event = word(m.get("ev"));
    match event.as_str() {
        "message" if fresh => {
            let root = m.get("thread").filter(|it| !it.is_null()).or_else(|| m.get("quote")?.get("id"));
            let root = word(root);
            let revision = vec!["reply".into(), value("id")];
            let mut out = vec![];
            if !root.is_empty() && root != word(m.get("id")) {
                out.push(change(root, "reply", revision.clone()));
            }
            out.push(change(String::new(), "reply", revision));
            out
        }
        "edited" | "cards" if fresh => {
            vec![change(target, "edited", vec![event.into(), value("text"), value("cards"), value("preview"), value("media")])]
        }
        "reaction" => vec![change(target, "reaction", vec!["reaction".into(), value("from"), value("emoji"), value("remove")])],
        "deleted" => vec![change(target, "deleted", vec![])],
        _ => vec![],
    }
}

pub(super) fn notices(account: &Account, now: i64, line: &str, fresh: bool) -> Vec<WorkspaceNotice> {
    linked_observed(line, fresh)
        .into_iter()
        .filter_map(|mut notice| {
            if notice.change == "reply" && notice.message.is_empty() {
                (notice.chat, notice.message) = account.thread_origin(&notice.chat)?;
            }
            let workspace = account.workspace_of(&notice.chat)?;
            let channel = account.channel(now, &notice.chat);
            notice.team = workspace.id.clone();
            notice.account = workspace.me.clone();
            notice.purge = channel.as_ref().is_none_or(|c| !c.member) || !account.is_synced(&workspace.id);
            let muted = workspace.muted && super::workspaces::holds(workspace.muted_until, now);
            notice.allowed = !notice.purge
                && workspace.connected
                && !account.is_hidden(&workspace.id)
                && !muted
                && channel.is_some_and(|c| !c.muted);
            Some(notice)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn recorded_account_helper_eligibility() {
        let cases: serde_json::Value = serde_json::from_str(include_str!("../../vectors/account_helper_v1.json")).unwrap();
        for row in cases["queries"].as_array().unwrap() {
            let network = LinkedService::named(row[0].as_str().unwrap());
            let flags = row[1].as_i64().unwrap();
            let q = linked_workspace_queries(network, flags & 1 == 0, flags & 2 == 0, flags & 4 != 0, flags & 8 == 0);
            assert_eq!(q.roles, row[2].as_bool().unwrap());
            assert_eq!(q.threads, row[3].as_bool().unwrap());
            assert_eq!(q.voice, row[4].as_bool().unwrap());
        }
        for row in cases["threads"].as_array().unwrap() {
            let case = row[0].as_str().unwrap();
            let actor = match case { "noTeam" | "guest" => "", "notMe" => "other", _ => "me" };
            let allowed = linked_thread_access(ThreadAccess {
                actions: case != "noActions",
                ready: case != "out",
                current: case != "stale",
                revoked: case == "gone",
                member: (case != "unknown").then_some(case != "notMember"),
                actor,
                me: if case == "guest" { "" } else { "me" },
                connected: case != "away",
                synced: case != "off",
                hidden: case == "hidden",
            });
            assert_eq!(allowed, row[1].as_bool().unwrap(), "{case}");
        }
        for row in cases["busy"].as_array().unwrap() {
            assert_eq!(linked_talking(false, row[0].as_i64()), row[1].as_bool().unwrap());
        }
        assert!(linked_talking(true, None));
        for row in cases["broadcast"].as_array().unwrap() {
            let may = linked_can_broadcast(row[0].as_bool().unwrap(), row[1].as_str(), row[2].as_bool().unwrap());
            assert_eq!(may, row[3].as_bool().unwrap());
        }
    }

    #[test]
    fn a_page_has_one_parent_and_one_visibility() {
        let page = r#"{"threads":[{"id":"2","parent":"3","private":false,"archived":true,"kind":"thread"},{"id":"12x","parent":"3","archived":true,"kind":"thread"},{"id":"4","parent":"3","private":true,"archived":true,"kind":"thread"},{"id":"5","parent":"6","archived":true,"kind":"thread"}],"next":"2"}"#;
        for (private, id) in [(false, "2"), (true, "4")] {
            let got = linked_archive_page(page, "1", "guild:1:3", private, "");
            assert_eq!(got.threads.len(), 1);
            assert_eq!(Json::read(&got.threads[0]).unwrap().get_str("id"), Some(id));
            assert_eq!(got.next, "2");
        }
        assert_eq!(linked_archive_page(page, "1", "guild:1:3", false, "2").fault, Some(ArchiveFault::Repeated));
        assert_eq!(linked_archive_page("{}", "1", "guild:1:3", false, "").fault, Some(ArchiveFault::Invalid));
    }
    #[test]
    fn only_a_new_reply_reaches_its_parent() {
        let said = r#"{"ev":"message","chat":"c","id":"8","quote":{"id":"7"}}"#;
        let got = linked_observed(said, true);
        assert_eq!((got[0].message.as_str(), got[0].revision.as_str()), ("7", r#"["reply","8"]"#));
        assert!(linked_observed(said, false).is_empty());
    }
}
