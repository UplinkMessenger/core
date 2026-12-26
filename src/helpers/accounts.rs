//! Messenger, Instagram, X, Slack and Discord. Their helpers speak the form that [`crate::linked`] holds, so what they say
//! and are asked for goes as it is. An account is signed in with the cookies of a browser that is, or with a code that the
//! service's own app scans.
use super::*;

#[derive(Default)]
pub struct Accounts {
    /// Which sign-in with a code is the latest. The helper gives it back with what it says of one, so that the end of one is
    /// not taken for the next one's.
    round: i64,
    /// The trouble there is came of a code, and is said where that was shown alone.
    is_of_code: bool,
    /// The person is in this app.
    is_here: bool,
    /// What the helper said of a call in a voice channel, or of a server that is being copied. Whoever takes it leaves none.
    pub other: Vec<Map>,
    /// What was answered to [`Helper::ask_for`], by its tickets: a result, or the helper's own words for why not.
    pub answers: Vec<(i64, Result<Json, String>)>,
}

impl Network for Accounts {
    fn limit(op: &str) -> i64 {
        SECOND
            * match op {
                "download" | "send_media" => 190,
                "status" | "who" | "ping" => 30,
                _ => 90,
            }
    }
    fn begin(it: &mut Helper<Self>) {
        it.ask("status", json!({}), |it, answer| match answer {
            Ok(said) if flag(said.get("linked")) => it.is_in(said),
            _ => it.stands(LinkedStanding::SignedOut),
        });
    }
    fn heard(it: &mut Helper<Self>, m: &Map) {
        let line: Json = m.clone().into();
        match word(m.get("ev")).as_str() {
            "linked" => return it.is_in(line),
            "qr" | "link_scanned" | "link_agreed" | "link_check" | "link_failed" => return it.code_is(m),
            "disconnected" => it.up = Some(false),
            "connected" => it.up = Some(true),
            ev if ev == "clone_wait" || ev.starts_with("voice_") => {
                // Whoever is in a call may have another picture by now.
                let person = if ev == "voice_avatar" { Some(&line) } else { m.get("person").filter(|_| ev == "voice_member") };
                if let Some(person) = person.filter(|_| it.account.is_ready()) {
                    it.hear(json!({"ev": "name", "id": person.get("id").cloned(), "avatar": person.get("avatar").cloned()}));
                }
                return it.network.other.push(m.clone());
            }
            _ => {}
        }
        let was_in = it.account.is_ready();
        it.hear(line);
        if was_in && !it.account.is_ready() {
            it.trouble = Some(LinkedTrouble::Removed);
        }
    }
    fn asked(it: &mut Helper<Self>, ask: Ask) {
        it.pass(ask.ticket, ask.op, ask.args.into());
    }
    fn forget(&mut self) {
        *self = Self { round: self.round, is_here: self.is_here, ..Self::default() };
    }
}

/// Those a sign-in can't do without that are not among `cookies`.
pub fn missing(service: LinkedService, cookies: &[(String, String)]) -> Vec<&'static str> {
    service.cookies().0.iter().filter(|name| !cookies.iter().any(|it| it.0 == **name)).copied().collect()
}

impl Helper<Accounts> {
    fn is_in(&mut self, said: Json) {
        self.signed_in(with(said.clone(), "ev", "linked"), &said);
        self.tell_here();
    }

