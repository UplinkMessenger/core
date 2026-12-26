//! How the marketplace on a relay is asked, and how what it answers is read. Each question has its address, whether this
//! device's key signs it (`ghost-market v1`), and the most of an answer that is taken. To send it is the app's part.
use super::installed::{RETIREMENTS, REVOCATIONS, hash};
use super::names::is_id;
use super::review::{Approval, Revocation};
use super::words::is_plain;
use crate::files::is_hex;
use crate::json;
use crate::json::{Json, Map};
use crate::relays::address::canonical;
use crate::relays::choice::{HOME, is_home};
use crate::text::{base64, units};

/// The most that is read of the two lists, of a package, of a picture and of anything else.
const LIST: usize = 8 << 20;
const PACKAGE: usize = super::format::MOST;
const SHOT: usize = 1 << 20;
const OTHER: usize = 2 << 20;
const PEOPLE_REPORTS: usize = 16 << 20;
const LISTINGS: usize = 2000;

/// The most units of the words that go with a submission or a report, of a reviewer's on a decision, and of one's on a
/// listing or a block.
pub const NOTES: usize = 1000;
pub const DECISION: usize = 2000;
pub const LISTING: usize = 500;

/// The name the signature goes under, in base64.
pub const SIGNATURE: &str = "x-ghost-sig";

/// A picture that goes with a submission.
#[derive(Clone, Debug, PartialEq)]
pub enum Shot {
    New(Vec<u8>),
    /// One that an earlier submission of the plugin had, by its hash.
    Kept(String),
}

#[derive(Clone, Debug, PartialEq)]
pub enum Ask {
    Info,
    /// The list of plugins, unless it is still the one of this mark.
    Catalog(Option<String>),
    Revoked,
    /// A file, by its hash.
    Package(String),
    Shot(String),
    Report {
        plugin: String,
        version: String,
        reason: String,
        text: String,
        username: Option<String>,
    },
    /// A report of a person, sealed to the reviewers.
    ReportPerson(String),
    Submit {
        package: Vec<u8>,
        shots: Vec<Shot>,
        notes: String,
        is_listed: bool,
        agrees: bool,
    },
    /// Whether a package would be taken.
    Check(Vec<u8>),
    /// A code to go on with a submission on the web.
    Code,
    Mine,
    Submission(String),
    SubmissionPackage(String),
    SubmissionShot(String, u32),
    Withdraw(String),
    Queue,
    Review(String),
    Decide {
        submission: String,
        decision: String,
        note: String,
        approval: Option<Approval>,
        revokes: Vec<Revocation>,
    },
    List {
        plugin: String,
        is_listed: bool,
        note: Option<String>,
    },
    Revoke(Revocation),
    Reports,
    Settle(String),
    Block {
        developer: String,
        is_blocked: bool,
        note: Option<String>,
        unlist: bool,
    },
    PeopleReports,
    SettlePerson(String),
}

/// A question as it goes out.
#[derive(Clone, Debug, PartialEq)]
pub struct Request {
    pub method: &'static str,
    pub url: String,
    pub headers: Vec<(&'static str, String)>,
    pub body: Vec<u8>,
    /// What this device's key is to sign, where it is.
    pub to_sign: Option<String>,
    /// How many bytes of an answer are read, and how many seconds it is waited for.
    pub most: usize,
    pub wait: i64,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Answer {
    Said(Map),
    File(Vec<u8>),
    /// The list is the one that was had.
    Same,
}

/// Why not: the relay's code and its words, or `unreachable`, `too_large` and `review_denied`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct No {
    pub code: String,
    pub words: String,
    /// What is wrong with a package, as the relay says it.
    pub issues: Vec<Json>,
}

fn no(code: &str) -> No {
    No { code: code.into(), ..No::default() }
}

/// Where the marketplace of the relay at `hub` answers: the same server, over TLS unless it is this very computer.
pub fn place(hub: &str) -> Option<String> {
    let hub = canonical(units::trim(hub))?;
    let at = hub.strip_suffix("/hub").unwrap_or(&hub).replacen("ws", "http", 1);
    let is_here = |own: &str| at.strip_prefix(own).is_some_and(|rest| rest.is_empty() || rest.starts_with([':', '/']));
    let is_safe = at.starts_with("https://") || ["http://127.0.0.1", "http://localhost", "http://[::1]"].into_iter().any(is_here);
    is_safe.then(|| format!("{at}/market"))
}

/// The hub whose marketplace is used by somebody at `hub`: plugins are reviewed at Uplink's own.
pub fn market_of(hub: &str) -> &str {
    if is_home(hub) { hub } else { HOME }
}
/// The hubs that are asked what was withdrawn. Uplink's own always is: another could keep it back.
pub fn asked_what_is_withdrawn(hub: &str) -> Vec<&str> {
    if place(hub) == place(HOME) { vec![hub] } else { vec![hub, HOME] }
}

/// What a person typed, as it is sent: line ends of one kind, and nothing at the ends.
pub fn words(typed: &str) -> String {
    units::trim(&typed.replace("\r\n", "\n").replace('\r', "\n")).into()
}
/// Why such words can't be sent: `too_long`, or `bad_text` where something in them can't be seen, as in an emoji that is
/// made of several.
pub fn check_words(words: &str, most: usize) -> Result<(), &'static str> {
    if units::length(words) > most {
        return Err("too_long");
    }
    is_plain(words, true).then_some(()).ok_or("bad_text")
}
/// The start of the longer words of a decision, where they go to a listing too.
pub fn cut(words: &str, most: usize) -> &str {
    units::trim(units::cut(words, most))
}

