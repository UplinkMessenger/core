//! Signing in and starting over, from the first question to the last write. Each conversation has its own number.
//! The host runs a batch in order and returns the relay's words, a password key made aside, or a wake.
use super::afresh::{self, Afresh, Left, Now};
use super::backup::{Backup, Carried, Line, PasswordKey, Stretch};
use super::entry::{Do, Given, Here, Joining, Me, Opened, Renewal, Resuming, SignIn, Why};
use super::words::Words;
use crate::crypto::key_fits;
use crate::files::hex;
use crate::json::Json;
use crate::running::Core;
use crate::time::{MINUTE, day};
use crate::wire::{Book, In, Out, Put, Shape, Shaped, Take};
use crate::{calls, names, wire};
use zeroize::Zeroizing;

names! {
    pub enum EntryAct {
        Ask, Stretch, Wait, Choose, Secret, Become, Take, Turn, Opened, Done, WipeInbox,
        SwitchKeys, Moved, Tell, Unanswered, Refused, Nobody, NeedsCode, NeedsApproval, MustWait,
        WrongPassword, Unreadable, NotListed, BadWords, NeedsPassword, SameWords, WrongAccount,
    }
}

/// Text that goes back to the device and is never printed.
#[derive(Clone, PartialEq, Default)]
pub struct Private(Zeroizing<String>);

impl std::fmt::Debug for Private {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("…")
    }
}
impl Shaped for Private {
    fn shape(book: &mut Book) -> Shape {
        String::shape(book)
    }
}
impl Put for Private {
    fn put(&self, out: &mut Out) {
        self.0.put(out);
    }
}
impl<'a> Take<'a> for Private {
    fn take(from: &mut In<'a>) -> Option<Self> {
        Some(Self(String::take(from)?.into()))
    }
}

wire! {
    pub struct EntryDevice {
        pub by: String,
        pub name: String,
        pub platform: String,
        pub hub: String,
        pub computer: bool,
    }
    /// The order in a batch matters. Ask, stretch and wait are answered before the next batch.
    pub struct EntryStep {
        pub act: EntryAct,
        pub name: String,
        pub value: Private,
        pub key: Option<Private>,
        pub sealed: Option<String>,
        pub number: Option<i64>,
        pub yes: bool,
    }
    pub struct RecoveryHere {
        pub address: String,
        pub device: String,
        pub id: String,
    }
    pub struct RecoveryTold {
        pub names: Vec<String>,
        pub told: i64,
        pub total: i64,
    }
    pub struct AccountWords {
        pub words: Private,
        pub address: String,
    }
}

impl EntryDevice {
    pub(super) fn me(self) -> Me {
        Me { by: self.by, name: self.name, platform: self.platform, hub: self.hub }
    }
    fn here(self) -> Here {
        Here { keeps_words: self.platform != "web", is_computer: self.computer && self.platform != "web", me: self.me(), ..Here::default() }
    }
}
impl RecoveryHere {
    fn now(&self) -> Now<'_> {
        Now { address: &self.address, device: &self.device, id: &self.id }
    }
}

