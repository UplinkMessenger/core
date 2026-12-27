//! What writes in a space for a person: an agent, such as a coding assistant, with a key of its own and the paper by which
//! the person lets it speak in their name ([`papers`]), and the agents that were made on this device ([`book`]). And what a
//! person tells those who look after the app: whom they report, and what they think of it ([`reports`]).

mod book;
mod papers;
#[allow(dead_code)] // Reports are part of the local API.
mod reports;
#[cfg(test)]
mod tests;

pub use papers::{Proof, Said};

use crate::circles::Record;
use crate::files::is_hex;
use crate::json::Json;
use crate::running::{Core, Engine, agent_forget, agent_tell};
use crate::{calls, wire};
pub use book::Agents;
use book::{Do, Line, Place, Reading};
use papers::{Paper, Revocation, Wish, circle_handle, space_handle};
use zeroize::Zeroizing;

impl Engine for Agents {}

const RECORDS: &str = "agents_records_v2";
const REVOKED: &str = "agents_revoked_v2";

wire! {
    pub struct AgentIssue {
        pub paper:String,
        pub words:Vec<u8>,
    }
    pub struct AgentBook {
        pub agents:Vec<String>,
        pub revoked:Vec<String>,
    }
    pub struct AgentLine {
        pub id:String,
        pub by:String,
        pub at:i64,
        pub thread:Option<String>,
    }
    pub struct AgentCircle {
        pub seed:String,
        pub record:String,
        pub out:bool,
    }
}

fn paper(text: &str) -> Option<Paper> {
    Paper::read(&Json::read(text)?)
}