impl Ask {
    /// The method and the address after the marketplace's own; none where a name in it has not the form such names have.
    fn route(&self) -> Option<(&'static str, String)> {
        let one = |of: &str, id: &str, length| is_hex(id, length).then(|| format!("/{of}/{id}"));
        let plugin = |id: &str, what: &str| is_id(id).then(|| format!("/plugins/{id}/{what}"));
        Some(match self {
            Self::Info => ("GET", String::new()),
            Self::Catalog(_) => ("GET", "/catalog".into()),
            Self::Revoked => ("GET", "/revoked".into()),
            Self::Package(sha256) => ("GET", one("packages", sha256, 64)?),
            Self::Shot(sha256) => ("GET", one("shots", sha256, 64)?),
            Self::Report { .. } => ("POST", "/report".into()),
            Self::ReportPerson(_) => ("POST", "/abuse".into()),
            Self::Submit { .. } | Self::Check(_) => ("POST", "/submissions".into()),
            Self::Code => ("POST", "/web-code".into()),
            Self::Mine => ("GET", "/mine".into()),
            Self::Submission(id) => ("GET", one("submissions", id, 24)?),
            Self::SubmissionPackage(id) => ("GET", one("submissions", id, 24)? + "/package"),
            Self::SubmissionShot(id, n) => ("GET", format!("{}/shots/{n}", one("submissions", id, 24)?)),
            Self::Withdraw(id) => ("DELETE", one("submissions", id, 24)?),
            Self::Queue => ("GET", "/review".into()),
            Self::Review(id) => ("GET", one("review", id, 24)?),
            Self::Decide { submission, .. } => ("POST", one("review", submission, 24)?),
            Self::List { plugin: id, .. } => ("POST", plugin(id, "listing")?),
            Self::Revoke(one) => ("POST", plugin(&one.plugin, "revoke")?),
            Self::Reports => ("GET", "/reports".into()),
            Self::Settle(id) => ("POST", one("reports", id, 16)?),
            Self::Block { developer, .. } => ("POST", one("developers", developer, 32)? + "/block"),
            Self::PeopleReports => ("GET", "/abuse".into()),
            Self::SettlePerson(id) => ("POST", one("abuse", id, 16)?),
        })
    }

    fn body(&self) -> Option<Json> {
        let with = |mut it: Json, more: Vec<(&str, Option<Json>)>| {
            let Json::Map(map) = &mut it else { return it };
            more.into_iter().for_each(|(name, value)| map.0.extend(value.map(|value| (name.into(), value))));
            it
        };
        let file = |bytes: &Vec<u8>| Json::from(base64::encode(bytes));
        Some(match self {
            Self::Report { plugin, version, reason, text, username } => {
                let it = json!({ "plugin": plugin.clone(), "version": version.clone(), "reason": reason.clone(), "text": text.clone() });
                with(it, vec![("username", username.clone().map(Json::from))])
            }
            Self::ReportPerson(sealed) => json!({ "sealed": sealed.clone() }),
            Self::Submit { package, shots, notes, is_listed, agrees } => {
                let shot = |shot: &Shot| match shot {
                    Shot::New(png) => json!({ "mime": "image/png", "data": file(png) }),
                    Shot::Kept(sha256) => json!({ "keep": sha256.clone() }),
                };
                json!({ "package": file(package), "shots": shots.iter().map(shot).collect::<Vec<_>>(), "notes": notes.clone(),
                    "list": if *is_listed { "now" } else { "later" }, "agree": *agrees })
            }
            Self::Check(package) => json!({ "package": file(package), "check": true }),
            Self::Code => json!({}),
            Self::Decide { decision, note, approval, revokes, .. } => {
                let revokes = (!revokes.is_empty()).then(|| Json::List(revokes.iter().map(Revocation::json).collect()));
                let note = (!note.is_empty()).then(|| note.clone().into());
                let approval = approval.as_ref().map(Approval::json);
                with(json!({ "decision": decision.clone() }), vec![("note", note), ("approval", approval), ("revokes", revokes)])
            }
            Self::List { is_listed, note, .. } => with(json!({ "listed": *is_listed }), vec![("note", note.clone().map(Json::from))]),
            Self::Revoke(one) => one.json(),
            Self::Settle(_) | Self::SettlePerson(_) => json!({ "done": true }),
            Self::Block { is_blocked, note, unlist, .. } => {
                let more = vec![("note", note.clone().map(Json::from)), ("unlist", unlist.then_some(Json::Bool(true)))];
                with(json!({ "blocked": *is_blocked }), more)
            }
            _ => return None,
        })
    }

