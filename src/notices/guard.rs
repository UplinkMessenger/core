//! A host that draws its list synchronously must know what is held before drawing or posting a notification.
use super::inbox::{GuardLine, GuardPolicy};
use crate::linked::LinkedChat;
use crate::linked::check::{self, CheckKind, CheckStand, Errand, GuardPending, HumanCheck, Look, Said};
use crate::{calls, names, wire};
use std::collections::HashSet;

names! {
    pub enum GuardStep { Review, Fetched, Sent, Unsent, Release, Block }
}

wire! {
    pub struct GuardRequest<'a> {
        pub network: &'a str,
        pub kept: &'a str,
        pub pending: Vec<GuardPending>,
        pub now: i64,
        pub step: GuardStep,
        pub chat: &'a str,
        pub chats: Vec<LinkedChat>,
        pub policy: GuardPolicy<'a>,
        pub lines: Option<Vec<GuardLine<'a>>>,
    }
    pub struct GuardSnapshot {
        pub since: Option<i64>,
        pub chats: Vec<GuardRecord>,
    }
    pub struct GuardRecord {
        pub id: String,
        pub title: String,
        pub stand: CheckStand,
        pub held: bool,
        pub question: Option<GuardQuestion>,
        pub tries: u32,
        pub at: i64,
        pub judged: i64,
        pub tried: i64,
    }
    pub struct GuardChange {
        pub kept: Option<String>,
        pub pending: Vec<GuardPending>,
        pub fetch: Vec<String>,
        pub say: Option<String>,
        pub wake: Option<i64>,
    }
    pub struct GuardQuestion {
        pub kind: CheckKind,
        pub text: String,
        pub answers: Vec<String>,
    }
}

impl GuardQuestion {
    fn into_question(self) -> check::CheckQuestion {
        check::CheckQuestion { kind: self.kind, text: self.text, answers: self.answers }
    }
}

calls! {
    now {
        /// How long to wait for the network to return a held conversation.
        pub fn guard_fetch_for() -> i64 { check::FETCH_FOR }
        /// What the held list can show immediately, including while a network is offline.
        pub fn guard_snapshot(network: &str, kept: &str) -> GuardSnapshot {
            let mut guard = HumanCheck::default();
            guard.guard(network, kept);
            let chats = guard.chats(network).map(|(id,row)| GuardRecord {
                id: id.clone(), title: row.title.clone(), stand: row.stand, held: row.stand.is_held(),
                question: row.question.clone().map(|q| GuardQuestion { kind:q.kind, text:q.text, answers:q.answers }),
                tries: row.tries, at: row.at, judged: row.judged, tried:row.tried,
            }).collect();
            GuardSnapshot { since: guard.since(network), chats }
        }
        /// Most recent first across all the guarded networks.
        pub fn guard_order(times: Vec<i64>) -> Vec<u32> {
            let mut order: Vec<_> = (0..times.len() as u32).collect();
            order.sort_by_key(|&i| std::cmp::Reverse(times[i as usize]));
            order
        }
        pub fn guard_question(network: &str, chat: &str, attempt: u32) -> GuardQuestion {
            let q = check::question(network, chat, attempt);
            GuardQuestion { kind: q.kind, text: q.text, answers: q.answers }
        }
        pub fn guard_words(text: &str) -> Vec<String> { check::plain_words(text) }
        pub fn guard_prompt(question: GuardQuestion, again: bool) -> String { question.into_question().message(again) }
        pub fn guard_accepts(question: GuardQuestion, reply: &str) -> bool { question.into_question().is_answered_by(reply) }
        pub fn guard_candidate(chat: LinkedChat, groups: bool, personal: bool, marks: bool, contact: bool) -> bool {
            personal && !chat.service && (groups || !chat.group) && (!marks || chat.stranger) && !contact
        }
        /// The record travels unchanged between versions. Pending requests live only until the app closes.
        pub fn guard_step(request: GuardRequest) -> GuardChange {
            let GuardRequest { network, kept, pending, now, step, chat, chats, policy, lines } = request;
            let mut guard = HumanCheck::default();
            guard.guard(network, kept);
            guard.restore(network, pending);
            let excluded: HashSet<_> = policy.contacts.into_iter().chain(policy.non_personal).collect();
            let gone: HashSet<_> = policy.gone.into_iter().collect();
            let strange = |it: &LinkedChat| (!policy.marks_strangers || it.stranger) && !excluded.contains(it.id.as_str());
            let look = Look { network, chats: &chats, groups: policy.groups, is_strange: &strange, is_gone: &|id| gone.contains(id) };
            let mut fetch = vec![];
            let mut say = None;
            match step {
                GuardStep::Review => {
                    for job in guard.review(now, &look) {
                        if let Errand::Fetch(id) = job { fetch.push(id); }
                    }
                }
                GuardStep::Fetched => {
                    let lines = lines.map(|rows| rows.into_iter().map(|it| Said { mine: it.mine, text: it.text }).collect::<Vec<_>>());
                    if let Some(Errand::Say(_, words)) = guard.fetched(&look, chat, lines.as_deref()) { say = Some(words); }
                }
                GuardStep::Sent | GuardStep::Unsent => guard.sent(network, chat, step == GuardStep::Sent),
                GuardStep::Release | GuardStep::Block => guard.decide(network, chat, step == GuardStep::Release),
            }
            let kept = guard.changed().pop().map(|(_, text)| text);
            // Only an unchanged review can stand for a second look at the same list. A write or
            // a fetch changes what the next review will read, even if the network said nothing.
            let changed = step == GuardStep::Review && (kept.is_some() || !fetch.is_empty());
            let wake = if changed { Some(now) } else { guard.wake_at(network) };
            GuardChange { kept, pending: guard.pending(network), fetch, say, wake }
        }
    }
}
