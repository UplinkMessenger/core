//! Invitations by text. The device sends each text separately and signs where it can.
//! Each slow seal and open runs aside. A copy waits on the relay until the app holds it.
use super::{Copy, Do, Invite, NotOpen, Taking, Waited, number, whom_for};
use crate::account::profile::bare_name;
use crate::json::Json;
use crate::running::{Core, Engine};
use crate::{calls, json, wire};

wire! {
    pub struct ToInvite {
        pub number: String,
        pub on_app: bool,
    }
    pub struct InviteSign {
        pub number: String,
        pub words: Vec<u8>,
    }
    pub struct InvitePlan {
        pub phone: Option<String>,
        pub sign: Vec<InviteSign>,
    }
    pub struct InviteCopy {
        pub id: String,
        pub body: String,
        pub at: Option<i64>,
    }
    pub struct InviteOpened {
        pub id: String,
        pub invite: Option<String>,
        pub at: Option<i64>,
        pub signer: Option<String>,
    }
    /// The device supplies the words for an invite with no known friend.
    pub struct InviteOffer {
        pub id: String,
        pub invite: String,
        pub at: Option<i64>,
        pub signer: Option<String>,
        pub friend: Option<String>,
    }
    /// A request for this installation's own relay, copies to open aside, or invitations to offer.
    pub struct InviteJob {
        pub ticket: u32,
        pub ask: Option<String>,
        pub number: Option<String>,
        pub copies: Vec<InviteCopy>,
        pub offers: Vec<InviteOffer>,
    }
}

const TIMER: &str = "invites: check";

#[derive(Default)]
pub struct Pending {
    taking: Taking,
    proved: Option<String>,
    ticket: u32,
    waiting: Option<Stage>,
    out: Option<InviteJob>,
}

enum Stage {
    Asking,
    Opening(Vec<String>),
    Offering(Vec<String>),
}

impl Engine for Pending {
    fn settle(&mut self) {
        self.out = None;
    }
}

fn read(text: &str) -> Option<Invite> {
    Invite::read(&Json::read(text)?)
}

fn from_friend(core: &Core, signer: Option<&str>) -> Option<String> {
    let friend = core.people.friend(signer?)?;
    Some(bare_name(if friend.name.is_empty() { &friend.username } else { &friend.name }).into())
}

fn tick(core: &mut Core) {
    let pending = &mut *core.invites;
    pending.taking.tick(pending.proved.as_deref(), core.now);
    let wake = pending.taking.wake();
    work(core);
    if let Some(at) = wake.filter(|at| *at > core.now) {
        core.later(TIMER, at - core.now, tick);
    }
}

fn work(core: &mut Core) {
    let Some(next) = core.invites.taking.todo().pop() else { return };
    let ticket = core.invites.ticket.wrapping_add(1).max(1);
    let mut job = InviteJob { ticket, ask: None, number: None, copies: vec![], offers: vec![] };
    let stage = match next {
        Do::Ask(what) => {
            job.ask = Some(what.to_string());
            (what.get_str("dir") == Some("invites")).then_some(Stage::Asking)
        }
        Do::Open(copies) => {
            job.number = core.invites.proved.clone();
            job.copies = copies.into_iter().map(|it| InviteCopy { id: it.id, body: it.copy, at: it.at }).collect();
            Some(Stage::Opening(job.copies.iter().map(|it| it.id.clone()).collect()))
        }
        Do::Offer(all) => {
            job.offers = all
                .into_iter()
                .map(|it| InviteOffer {
                    friend: from_friend(core, it.signer.as_deref()),
                    id: it.id,
                    invite: it.invite.to_json().to_string(),
                    at: it.at,
                    signer: it.signer,
                })
                .collect();
            Some(Stage::Offering(job.offers.iter().map(|it| it.id.clone()).collect()))
        }
    };
    let pending = &mut *core.invites;
    pending.ticket = ticket;
    pending.waiting = stage;
    pending.out = Some(job);
}

