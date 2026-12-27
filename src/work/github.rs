//! GitHub's vault format, device authorization and repository previews.
use super::api::{WorkRepo, words};
use super::units;
use crate::json::Json;
use crate::time::SECOND;
use crate::{calls, json, wire};

wire! {
    pub struct WorkGitAccount {
        pub id: i64, pub login: String, pub token: String, pub refresh_token: Option<String>,
    }
    pub struct WorkGitVault { pub accounts: Vec<WorkGitAccount>, pub data: String }
    pub struct WorkGitCode { pub code: String, pub user: String, pub expires: i64, pub interval: i64 }
    pub struct WorkGitNext {
        pub interval: i64, pub token: Option<String>, pub refresh_token: Option<String>, pub problem: Option<String>,
    }
    pub struct WorkGitPreview {
        pub title: String, pub summary: String, pub facts: Vec<String>, pub visibility: String, pub state: String,
    }
}

fn short(text: &str) -> String {
    if units::length(text) <= 600 { words(text) } else { words(&format!("{}…", units::start(text, 600))) }
}

impl WorkGitAccount {
    fn read(data: &Json) -> Option<Self> {
        let refresh_token = match data.get("refreshToken") {
            None | Some(Json::Null) => None,
            Some(value) => Some(value.str()?.to_owned()),
        };
        Some(Self { id: data.get("id")?.int()?, login: data.get_text("login")?, token: data.get_text("token")?, refresh_token })
    }

    fn write(&self) -> Json {
        json!({"id": self.id, "login": self.login.as_str(), "token": self.token.as_str()}).and("refreshToken", self.refresh_token.as_deref())
    }
}

fn add_count(facts: &mut Vec<String>, source: &Json, key: &str, unit: &str) {
    if let Some(n) = source.get(key).and_then(Json::int) {
        facts.push(format!("{n} {unit}{}", if n == 1 { "" } else { "s" }));
    }
}

fn preview(link: WorkRepo, repo: Json, item: Json, date: Option<&str>) -> Option<WorkGitPreview> {
    let visibility = match repo.get_str("visibility") {
        Some("internal") => "Internal",
        Some("private") => "Private",
        _ if repo.get("private") == Some(&Json::Bool(false)) => "Public",
        _ => "Private",
    };
    let mut facts = vec![];
    let mut state = "";
    let field = |row: &Json, key: &str| short(row.get_str(key).unwrap_or_default());
    let title;
    let summary;
    if link.kind == "repository" {
        title = link.repo;
        summary = field(&repo, "description");
        let language = field(&repo, "language");
        if !language.is_empty() { facts.push(language); }
        add_count(&mut facts, &repo, "stargazers_count", "star");
        add_count(&mut facts, &repo, "forks_count", "fork");
        let branch = field(&repo, "default_branch");
        if !branch.is_empty() { facts.push(branch); }
        if repo.get("archived") == Some(&Json::Bool(true)) { state = "Archived"; }
    } else {
        let commit = link.kind == "commit";
        let user = item.get("user").filter(|j| !j.is_null()).or_else(|| item.get("author"));
        let author = user.map(|v| field(v, "login")).unwrap_or_default();
        if commit {
            let mut lines = units::trim(item.get("commit")?.get_str("message")?).split('\n');
            title = short(lines.next()?);
            summary = short(&lines.collect::<Vec<_>>().join(" "));
            facts.push(format!("Commit {}", link.reference.get(..7)?));
        } else {
            title = field(&item, "title");
            if title.is_empty() { return None; }
            summary = field(&item, "body");
            let pull = item.get("pull_request").filter(|j| !j.is_null());
            state = if item.get("merged") == Some(&Json::Bool(true)) || pull.and_then(|p| p.get("merged_at")).is_some_and(|j| !j.is_null()) {
                "Merged"
            } else if item.get_str("state") == Some("closed") {
                "Closed"
            } else if item.get("draft") == Some(&Json::Bool(true)) {
                "Draft"
            } else { "Open" };
            let kind = if link.kind == "pull" || pull.is_some() { "Pull request" } else { "Issue" };
            facts.push(format!("{kind} #{}", link.reference));
        }
        if !author.is_empty() { facts.push(format!("@{author}")); }
        if !commit { add_count(&mut facts, &item, "comments", "comment"); }
        let stats = if commit { item.get("stats").unwrap_or(&Json::Null) } else { &item };
        if let Some(a) = stats.get("additions").and_then(Json::int) && let Some(d) = stats.get("deletions").and_then(Json::int) {
            facts.push(format!("+{a} −{d}"));
        }
    }
    if link.kind != "commit" && let Some(d) = date { facts.push(format!("Updated {d}")); }
    Some(WorkGitPreview { title, summary, facts, visibility: visibility.into(), state: state.into() })
}

calls! {
    now {
        pub fn work_git_key(address: &str) -> String {
            format!("github_accounts_{}", if address.is_empty() { "local".into() } else { address.to_lowercase() })
        }
        pub fn work_git_load(data: &str) -> Option<Vec<WorkGitAccount>> {
            if data.is_empty() { return Some(vec![]); }
            Json::read(data)?.list()?.iter().map(WorkGitAccount::read).collect()
        }
        pub fn work_git_change(previous: Vec<WorkGitAccount>, id: i64, account: Option<WorkGitAccount>, rotating: bool) -> WorkGitVault {
            let mut accounts = vec![];
            if !rotating && let Some(value) = &account { accounts.push(value.clone()); }
            for old in previous {
                if old.id != id { accounts.push(old); }
                else if rotating && let Some(value) = &account { accounts.push(value.clone()); }
            }
            let data = if accounts.is_empty() { String::new() } else { Json::from(accounts.iter().map(WorkGitAccount::write).collect::<Vec<_>>()).to_string() };
            WorkGitVault { accounts, data }
        }
        pub fn work_git_start(body: &str, now: i64) -> Option<WorkGitCode> {
            let start = Json::read(body)?;
            let duration = start.get("expires_in").and_then(Json::int).unwrap_or(900);
            Some(WorkGitCode {
                code: start.get_text("device_code")?, user: start.get_text("user_code")?,
                expires: now.saturating_add(duration.saturating_mul(SECOND)), interval: start.get("interval").and_then(Json::int).unwrap_or(5),
            })
        }
        pub fn work_git_wait(interval: i64) -> i64 { if interval < 1 { 5 } else { interval } }
        pub fn work_git_next(body: &str, interval: i64) -> WorkGitNext {
            let data = Json::read(body).unwrap_or_default();
            let mut next = WorkGitNext { interval, token: data.get_text("access_token"), refresh_token: data.get_text("refresh_token"), problem: None };
            if next.token.is_none() {
                match data.get_str("error") {
                    Some("authorization_pending") => {}
                    Some("slow_down") => next.interval = interval.saturating_add(5),
                    Some("expired_token") => next.problem = Some("expired".into()),
                    Some("access_denied") => next.problem = Some("denied".into()),
                    _ => next.problem = Some("offline".into()),
                }
            }
            next
        }
        pub fn work_git_step(status: i64, account: bool, private: Option<bool>) -> String {
            match status {
                200 if private == Some(false) || (private == Some(true) && account) => "show",
                200 => "missing", 401 if account => "expire", 429 => "limited",
                401 | 403 | 404 | 410 | 422 => "next", _ => "offline",
            }.into()
        }
        pub fn work_git_preview(link: WorkRepo, repo: &str, item: &str, date: Option<&str>) -> Option<WorkGitPreview> {
            preview(link, Json::read(repo)?, Json::read(item)?, date)
        }
    }
}
