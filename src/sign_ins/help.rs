//! One account's sign-in helpers and connection checks. Only the earliest of the three wakes needs a device timer.
use super::checks::{Checks, Do};
use super::exchanges::{Approval, Codes, LetIn, Show, Telegram};
use crate::json::Json;

pub struct Help {
    pub approval: Approval,
    pub codes: Codes,
    pub checks: Checks,
}

pub enum Action {
    Telegram(LetIn),
    Computer(Show),
    Connection(Do),
}

impl Help {
    pub fn new(was_in: &str, in_on: &str, draws: bool, name: &str) -> Self {
        Self { approval: Approval::new(was_in, in_on), codes: Codes::new(draws, name), checks: Checks::default() }
    }

    pub fn changed(&mut self, telegram: Telegram, networks: &[String], now: i64) {
        self.approval.telegram = telegram;
        self.approval.changed();
        self.checks.signed_in(networks, now);
    }

    /// Messages already opened by the account's own device listener.
    pub fn heard(&mut self, kind: &str, body: &Json, now: i64) {
        match kind {
            Approval::KIND => self.approval.heard(body),
            Codes::KIND => self.codes.heard(body, now),
            _ => {}
        }
    }

    pub fn wake(&self) -> Option<i64> {
        [self.approval.wake(), self.codes.wake(), self.checks.wake()].into_iter().flatten().min()
    }

    pub fn tick(&mut self, now: i64) {
        self.approval.tick(now);
        self.codes.tick(now);
        self.checks.tick(now);
    }

    pub fn todo(&mut self) -> Vec<Action> {
        self.approval.todo().into_iter().map(Action::Telegram)
            .chain(self.codes.todo().into_iter().map(Action::Computer))
            .chain(self.checks.todo().into_iter().map(Action::Connection))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sign_ins::checks::Answer;

    fn healthy() -> Option<Answer> {
        Some(Answer { connected: true, answered: true, ..Answer::default() })
    }

    #[test]
    fn wake_moves_from_approval_to_display_to_connection() {
        let mut help = Help::new("", "", false, "phone");
        help.changed(Telegram { ready: true, ..Telegram::default() }, &["work".into()], 0);
        help.approval.sent(false, 0);
        help.codes.show("signal", "sgnl://linkdevice?example", 0);
        let actions = help.todo();
        assert!(actions.iter().any(|a| matches!(a, Action::Connection(Do::Ask { .. }))));
        assert!(actions.iter().any(|a| matches!(a, Action::Computer(Show::Ask(_)))));
        assert!(help.todo().is_empty());
        assert_eq!(help.wake(), Some(5000));
        help.tick(4999);
        assert!(help.todo().is_empty());
        help.tick(5000);
        assert!(matches!(help.todo().as_slice(), [Action::Telegram(LetIn::Say(_))]));
        assert_eq!(help.wake(), Some(6000));
        help.tick(6000);
        assert!(!help.codes.asking());
        assert_eq!(help.wake(), Some(45000));
        help.checks.signed_in(&[], 6001);
        assert_eq!(help.wake(), None);
    }

    #[test]
    fn a_new_sign_in_drops_the_old_check_and_spaces_manual_requests() {
        let mut help = Help::new("", "", false, "");
        help.checks.online = true;
        let networks = ["work".into()];
        let ask = |h: &mut Help| h.todo().into_iter().find_map(|action| match action {
            Action::Connection(Do::Ask { number, by_hand, .. }) => Some((number, by_hand)),
            _ => None,
        });
        help.changed(Telegram::default(), &networks, 0);
        let (first, _) = ask(&mut help).unwrap();
        help.changed(Telegram::default(), &[], 1);
        help.changed(Telegram::default(), &networks, 2);
        let (second, _) = ask(&mut help).unwrap();
        help.checks.answered(first, healthy(), 3);
        assert!(help.checks.asking("work"));
        help.checks.answered(second, healthy(), 4);
        assert!(!help.checks.asking("work"));
        let cases = Json::read(include_str!("../../vectors/signin_timing_v1.json")).unwrap();
        for case in cases.get("manual").unwrap().list().unwrap() {
            let row = case.list().unwrap();
            let now = 4 + row[0].int().unwrap();
            help.checks.check("work", true, now);
            let sent = ask(&mut help);
            assert_eq!(sent.is_some(), row[1].bool().unwrap());
            if let Some((number, manual)) = sent {
                assert!(manual);
                help.checks.answered(number, healthy(), now);
            }
        }
    }
}