calls! {
    now {
        /// A friend's name can only come from the matching entry in the list.
        pub fn invite_sender(signer: Option<&str>, id: Option<&str>, state: Option<&str>, name: Option<&str>) -> Option<String> {
            (signer.is_some() && signer == id && state == Some(crate::people::friend::YES)).then(|| name.map(str::to_owned)).flatten()
        }
        /// Of those the texts reached, the phone leaves copies only for those still off the app.
        pub fn invite_plan(reached: Vec<ToInvite>, text: &str, own: Option<&str>, paired: bool) -> Option<InvitePlan> {
            let invite = read(text)?;
            let wanted: Vec<_> = reached.iter().filter(|p| !p.on_app).map(|p| p.number.as_str()).collect();
            if paired && !wanted.is_empty() {
                let phone = json!({"dir":"invite-leave","who":wanted,"invite":invite.to_json()}).to_string();
                return Some(InvitePlan { phone: Some(phone), sign: vec![] });
            }
            let sign =
                whom_for(&wanted, own).into_iter().map(|number| InviteSign { words: invite.words_to_sign(&number).into_bytes(), number }).collect();
            Some(InvitePlan { phone: None, sign })
        }
    }
    aside {
        pub fn invite_open(number: &str, copies: Vec<InviteCopy>) -> Vec<InviteOpened> {
            copies
                .into_iter()
                .map(|it| {
                    let copy = Copy { number: number.into(), id: it.id.clone(), at: it.at, copy: it.body };
                    let opened = copy.open().ok();
                    InviteOpened {
                        id: it.id,
                        invite: opened.as_ref().map(|it| it.invite.to_json().to_string()),
                        at: it.at,
                        signer: opened.and_then(|it| it.signer),
                    }
                })
                .collect()
        }
    }
    turn {
        /// Called when circles and spaces have been read and whenever the phone's verification changes.
        pub fn invites_check(core: &mut Core, verified: Option<&str>, ready: bool, paired: bool) {
            let proved = verified.filter(|_| ready && !paired).and_then(number);
            if core.invites.proved != proved {
                core.invites.proved = proved;
                core.invites.waiting = None;
                core.not_later(TIMER);
            }
            if core.invites.proved.is_some() {
                tick(core)
            }
        }
        pub fn invites_end(core: &mut Core) {
            core.not_later(TIMER);
            *core.invites = Pending { ticket: core.invites.ticket, ..Pending::default() };
        }
        pub fn invites_heard(core: &mut Core, ticket: u32, answer: Option<&str>) {
            if core.invites.ticket != ticket || !matches!(core.invites.waiting, Some(Stage::Asking)) {
                return;
            }
            core.invites.waiting = None;
            core.invites.taking.heard(answer.and_then(Json::read).as_ref());
            work(core)
        }
        pub fn invites_opened(core: &mut Core, ticket: u32, all: Vec<InviteOpened>) {
            if core.invites.ticket != ticket {
                return;
            }
            let Some(Stage::Opening(ids)) = &core.invites.waiting else { return };
            if !ids.iter().eq(all.iter().map(|it| &it.id)) {
                return;
            }
            core.invites.waiting = None;
            let all = all
                .into_iter()
                .map(|it| {
                    let Some(invite) = it.invite.as_deref().and_then(read) else { return Err(NotOpen(it.id)) };
                    Ok(Waited { id: it.id, invite, at: it.at, signer: it.signer })
                })
                .collect();
            core.invites.taking.opened(all);
            work(core)
        }
        pub fn invites_confirmed(core: &mut Core, ticket: u32, held: Vec<&str>) {
            if core.invites.ticket != ticket {
                return;
            }
            let pending = &mut *core.invites;
            let Some(Stage::Offering(offered)) = &pending.waiting else { return };
            let ids = offered.iter().map(String::as_str).filter(|id| held.contains(id)).collect::<Vec<_>>();
            pending.taking.held(&ids);
            pending.waiting = None;
            work(core)
        }
    }
    feed {
        pub fn invite_jobs(core: &Core, _first: bool) -> Option<InviteJob> {
            core.invites.out.clone()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const NUMBER: &str = "+12125550123";
    const WORDS: &str = r#"{"v":1,"k":"space","l":"https://satellite.im/join/#a","n":"Friday","by":"Sam"}"#;

    #[test]
    fn copies_are_left_only_for_reached_people_off_the_app() {
        let to = |number: &str, on_app| ToInvite { number: number.into(), on_app };
        let people = vec![to("555-010-1234", false), to("+15550101234", false), to(NUMBER, true)];
        let plan = invite_plan(people.clone(), WORDS, Some(NUMBER), false).unwrap();
        assert_eq!(plan.sign.len(), 1);
        assert_eq!(plan.sign[0].number, "+15550101234");
        assert_eq!(plan.sign[0].words, super::super::invite_words("+15550101234", WORDS).unwrap());
        let phone = invite_plan(people, WORDS, None, true).unwrap();
        assert!(phone.sign.is_empty());
        let request = Json::read(&phone.phone.unwrap()).unwrap();
        assert_eq!(request.get("who").unwrap().list().unwrap().len(), 2);
        assert_eq!(request.get_str("dir"), Some("invite-leave"));
        assert_eq!(invite_plan(vec![to("5550101234", false)], WORDS, Some("+447700900123"), false).unwrap().sign.len(), 0);
    }

    #[test]
    fn only_an_offered_copy_held_here_and_an_unreadable_one_can_be_dropped() {
        let mut c = Core::default();
        invites_check(&mut c, Some(NUMBER), true, true);
        assert!(invite_jobs(&c, true).is_none());
        invites_check(&mut c, Some(NUMBER), true, false);
        let first = c.invites.out.take().unwrap();
        assert_eq!(c.invites.taking.wake(), Some(super::super::EVERY));
        invites_heard(&mut c, first.ticket, Some(r#"{"dir":"invites","list":[{"i":"a","b":"one"},{"i":"b","b":"two"},{"i":"c","b":"three"}]}"#));
        let open = c.invites.out.take().unwrap();
        let opened = open
            .copies
            .into_iter()
            .map(|it| InviteOpened { invite: (it.id != "c").then(|| WORDS.to_string()), id: it.id, at: None, signer: None })
            .collect();
        invites_opened(&mut c, open.ticket, opened);
        let offer = c.invites.out.take().unwrap();
        assert_eq!(offer.offers.len(), 2);
        assert!(offer.offers.iter().all(|it| it.friend.is_none()));
        invites_confirmed(&mut c, offer.ticket, vec!["b", "extra"]);
        let drop = c.invites.out.take().unwrap();
        let request = Json::read(&drop.ask.unwrap()).unwrap();
        assert_eq!(request.get("ids").unwrap().to_string(), r#"["c","b"]"#);
        invites_check(&mut c, Some(NUMBER), true, false);
        assert!(invite_jobs(&c, false).is_none());
    }

    #[test]
    fn only_the_current_number_may_continue() {
        let mut c = Core::default();
        invites_check(&mut c, Some(NUMBER), true, false);
        let old = c.invites.out.take().unwrap();
        invites_check(&mut c, Some("+15550101111"), true, false);
        let next = c.invites.out.take().unwrap();
        assert_ne!(old.ticket, next.ticket);
        invites_heard(&mut c, old.ticket, Some(r#"{"list":[{"i":"a","b":"one"}]}"#));
        assert!(invite_jobs(&c, false).is_none());
        invites_end(&mut c);
        assert!(!c.is_later(TIMER));
    }
}