impl EntryStep {
    fn new(act: EntryAct) -> Self {
        Self { act, name: String::new(), value: Private::default(), key: None, sealed: None, number: None, yes: false }
    }
    fn with(act: EntryAct, value: impl Into<Zeroizing<String>>) -> Self {
        Self { value: Private(value.into()), ..Self::new(act) }
    }
    fn only(act: EntryAct) -> Vec<Self> {
        vec![Self::new(act)]
    }
    fn opened(opened: Opened) -> Self {
        Self {
            name: opened.backup.words().keys().address().to_owned(),
            key: opened.password.map(|key| Private(key.text())),
            sealed: opened.sealed,
            ..Self::with(EntryAct::Opened, opened.backup.json().secret())
        }
    }
    fn no(why: Why) -> Self {
        use EntryAct::*;
        match why {
            Why::Unanswered => Self::new(Unanswered),
            Why::Refused(words) => Self::with(Refused, words),
            Why::Nobody => Self::new(Nobody),
            Why::NeedsCode { approves, sent } => Self { yes: approves, number: Some(i64::from(sent)), ..Self::new(NeedsCode) },
            Why::NeedsApproval { request, code, online } => Self { name: request, number: online, ..Self::with(NeedsApproval, code) },
            Why::MustWait(until) => Self { number: Some(until), ..Self::new(MustWait) },
            Why::WrongPassword => Self::new(WrongPassword),
            Why::Unreadable => Self::new(Unreadable),
            Why::NotListed => Self::new(NotListed),
        }
    }
    fn step(step: Do, now: i64) -> Self {
        use EntryAct::*;
        match step {
            Do::Ask(ask) => Self::with(Ask, ask.secret()),
            Do::Stretch(key) => Self::with(Stretch, key.settings_text()),
            Do::Wait(at) => Self { number: Some(at.saturating_sub(now)), ..Self::new(Wait) },
            Do::WipeInbox => Self::new(WipeInbox),
            Do::Choose(name, value) => Self { name: name.into(), ..Self::with(Choose, value) },
            Do::Keep(name, value) => Self { name: name.into(), ..Self::with(Secret, value) },
            Do::Become(identity) => Self::with(Become, hex(&identity)),
            Do::Take(_) => Self::new(Take),
            Do::Turn { to, moved } => Self { name: to, yes: moved, ..Self::new(Turn) },
            Do::Opened(it) => Self::opened(*it),
            Do::Done { again } => Self { yes: again, ..Self::new(Done) },
            Do::Not(why) => Self::no(why),
        }
    }
}

pub(super) enum Entry {
    Sign(SignIn),
    Join(Joining),
    Resume(Resuming),
    Renew(Renewal, bool),
    Over(Afresh, RecoveryHere),
}

fn give(core: &mut Core, work: u32, entry: Entry, steps: Vec<Do>) -> Vec<EntryStep> {
    if steps.iter().any(|it| matches!(it, Do::Ask(_) | Do::Wait(_) | Do::Stretch(_))) {
        core.account.entries.insert(work, entry);
    }
    steps.into_iter().map(|it| EntryStep::step(it, core.now)).collect()
}

fn join(core: &mut Core, work: u32, mut joining: Joining) -> Vec<EntryStep> {
    let steps = joining.todo();
    give(core, work, Entry::Join(joining), steps)
}

fn carried(text: &str) -> Option<Carried> {
    let it = Zeroizing::new(Json::read(text)?);
    let one = |key| it.get(key).cloned().unwrap_or_else(|| Json::List(vec![])).into();
    Some(Carried {
        username: it.get_text("u").unwrap_or_default(),
        name: it.get_text("n").unwrap_or_default().into(),
        bio: it.get_text("b").unwrap_or_default().into(),
        lists_key: it.get_text("k").unwrap_or_default().into(),
        friends: one("f"),
        circles: one("c"),
    })
}

fn over(core: &mut Core, work: u32, mut it: Afresh, here: RecoveryHere) -> Vec<EntryStep> {
    let mut out = vec![];
    for step in it.todo() {
        match step {
            afresh::Do::Keep(value) => out.push(Do::Keep(afresh::KEPT, value)),
            afresh::Do::Ask(ask) => out.push(Do::Ask(ask)),
            afresh::Do::Step(step) => out.push(step),
            afresh::Do::Switch => {
                let mut steps: Vec<_> = out.into_iter().map(|step| EntryStep::step(step, core.now)).collect();
                steps.push(EntryStep::new(EntryAct::SwitchKeys));
                core.account.entries.insert(work, Entry::Over(it, here));
                return steps;
            }
            afresh::Do::Moved(moved) => {
                let mut steps: Vec<_> = out.into_iter().map(|step| EntryStep::step(step, core.now)).collect();
                steps.push(EntryStep::with(EntryAct::Moved, moved.to_json().to_string()));
                if let Some([old, new]) = it.files() {
                    steps.push(EntryStep { key: Some(Private(hex(&new).into())), ..EntryStep::with(EntryAct::Tell, hex(&old)) });
                    core.account.entries.insert(work, Entry::Over(it, here));
                }
                return steps;
            }
            afresh::Do::Tell => {}
        }
    }
    give(core, work, Entry::Over(it, here), out)
}