    fn most(&self) -> usize {
        match self {
            Self::Catalog(_) | Self::Revoked => LIST,
            Self::Package(_) | Self::SubmissionPackage(_) => PACKAGE,
            Self::Shot(_) | Self::SubmissionShot(..) => SHOT,
            Self::PeopleReports => PEOPLE_REPORTS,
            _ => OTHER,
        }
    }
    /// Whether anybody may ask it. All else is signed.
    fn is_open(&self) -> bool {
        matches!(self, Self::Info | Self::Catalog(_) | Self::Revoked | Self::Package(_) | Self::Shot(_))
    }

    /// The question to the relay at `hub`. `key` is this device's, `time` later than that of any before, and `proof` the
    /// wallet's word for a reviewer's visit ([`super::review::visit_words`]). None where it can't be asked.
    pub fn request(&self, hub: &str, key: &[u8], time: i64, proof: Option<&str>) -> Option<Request> {
        let (method, path) = self.route()?;
        let url = place(hub)? + &path;
        let path = &url[url.find("://")? + 3..];
        let path = &path[path.find('/')?..];
        let body = self.body().map(|body| body.to_string().into_bytes());
        let (has_body, body) = (body.is_some(), body.unwrap_or_default());
        let sha256 = hash(&body);
        let mut headers = Vec::new();
        if let Self::Catalog(Some(mark)) = self {
            headers.push(("if-none-match", mark.clone()));
        }
        if has_body {
            headers.push(("content-type", "application/json; charset=utf-8".into()));
        }
        let to_sign = (!self.is_open()).then(|| format!("ghost-market v1\n{method}\n{path}\n{time}\n{sha256}"));
        if to_sign.is_some() {
            headers.extend(proof.map(|proof| ("x-uplink-review", proof.into())));
            headers.extend([("x-ghost-key", base64::encode(key)), ("x-ghost-time", time.to_string())]);
            // Said ahead of the body, so that the relay checks the signature before it reads any of that.
            if has_body {
                headers.extend([("x-ghost-body-sha256", sha256), ("x-ghost-body-length", body.len().to_string())]);
            }
        }
        let wait = if matches!(self, Self::Submit { .. }) { 60 } else { 20 };
        Some(Request { method, url, headers, body, to_sign, most: self.most(), wait })
    }

    /// Reads what came back. `is_review`: whether a wallet's word went along.
    pub fn read(&self, status: u16, body: Vec<u8>, is_review: bool) -> Result<Answer, No> {
        if body.len() > self.most() {
            return Err(no("too_large"));
        }
        let is_file = matches!(self, Self::Package(_) | Self::Shot(_) | Self::SubmissionPackage(_) | Self::SubmissionShot(..));
        match (self, status) {
            (Self::Catalog(_), 304) => return Ok(Answer::Same),
            (_, 200) if is_file => return Ok(Answer::File(body)),
            _ => {}
        }
        let said = std::str::from_utf8(&body).ok().and_then(Json::read);
        let Some(Json::Map(said)) = said else { return Err(no("unreachable")) };
        if said.get("ok") != Some(&Json::Bool(true)) {
            let text = |name| said.get(name).and_then(Json::text).unwrap_or_default().into_owned();
            // Reports of people are opened with another sign-in, which the app asks for by this code.
            let is_persons = matches!(self, Self::ReportPerson(_) | Self::PeopleReports | Self::SettlePerson(_));
            return Err(match text("error") {
                code if code == "not_admin" && is_review && !is_persons => no("review_denied"),
                code => No {
                    code: if code.is_empty() { "broken".into() } else { code },
                    words: text("message"),
                    issues: said.get("issues").and_then(Json::list).unwrap_or_default().iter().filter(|it| it.map().is_some()).cloned().collect(),
                },
            });
        }
        let is_over = |name, most| said.get(name).and_then(Json::list).is_some_and(|all| all.len() > most);
        let is_too_long = match self {
            Self::Catalog(_) => is_over("plugins", LISTINGS),
            Self::Revoked => is_over("revoked", REVOCATIONS) || is_over("retired", RETIREMENTS),
            _ => false,
        };
        match () {
            _ if is_too_long => Err(no("too_large")),
            _ if is_file => Err(no("unreachable")),
            _ => Ok(Answer::Said(said)),
        }
    }
}