    /// Signs in with the cookies of a browser. X wants its passcode of four digits too. `browser` is what that browser calls
    /// itself and the page it was at, where they are known. A workspace may be added to those that are signed in already,
    /// which stay so whatever becomes of it.
    pub fn sign_in(&mut self, now: i64, cookies: &[(String, String)], passcode: &str, browser: (&str, &str)) -> Result<(), LinkedRefusal> {
        self.now = now;
        let (service, code) = (self.account.service, units::trim(passcode));
        let wants_code = service == LinkedService::Twitter;
        if !missing(service, cookies).is_empty() || (wants_code && (code.len() != 4 || !code.bytes().all(|it| it.is_ascii_digit()))) {
            return Err(LinkedRefusal::Unfit);
        }
        let cookies = Json::Map(Map(cookies.iter().map(|(name, value)| (name.clone(), value.as_str().into())).collect()));
        let mut args = json!({"cookies": cookies}).into_map();
        for (key, one) in [("passcode", Some(code).filter(|_| wants_code)), ("agent", Some(browser.0)), ("site", Some(browser.1))] {
            put(&mut args, key, one.filter(|it| !it.is_empty()));
        }
        let mut args = Zeroizing::new(Json::Map(args));
        if self.account.is_ready() && service.has_workspaces() {
            (self.trouble, self.account.trouble) = (None, None);
            self.ask("sign_in", std::mem::replace(&mut *args, Json::Null), |it, answer| match answer {
                Ok(_) => it.hear(json!({"ev": "connected"})),
                Err(why) => {
                    it.trouble = Some(LinkedTrouble::Refused);
                    it.account.trouble = Some(why.refusal().1).filter(|it| !it.is_empty());
                    it.account.news.list = true;
                }
            });
        } else {
            self.begin_signing(move |it| {
                it.ask("sign_in", std::mem::replace(&mut *args, Json::Null), |it, answer| match answer {
                    Ok(said) => it.is_in(said),
                    Err(why) => it.not_in(LinkedTrouble::Refused, &why.refusal().1),
                });
            });
        }
        self.settle();
        Ok(())
    }

    /// Has a code made to sign in with, in place of one that is under way. It comes as [`LinkedSigning::link`].
    pub fn sign_in_by_code(&mut self, now: i64) {
        self.now = now;
        if self.account.is_ready() {
            return;
        }
        self.network.is_of_code = false;
        self.network.round += 1;
        let round = self.network.round;
        let is_this = move |it: &Self| it.network.round == round && it.signing.is_some();
        self.begin_signing(move |it| {
            if is_this(it) {
                it.ask("link", json!({"try": round}), move |it, answer| {
                    if let (Err(why), true) = (answer, is_this(it)) {
                        it.no_code(LinkedTrouble::Refused, &why.refusal().1);
                    }
                });
            }
        });
        self.settle();
    }
    /// The person left the code. One who has agreed to it already is signed in all the same.
    pub fn leave_code(&mut self, now: i64) {
        self.now = now;
        if std::mem::take(&mut self.network.is_of_code) {
            (self.trouble, self.account.trouble) = (None, None);
        }
        if self.signing.take().is_some() {
            self.account.news.list = true;
            self.ask("link_cancel", json!({}), |_, _| {});
            self.settle();
        }
    }
    fn no_code(&mut self, why: LinkedTrouble, words: &str) {
        self.not_in(why, words);
        self.network.is_of_code = true;
    }
    /// What the helper says of a sign-in with a code. Nothing of one that is over is taken.
    fn code_is(&mut self, m: &Map) {
        if m.get("try").and_then(Json::int) != Some(self.network.round) {
            return;
        }
        let Some(signing) = &mut self.signing else { return };
        let had = std::mem::replace(signing, LinkedSigning::begun());
        match word(m.get("ev")).as_str() {
            "qr" => signing.link = word(m.get("url")),
            "link_scanned" => signing.who = units::trim(&word(m.get("name"))).into(),
            "link_failed" => {
                // Another try may do harm: the service would only trust the account less.
                let is_over = m.get("again") == Some(&Json::Bool(false));
                self.no_code(if is_over { LinkedTrouble::Wait } else { LinkedTrouble::Refused }, units::trim(&word(m.get("error"))));
            }
            _ => (signing.who, signing.agreed, signing.page) = (had.who, true, word(m.get("url"))),
        }
    }

    /// Asks the helper for something the account has no part in: a call in a voice channel, or a server that is to be copied.
    /// It is answered in [`Accounts::answers`].
    pub fn ask_for(&mut self, now: i64, op: &str, args: Map) -> Result<i64, LinkedRefusal> {
        self.may_ask(now)?;
        let ticket = self.account.ticket();
        self.ask(op, args.into(), move |it, answer| it.network.answers.push((ticket, answer.map_err(|why| why.refusal().1))));
        self.settle();
        Ok(ticket)
    }
    /// The person came to this app, or left it. Slack shows them to be there while they are.
    pub fn is_here(&mut self, now: i64, on: bool) {
        (self.now, self.network.is_here) = (now, on);
        self.tell_here();
        self.settle();
    }
    fn tell_here(&mut self) {
        if self.account.is_ready() && self.account.service == LinkedService::Slack {
            self.ask("active", json!({"on": self.network.is_here}), |_, _| {});
        }
    }
}