calls! {
    now {
        /// Twelve new words to confirm, and the address they make.
        pub fn account_draft() -> AccountWords {
            let words = Words::new();
            AccountWords { words: Private(words.text().to_owned().into()), address: words.keys().address().to_owned() }
        }
        pub fn account_address(words: &str) -> Option<String> {
            Some(Words::read(words)?.keys().address().to_owned())
        }
        pub fn account_holds(profile: &str) -> String {
            carried(profile).map(|it| it.holds()).unwrap_or_default()
        }
        pub fn account_take_due(last: i64, now: i64) -> bool {
            now.saturating_sub(last) >= 10 * MINUTE
        }
        pub fn account_renew_due(last: &str, now: i64) -> bool {
            day(now) != last
        }
    }
    aside {
        /// A password key, for a new copy or with the settings the sign-in asked for.
        pub fn account_stretch(password: &str, settings: Option<&str>) -> Option<Private> {
            let stretch = match settings {
                Some(text) => Stretch::read(&Json::read(text)?)?,
                None => Stretch::new(),
            };
            Some(Private(stretch.work(password).text()))
        }
        /// Opens the locally kept copy, for example to show the words.
        pub fn account_unlock(password: &str, copy: &str, address: &str) -> Option<EntryStep> {
            let key = Stretch::read(&Json::read(copy)?)?.work(password);
            let backup = Backup::open_with_password(copy, &key, address)?;
            Some(EntryStep::opened(Opened { backup, sealed: None, password: Some(key) }))
        }
        pub fn account_kept_copy(words: &str, address: &str, copy: &str) -> Option<Private> {
            let keys = Words::read(words)?.keys();
            if keys.address() != address { return None; }
            Some(Private(Backup::open_with_words(copy, &keys)?.json().secret()))
        }
    }
    turn {
        pub fn account_make(core: &mut Core, work: u32, device: EntryDevice, words: &str, identity: Option<&[u8]>, profile: &str, key: &str) -> Vec<EntryStep> {
            let Some(words) = Words::read(words) else { return EntryStep::only(EntryAct::BadWords) };
            let Some((with, key)) = carried(profile).zip(PasswordKey::read(key)) else { return EntryStep::only(EntryAct::Unreadable) };
            if identity.is_some_and(|it| !key_fits(it)) { return EntryStep::only(EntryAct::Unreadable); }
            join(core, work, Joining::make(&words, identity, with, key, device.here(), core.now))
        }

        pub fn account_password(core: &mut Core, work: u32, device: EntryDevice, username: &str, code: Option<String>, number: Option<String>, approve: bool, text: bool) -> Vec<EntryStep> {
            let given = Given { username: username.into(), code, number, approve, text };
            let (it, step) = SignIn::with_password(given, device.me());
            give(core, work, Entry::Sign(it), vec![step])
        }
        pub fn account_words(core: &mut Core, work: u32, device: EntryDevice, words: &str) -> Vec<EntryStep> {
            let Some(words) = Words::read(words) else { return EntryStep::only(EntryAct::BadWords) };
            let (it, step) = SignIn::with_words(words, device.me(), core.now);
            give(core, work, Entry::Sign(it), vec![step])
        }
        pub fn account_join(core: &mut Core, work: u32, device: EntryDevice, backup: &str, sealed: Option<String>, key: Option<&str>, was: Option<&[u8]>, paired: bool, friends: bool, moved: bool) -> Vec<EntryStep> {
            let Some(backup) = Backup::read(backup) else { return EntryStep::only(EntryAct::Unreadable) };
            let was = was.filter(|it| !paired && !friends && key_fits(it)).map(|it| it.to_vec().into());
            let here = Here { was, moved, ..device.here() };
            let opened = Opened { backup, sealed, password: key.and_then(PasswordKey::read) };
            let Some(it) = Joining::finish(opened, None, here, core.now) else { return EntryStep::only(EntryAct::NeedsPassword) };
            join(core, work, it)
        }
        pub fn account_resume(core: &mut Core, work: u32, words: &str, device: &str, identity: &[u8], by: &str) -> Vec<EntryStep> {
            let Some(words) = Words::read(words) else { return vec![] };
            let (it, step) = Resuming::new(&words, device, identity.to_vec().into(), by);
            give(core, work, Entry::Resume(it), vec![step])
        }
        /// Seals this device's profile under a new password, or joins it with the relay's copy.
        pub fn account_renew(core: &mut Core, work: u32, device: EntryDevice, address: &str, backup: &str, key: &str, password: bool, lists: bool) -> Vec<EntryStep> {
            let Some((backup, key)) = Backup::read(backup).zip(PasswordKey::read(key)) else { return EntryStep::only(EntryAct::Unreadable) };
            if backup.words().keys().address() != address { return EntryStep::only(EntryAct::WrongAccount); }
            let (it, step) = if password { Renewal::with_password(backup, key, &device.by, device.platform != "web", core.now) }
                else { Renewal::again(backup, key, &device.by, core.now) };
            give(core, work, Entry::Renew(it, lists), vec![step])
        }
        /// The reply to a relay question. No answer is different from a refusal.
        pub fn entry_heard(core: &mut Core, work: u32, answer: Option<&str>) -> Vec<EntryStep> {
            let answer = answer.and_then(Json::read);
            let Some(mut it) = core.account.entries.remove(&work) else { return EntryStep::only(EntryAct::Unreadable) };
            let now = core.now;
            let steps = match &mut it {
                Entry::Sign(sign) => vec![sign.heard(answer.as_ref(), now)],
                Entry::Join(joining) => { joining.heard(answer.as_ref(), now); joining.todo() }
                Entry::Resume(resume) => resume.heard(answer.as_ref(), now),
                Entry::Renew(renew, lists) => renew.heard(answer.as_ref(), *lists, |line, value| match line {
                    Line::Friend => core.people.takes_back(value),
                    Line::Circle => value.get_str("s").is_some_and(|seed| !core.circles.left_since(seed, 0)),
                }, now),
                Entry::Over(_, _) => {
                    let Entry::Over(mut it, here) = it else { unreachable!() };
                    it.heard(answer.as_ref(), here.now(), now);
                    return over(core, work, it, here);
                }
            };
            give(core, work, it, steps)
        }
        pub fn entry_stretched(core: &mut Core, work: u32, key: &str) -> Vec<EntryStep> {
            let Some((Entry::Sign(mut it), key)) = core.account.entries.remove(&work).zip(PasswordKey::read(key)) else { return EntryStep::only(EntryAct::Unreadable) };
            let step = it.stretched(key);
            give(core, work, Entry::Sign(it), vec![step])
        }
        pub fn entry_awake(core: &mut Core, work: u32) -> Vec<EntryStep> {
            let Some(Entry::Join(mut it)) = core.account.entries.remove(&work) else { return EntryStep::only(EntryAct::Unreadable) };
            it.tick(core.now);
            join(core, work, it)
        }
        /// Abandons an unfinished operation, including its keys.
        pub fn entry_cancel(core: &mut Core, work: u32) { core.account.entries.remove(&work); }

        pub fn recovery_make(core: &mut Core, work: u32, here: RecoveryHere, identity: &[u8], words: &str, next: &str, key: &str) -> Vec<EntryStep> {
            let Some(((words, next), key)) = Words::read(words).zip(Words::read(next)).zip(PasswordKey::read(key)) else { return EntryStep::only(EntryAct::Unreadable) };
            let from = Left { words: &words, identity, address: &here.address, device: &here.device };
            match Afresh::begin(from, &next, &key, core.now) {
                Ok(it) => over(core, work, it, here),
                Err(afresh::Not::SameWords) => EntryStep::only(EntryAct::SameWords),
                Err(afresh::Not::Unreadable) => EntryStep::only(EntryAct::Unreadable),
            }
        }
        pub fn recovery_continue(core: &mut Core, work: u32, here: RecoveryHere, kept: &str, start: bool) -> Vec<EntryStep> {
            let mut it = Afresh::open(kept, here.now(), core.now);
            if !start { it.tick(here.now(), core.now); }
            over(core, work, it, here)
        }
        pub fn recovery_switch(core: &mut Core, work: u32, device: EntryDevice, profile: &str) -> Vec<EntryStep> {
            let Some((Entry::Over(mut it, here), with)) = core.account.entries.remove(&work).zip(carried(profile)) else { return EntryStep::only(EntryAct::Unreadable) };
            it.switch(with, device.here(), &here.device, core.now);
            over(core, work, it, here)
        }
        pub fn recovery_told(core: &mut Core, work: u32, friends: RecoveryTold, circles: RecoveryTold, computers: bool, files: &str, copied: bool) -> Vec<EntryStep> {
            let Some(Entry::Over(mut it, here)) = core.account.entries.remove(&work) else { return EntryStep::only(EntryAct::Unreadable) };
            let counts = |t: RecoveryTold| (t.names, t.told, t.total);
            it.report(counts(friends), counts(circles), computers, (super::outside::object(files), copied), core.now);
            over(core, work, it, here)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::running::tests::Device;

    fn device() -> EntryDevice {
        EntryDevice { by: "phone".into(), platform: "ios".into(), name: "Phone".into(), hub: String::new(), computer: false }
    }

    #[test]
    fn only_the_number_is_written_before_listing() {
        let mut runner = Device::new([]);
        let words = Words::new();
        let key = Stretch::new().work_quickly().text();
        let steps = runner.turn(|core| account_make(core, 1, device(), words.text(), None, "{}", &key));
        assert_eq!(steps[0].act, EntryAct::Ask);
        let steps = runner.turn(|core| entry_heard(core, 1, Some("{}")));
        assert_eq!(steps.len(), 2);
        assert_eq!(steps[0].name, super::super::entry::DEVICE);
        assert_eq!(steps[1].act, EntryAct::Ask);
        let steps = runner.turn(|core| entry_heard(core, 1, None));
        assert_eq!(steps[0].act, EntryAct::Wait);
        let steps = runner.turn(|core| entry_awake(core, 1));
        assert_eq!(steps[0].act, EntryAct::Ask);
        let steps = runner.turn(|core| entry_heard(core, 1, Some("{}")));
        assert_eq!(steps[0].name, super::super::entry::WORDS);
        assert_eq!(steps.last().unwrap().act, EntryAct::Done);
        assert!(runner.core.account.entries.is_empty());
    }

    #[test]
    fn replies_are_for_one_sign_in_only() {
        let mut runner = Device::new([]);
        for work in [1, 2] {
            runner.turn(|core| account_password(core, work, device(), "maya", None, None, false, false));
        }
        runner.turn(|core| entry_cancel(core, 1));
        let answer = Some(r#"{"phone":true,"approve":true}"#);
        let first = runner.turn(|core| entry_heard(core, 1, answer));
        let second = runner.turn(|core| entry_heard(core, 2, answer));
        assert_eq!(first[0].act, EntryAct::Unreadable);
        assert_eq!(second[0].act, EntryAct::NeedsCode);
        assert!(second[0].yes);
        assert!(runner.core.account.entries.is_empty());
    }
}