calls! {
    now {
        /// Make a scoped paper and the exact bytes for the person's signer.
        pub fn agent_issue(
            agent_key: &[u8],
            person_key: &[u8],
            name: &str,
            person: &str,
            kind: &str,
            hue: &str,
            everywhere: Option<bool>,
            circles: Vec<String>,
            spaces: Vec<String>,
            at: i64,
            ends: Option<i64>,
        ) -> Option<AgentIssue> {
            let wish = Wish {
                name,
                person,
                kind,
                hue,
                everywhere: everywhere.unwrap_or(circles.is_empty() && spaces.is_empty()),
                circles: &circles.iter().map(String::as_str).collect::<Vec<_>>(),
                spaces: &spaces.iter().map(String::as_str).collect::<Vec<_>>(),
                ends,
            };
            let it = Paper::unsigned(agent_key, person_key, &wish, at)?;
            Some(AgentIssue { paper: it.to_json().to_string(), words: it.words_to_sign() })
        }
        pub fn agent_handle(seed: &str, circle: bool) -> String {
            if circle { circle_handle(seed) } else { space_handle(seed) }
        }
        pub fn agent_is_handle(text: &str) -> bool {
            is_hex(text, 32)
        }
        pub fn agent_paper(text: &str) -> Option<String> {
            Some(paper(text)?.to_json().to_string())
        }
        pub fn agent_verify(text: &str, at: Option<i64>) -> bool {
            paper(text).is_some_and(|it| at.is_none_or(|at| it.is_on(at)) && it.holds())
        }
        pub fn agent_covers(text: &str, circle: &str, space: &str) -> bool {
            paper(text).is_some_and(|it| it.covers(circle, space))
        }
        pub fn agent_words(text: &str, room: &str, id: &str, at: i64) -> Option<Vec<u8>> {
            Some(paper(text)?.words_for(room, id, at))
        }
        pub fn agent_proof(text: &str) -> Option<String> {
            Some(Proof::read(&Json::read(text)?)?.to_json().to_string())
        }
        pub fn agent_said(text: &str, by: &str, circle: &str, space: &str, at: Option<i64>, room: Option<&str>, id: Option<&str>, now: Option<i64>) -> bool {
            let Some(it) = Json::read(text).and_then(|j| Proof::read(&j)) else { return false };
            if now.is_some_and(|at| !it.paper.is_on(at)) {
                return false;
            }
            match (at, room, id) {
                (Some(at), Some(room), Some(id)) => it.is_of(&Said { by, room, id, at }, circle, space),
                _ => by == it.paper.agent && it.paper.covers(circle, space) && it.paper.holds(),
            }
        }
        pub fn agent_revocation_words(agent: &str, key: &[u8], at: i64) -> Option<Vec<u8>> {
            Some(Revocation::unsigned(agent, key, at)?.words_to_sign())
        }
        pub fn agent_notice_holds(text: &str) -> bool {
            Json::read(text).and_then(|j| Revocation::check(&j)).is_some()
        }
        pub fn agent_new_token() -> String {
            Agents::new_token().to_string()
        }
        /// Where this paper lets its holder read and write, in the order of the circles and spaces given.
        pub fn agent_spaces(text: &str, circles: Vec<AgentCircle>, now: i64) -> Vec<Vec<String>> {
            let Some(paper) = paper(text).filter(|it| it.is_on(now) && it.holds()) else { return vec![] };
            circles
                .into_iter()
                .map(|circle| {
                    let mut spaces = Vec::new();
                    if !circle.out
                        && let Some(record) = Json::read(&circle.record).and_then(|it| Record::read(&it))
                    {
                        for space in &record.spaces {
                            let place = Place { circle: &circle.seed, record: &record, space };
                            if place.for_agent(&paper, &paper.person, |_| false) {
                                spaces.push(space.seed.clone())
                            }
                        }
                    }
                    spaces
                })
                .collect()
        }
        /// Page after filtering by thread, writer and cursor.
        pub fn agent_read(
            messages: Vec<AgentLine>,
            most: i64,
            after: Option<i64>,
            after_id: &str,
            ahead: bool,
            thread: Option<&str>,
            but: Option<&str>,
        ) -> Vec<String> {
            let reading = Reading { most: most.clamp(1, 200) as usize, after: after.map(|at| (at, after_id)), ahead, thread, but };
            reading
                .of(messages.iter().map(|it| Line { id: &it.id, by: &it.by, at: it.at, thread: it.thread.as_deref() }))
                .into_iter()
                .map(str::to_owned)
                .collect()
        }
    }
    turn {
        /// Begin with the public book. These agents want tokens from the device store.
        pub fn agents_begin(core: &mut Core) -> Vec<String> {
            *core.agents = Agents::read(core.kept(RECORDS), core.kept(REVOKED));
            core.agents.without_token().map(str::to_owned).collect()
        }
        pub fn agent_token(core: &mut Core, agent: &str, token: &str) {
            core.agents.token_is(agent, token)
        }
        pub fn agent_by_token(core: &mut Core, token: &str) -> Option<String> {
            let it = core.agents.by_token(token, core.now)?;
            (!core.agents.is_revoked(&it.paper.agent, &it.paper.person, None)).then(|| it.paper.agent.clone())
        }
        /// The device has kept the agent's key and token.
        pub fn agent_add(core: &mut Core, text: &str, token: &str) -> bool {
            let Some(it) = paper(text).filter(Paper::holds) else { return false };
            if core.agents.get(&it.agent).is_some() || core.agents.is_revoked(&it.agent, &it.person, None) || token.is_empty() {
                return false;
            }
            let at = it.at;
            core.agents.insert(it, Zeroizing::new(token.into()), at);
            run(core);
            true
        }
        pub fn agent_revoke(core: &mut Core, agent: &str) -> Option<i64> {
            let at = core.agents.revoke(agent, core.now).map(|it| it.at);
            run(core);
            at
        }
        pub fn agent_remove(core: &mut Core, agent: &str) -> bool {
            let removed = core.agents.remove(agent, core.now);
            run(core);
            removed
        }
        pub fn agent_hear(core: &mut Core, text: &str, mine: bool) -> bool {
            let Some(it) = Json::read(text).and_then(|j| Revocation::check(&j)) else { return false };
            let news = if mine { core.agents.notice(it) } else { core.agents.hear(it, |_| true) };
            run(core);
            news
        }
        pub fn agent_told(core: &mut Core) -> Vec<String> {
            core.agents.told(|_| true).iter().map(Json::to_string).collect()
        }
        pub fn agent_may_send(core: &mut Core, agent: &str) -> bool {
            core.agents.get(agent).is_some_and(|it| it.is_active(core.now) && !core.agents.is_revoked(agent, &it.paper.person, None))
                && core.agents.may_send(agent, core.now)
        }
        pub fn agent_sent(core: &mut Core, agent: &str) {
            core.agents.has_sent(agent, core.now);
            run(core)
        }
    }
    watch {
        pub fn agent_book(core: &Core) -> AgentBook {
            AgentBook {
                agents: core.agents.all().iter().map(|it| it.json().to_string()).collect(),
                revoked: core.agents.revoked().map(|it| it.to_json().to_string()).collect(),
            }
        }
    }
}

fn run(core: &mut Core) {
    for job in core.agents.todo() {
        match job {
            Do::KeepAgents(text) => core.keep(RECORDS, text),
            Do::KeepRevoked(text) => core.keep(REVOKED, text),
            Do::Forget(id) => agent_forget(core, &id),
            Do::Tell(notice) => agent_tell(core, &notice.to_string()),
            #[cfg(test)]
            Do::KeepSecrets { .. } => unreachable!(),
        }
    }
}
