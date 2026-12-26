use super::check::*;
use super::cookies::{cookies_in, token_in};
use super::layout::{Group, Layout, Placed};
use super::links::Links;
use super::lists::{Blocked, list_with};
use super::message::file_number;
use super::shown::*;
use super::threads::{InThread, Threads};
use super::*;
use crate::json;
use crate::strangers::ScamSign;
use std::collections::BTreeMap;

/// What the Dart answered that did this before.
pub(super) fn recorded() -> Json {
    Json::read(include_str!("../../vectors/linked_v1.json")).unwrap()
}

impl Json {
    pub(crate) fn at(&self, place: usize) -> &Self {
        &self.list().unwrap()[place]
    }
    pub(crate) fn all(&self, key: &str) -> &[Self] {
        self.get(key).unwrap().list().unwrap()
    }
    /// A text at a place of a list; empty for none.
    pub(crate) fn says(&self, place: usize) -> &str {
        self.at(place).str().unwrap_or_default()
    }
    pub(crate) fn number(&self, place: usize) -> i64 {
        self.at(place).int().unwrap()
    }
    pub(crate) fn is(&self, place: usize) -> bool {
        self.at(place) == &Json::Bool(true)
    }
}

pub(super) fn texts(all: &[impl AsRef<str>]) -> Json {
    all.iter().map(|it| it.as_ref().to_owned()).collect::<Vec<_>>().into()
}
pub(super) fn or_null(one: Option<impl Into<Json>>) -> Json {
    one.map_or(Json::Null, Into::into)
}

#[test]
fn cookies_are_found_as_before() {
    for it in recorded().all("cookies") {
        let pasted = it.at(0).text().unwrap();
        let wanted: Vec<_> = it.at(1).list().unwrap().iter().filter_map(Json::str).collect();
        let found: Vec<Json> = cookies_in(&pasted, &wanted).into_iter().map(|(name, value)| json!([name, value])).collect();
        assert_eq!(Json::List(found), *it.at(2), "{pasted:?} {wanted:?}");
        assert_eq!(or_null(token_in(&pasted)), *it.at(3), "{pasted:?}");
    }
}

#[test]
fn the_human_check_asks_and_judges_as_before() {
    let recorded = recorded();
    let questions = recorded.all("questions");
    let asked = |it: &Json| question(it.says(0), it.says(1), it.number(2) as u32);
    for it in questions {
        let ours = asked(it);
        assert_eq!(format!("{:?}", ours.kind).to_lowercase(), it.says(3));
        assert_eq!((ours.text.as_str(), texts(&ours.answers)), (it.says(4), it.at(5).clone()));
    }
    let messages = recorded.all("messages");
    assert_eq!([asked(&questions[0]).message(false), asked(&questions[0]).message(true)], [0, 1].map(|at| messages[at].str().unwrap()));
    for it in recorded.all("words") {
        assert_eq!(texts(&plain_words(it.says(0))), *it.at(1), "{it}");
    }
    for it in recorded.all("passes") {
        assert_eq!(asked(&questions[it.number(0) as usize]).is_answered_by(it.says(1)), it.is(2), "{it}");
    }
}

/// A message by what the recording has of it.
struct Told<'a>(&'a Json);
impl InThread for Told<'_> {
    fn id(&self) -> &str {
        self.0.says(0)
    }
    fn at(&self) -> i64 {
        self.0.number(1)
    }
    fn from(&self) -> &str {
        self.0.says(2)
    }
    fn root(&self) -> Option<&str> {
        self.0.at(3).str().filter(|it| !it.is_empty() && *it != self.id())
    }
    fn is_broadcast(&self) -> bool {
        self.0.is(4)
    }
    fn told(&self) -> (u32, Option<i64>, Option<&str>) {
        (self.0.number(5) as u32, self.0.at(7).int(), self.0.at(6).list().unwrap().last().and_then(Json::str))
    }
}

#[test]
fn threads_are_told_apart_as_before() {
    let places = |all: &[usize]| Json::List(all.iter().map(|it| Json::Int(*it as i64)).collect());
    for it in recorded().all("threads") {
        let messages: Vec<_> = it.at(0).list().unwrap().iter().map(Told).collect();
        let threads = Threads::of(&messages);
        assert_eq!(places(&threads.chat), *it.at(1), "{it}");
        assert_eq!(places(&threads.strays), *it.at(2), "{it}");
        let replies: BTreeMap<_, _> = threads.replies.iter().map(|(root, all)| (root.clone(), places(all))).collect();
        let before: BTreeMap<_, _> = it.at(3).map().unwrap().0.iter().cloned().collect();
        assert_eq!(replies, before, "{it}");
        let lines = threads.lines(&messages);
        let place = |at: usize| Json::Int(at as i64);
        let lines = lines.into_iter().map(|it| json!([place(it.root), i64::from(it.count), or_null(it.last.map(place)), it.at, it.who]));
        assert_eq!(Json::List(lines.collect()), *it.at(4), "{it}");
    }
}

/// What a network does with what the check asks of it: brings messages, and sends, or fails at either.
fn go(
    check: &mut HumanCheck,
    now: i64,
    look: &Look,
    all: &mut BTreeMap<String, Vec<(bool, String)>>,
    [fetches, sends]: [bool; 2],
) -> Vec<(String, String)> {
    let mut sent = Vec::new();
    for errand in check.review(now, look) {
        let Errand::Fetch(chat) = errand else { panic!() };
        let said: Vec<_> = all.entry(chat.clone()).or_default().iter().map(|(mine, text)| Said { mine: *mine, text }).collect();
        if let Some(Errand::Say(to, text)) = check.fetched(look, &chat, Some(said.as_slice()).filter(|_| fetches)) {
            assert_eq!(to, chat);
            check.sent(look.network, &chat, sends);
            if sends {
                sent.push((chat, text));
            }
        }
    }
    sent
}

#[test]
fn the_human_check_holds_and_lets_in_as_before() {
    for (number, run) in recorded().all("checks").iter().enumerate() {
        let network = run.says(0);
        let mut check = HumanCheck::default();
        check.guard(network, "");
        let mut rows: Vec<LinkedChat> = Vec::new();
        let mut said = BTreeMap::<String, Vec<(bool, String)>>::new();
        let (mut friends, mut blocked, mut kept) = (Vec::new(), Vec::new(), String::new());
        let (mut groups, mut works) = (false, [true, true]);
        for (step, it) in run.at(1).list().unwrap().iter().enumerate() {
            let (what, id, now) = (it.says(0), it.says(1), it.number(3));
            let tries = said.get(id).map_or(0, |it| it.iter().filter(|it| it.0).count()) as u32;
            let mut put = |mine: bool, text: &str, at: i64| {
                said.entry(id.into()).or_default().push((mine, text.into()));
                rows.retain(|it| it.id != id);
                let is = |letter: char| id.starts_with(letter);
                let title = format!("N {id}");
                let row =
                    LinkedChat { title, at, said: text.into(), from_me: mine, group: is('g'), service: is('s'), stranger: !is('k'), ..chat(id) };
                rows.insert(0, row);
            };
            match what {
                "say" | "right" | "wrong" => put(false, it.says(2), now),
                "late" => put(false, it.says(2), 1_699_999_999_999),
                "mine" => put(true, it.says(2), now),
                "check" => {
                    put(true, &question(network, id, tries).message(tries > 0), now);
                }
                "let" => check.decide(network, id, true),
                "block" => {
                    blocked.push(id);
                    check.decide(network, id, false);
                }
                "friend" => friends.push(id),
                "groups" => groups = !groups,
                "fetches" => works[0] = !works[0],
                "sends" => works[1] = !works[1],
                _ => {}
            }
            let is_strange =
                |it: &LinkedChat| !it.id.starts_with("bot") && !friends.contains(&it.id.as_str()) && (network != "telegram" || it.stranger);
            let is_gone = |id: &str| blocked.contains(&id);
            let look = Look { network, chats: &rows, groups, is_strange: &is_strange, is_gone: &is_gone };
            let sent = go(&mut check, now, &look, &mut said, works);
            for (chat, text) in &sent {
                said.get_mut(chat).unwrap().push((true, text.clone()));
                let at = rows.iter().position(|it| it.id == *chat).unwrap();
                let row = LinkedChat { said: text.clone(), at: now, from_me: true, ..rows.remove(at) };
                rows.insert(0, row);
            }
            kept = check.changed().pop().map_or(kept, |it| it.1);
            let at = format!("run {number}, step {step}: {what} {id}\n{kept}");
            assert_eq!(texts(&sent.iter().map(|it| &it.0).collect::<Vec<_>>()), *it.at(4), "{at}");
            assert_eq!(super::runs::hash(&kept), it.number(5), "{at}");
        }
        // It is as it was once the app starts again.
        let mut again = HumanCheck::default();
        again.guard(network, &kept);
        assert!(check.chats(network).map(|it| (it.0, it.1.stand)).eq(again.chats(network).map(|it| (it.0, it.1.stand))));
    }
}

/// The host brings messages and sends, and much may happen meanwhile.
#[test]
fn the_human_check_asks_nobody_the_person_let_in_meanwhile() {
    let row = |id: &str| LinkedChat { at: 10, ..chat(id) };
    let look = |chats| Look { network: "signal", chats, groups: false, is_strange: &|_| true, is_gone: &|_| false };
    let mut check = HumanCheck::default();
    check.guard("signal", "");
    assert_eq!(check.review(1, &look(&[])), []);
    let rows = [row("a"), row("b"), row("c")];
    let fetch = ["a", "b", "c"].map(|it| Errand::Fetch(it.into()));
    assert_eq!(check.review(20, &look(&rows)), fetch);
    assert_eq!(check.review(21, &look(&rows)), [], "they are on their way");
    check.decide("signal", "a", true);
    assert_eq!(check.fetched(&look(&rows), "a", Some(&[])), None);
    assert_eq!(check.fetched(&look(&rows[..1]), "b", Some(&[])), None, "its chat is gone");
    // Messages that did not come are asked for again after a minute.
    assert_eq!((check.fetched(&look(&rows), "c", None), check.wake_at("signal")), (None, Some(60_020)));
    assert_eq!((check.review(60_019, &look(&rows)), check.review(60_020, &look(&rows))), (Vec::new(), vec![fetch[2].clone()]));
    let Some(Errand::Say(..)) = check.fetched(&look(&rows), "c", Some(&[])) else { panic!() };
    check.decide("signal", "c", false);
    check.sent("signal", "c", true);
    assert_eq!(check.chats("signal").map(|it| it.1.stand).collect::<Vec<_>>(), [CheckStand::Released, CheckStand::Blocked]);
    assert!(!check.holds("signal", "c") && check.guards("signal"));
    check.let_be("signal");
    assert!(!check.guards("signal") && check.chats("signal").next().is_none());
}

/// Its chat was taken for a conversation, by what this account's other device wrote.
#[test]
fn a_chat_that_another_device_asked_in_is_held() {
    let asked = |id: &str, said: String| LinkedChat { at: 10, from_me: true, said, ..chat(id) };
    let mut check = HumanCheck::default();
    check.guard("signal", r#"{"since":1,"known":["a","b"],"chats":{}}"#);
    let question = question("signal", "a", 0).message(false);
    let rows = [asked("a", question.clone()), asked("b", "hello".into())];
    let look = Look { network: "signal", chats: &rows, groups: false, is_strange: &|_| true, is_gone: &|_| false };
    assert_eq!(check.review(20, &look), [Errand::Fetch("a".into())]);
    assert_eq!(check.fetched(&look, "a", Some(&[Said { mine: false, text: "hi" }, Said { mine: true, text: &question }])), None);
    let stands = |check: &HumanCheck| check.chats("signal").map(|(id, it)| (id.clone(), it.stand)).collect::<Vec<_>>();
    assert_eq!(stands(&check), [("a".into(), CheckStand::Asked)]);
    // What was judged is not looked at again until something newer comes.
    let rows = [LinkedChat { at: 30, said: " ".into(), ..chat("a") }];
    let look = Look { chats: &rows, ..look };
    assert_eq!(check.review(40, &look).len(), 1);
    assert_eq!(check.fetched(&look, "a", Some(&[Said { mine: true, text: &question }, Said { mine: false, text: " " }])), None);
    assert_eq!(check.review(41, &look), []);
    // Asked three times there already: both answers were wrong.
    let mut check = HumanCheck::default();
    check.guard("signal", r#"{"since":1,"known":[],"chats":{}}"#);
    assert_eq!(check.review(20, &look).len(), 1);
    let sent = [0, 1, 2].map(|tries| super::check::question("signal", "a", tries).message(tries > 0));
    assert_eq!(check.fetched(&look, "a", Some(&sent.each_ref().map(|text| Said { mine: true, text }))), None);
    assert_eq!(stands(&check), [("a".into(), CheckStand::Failed)]);
}

#[test]
fn chats_are_linked_as_before() {
    let recorded = recorded();
    for run in recorded.all("links") {
        // The names of people come from a dice there, so they are told apart here by the order they came in.
        let mut links = Links::default();
        let mut names: Vec<(String, String)> = Vec::new();
        for (n, step) in run.list().unwrap().iter().enumerate() {
            let (address, other) = (step.says(1), step.says(2));
            let named =
                |names: &[(String, String)], theirs: &str| names.iter().find(|it| it.1 == theirs).map_or("nobody".to_owned(), |it| it.0.clone());
            let person = named(&names, step.says(3));
            let now = n as i64;
            match step.number(0) {
                0 | 1 => {
                    let ours = links.link(address, other, &format!("p{n}"), now);
                    names.retain(|it| it.0 != ours);
                    names.push((ours, step.says(4).into()));
                }
                2 => links.unlink(address, now),
                3 => links.separate(&person, now),
                4 => links.choose(&person, address, now),
                _ => {}
            }
            let after = step.at(5);
            let people = links.people();
            assert_eq!(people.len(), after.at(0).list().unwrap().len(), "{step}");
            for (at, (ours, chats)) in people.iter().enumerate() {
                assert_eq!(*ours, named(&names, after.at(0).at(at).says(0)));
                assert_eq!(texts(chats), *after.at(0).at(at).at(1), "{step}");
                assert_eq!(or_null(links.chosen(ours).map(|it| it.0)), *after.at(1).at(at), "{step}");
            }
            for (address, person) in
                ["telegram:1", "discord:2", "text:jo", "slack:T1-D1", "signal:x", "text:+1555"].iter().zip(after.at(2).list().unwrap())
            {
                assert_eq!(links.person_of(address).map(str::to_owned), person.str().map(|it| named(&names, it)), "{step}");
            }
            assert_eq!(Links::read(&links.text()).text(), links.text());
        }
    }
    for it in recorded.all("joined") {
        assert_eq!(Links::joined(it.says(0), it.says(1)), it.says(2));
        assert_eq!(Links::joined(it.says(1), it.says(0)), it.says(2));
    }
}

#[test]
fn a_workspace_is_arranged_as_before() {
    for run in recorded().all("layouts") {
        let placed = |it: &Json| Placed {
            id: it.says(0).into(),
            group: it.says(1).into(),
            group_name: it.says(2).into(),
            group_position: it.number(3),
            position: it.number(4),
            name: it.says(5).into(),
            voice: it.is(6),
        };
        let channels: Vec<_> = run.at(0).list().unwrap().iter().map(placed).collect();
        let steps = run.at(1).list().unwrap();
        let mut layout = Layout::read(&steps[0].at(2).to_string());
        for step in steps {
            let drawn = layout.arrange(&channels);
            if let Some(did) = step.at(0).list() {
                let (did, channel, group) = (step.at(0), did[1].str().unwrap(), did[2].str().unwrap());
                let (at, to, name) = (did.number(4) as usize, did.number(5) as usize, did.says(6));
                match did.number(0) {
                    0 | 1 => layout.move_channel(&drawn, channel, group, did.at(3).str()),
                    2 => layout.move_group(&drawn, group, at),
                    3 | 4 => layout.move_row(&drawn, to, at),
                    5 => layout.add_group(&drawn, &format!("own:{}", &name[5..]), name),
                    6 => layout.remove_group(group),
                    _ => layout.rename_group(group, &name.replace("Made", "Named")),
                }
            }
            let drawn = layout.arrange(&channels).into_iter().map(|Group { id, name, own, channels }| json!([id, name, own, channels]));
            assert_eq!(Json::List(drawn.collect()), *step.at(1), "{step}");
            let kept = Json::read(&layout.text()).unwrap_or(Layout::default().text().as_str().into());
            assert!(kept == *step.at(2) || layout.text().is_empty(), "{kept} {step}");
        }
    }
}

#[test]
fn scams_are_told_as_before() {
    let says = |it: &ScamSign| match it {
        ScamSign::Telegram => "calls itself Telegram",
        ScamSign::Hearts => "hearts and roses in the name",
        ScamSign::Dressed => "a name full of emoji",
        ScamSign::Romance => "a romance opener",
        ScamSign::Flirt => "a come-on from a stranger",
        ScamSign::Emoji => "a flirty emoji",
        ScamSign::Invest => "an investment pitch",
        ScamSign::Support => "a fake support or giveaway message",
        ScamSign::Money => "a money ask",
        ScamSign::Job => "a too-good job",
    };
    for it in recorded().all("scams") {
        let chat = LinkedChat {
            title: it.says(1).into(),
            said: it.says(2).into(),
            group: it.is(3),
            from_me: it.is(4),
            service: it.is(5),
            stranger: it.is(6),
            flag: it.at(7).str().map(Into::into),
            ..chat("1")
        };
        let ours = scam_of(it.says(0), &chat).map(|it| match it {
            Scam::Marked(words) => words,
            Scam::Pretends => "Pretends to be Telegram".into(),
            Scam::Signs(all) => format!("Looks like a scam: {}", all.iter().map(says).collect::<Vec<_>>().join(", ")),
        });
        assert_eq!(or_null(ours), *it.at(8), "{it}");
    }
}

fn chat(id: &str) -> LinkedChat {
    LinkedChat {
        id: id.into(),
        title: String::new(),
        at: 0,
        said: String::new(),
        kind: None,
        unread: 0,
        group: false,
        picture: None,
        from_me: false,
        muted: false,
        pinned: false,
        archived: false,
        invite: false,
        service: false,
        stranger: false,
        cold: false,
        flag: None,
    }
}

#[test]
fn lists_are_kept_as_before() {
    for run in recorded().all("lists") {
        let mut kept = [String::new(), String::new(), run.says(0).to_owned(), String::new()];
        for step in run.at(1).list().unwrap() {
            let what = step.at(0);
            if what.says(0) == "put" {
                kept[0] = list_with(&kept[0], what.says(1), what.is(2));
            } else {
                let mut blocked = Blocked::read(&kept[1], &kept[2], &kept[3]);
                match (what.says(0), what.list().unwrap().last() == Some(&Json::Bool(true))) {
                    ("block", true) => blocked.block(what.says(1), what.says(2)),
                    ("block", false) => blocked.unblock(what.says(1)),
                    (_, is_whole) => {
                        let there: Vec<_> = what.at(1).list().unwrap().iter().map(|it| (it.says(0).to_owned(), it.says(1).to_owned())).collect();
                        blocked.take(&there, is_whole);
                    }
                }
                let [who, names, seen] = blocked.texts();
                kept = [kept[0].clone(), who, names, seen];
            }
            let theirs = [1, 2, 3, 4].map(|at| step.says(at));
            assert_eq!([&kept[0], &kept[1], &kept[3]], [theirs[0], theirs[1], theirs[3]], "{step}");
            // Names that were never set, or make no sense, are none.
            assert_eq!(Blocked::read("", &kept[2], "").texts(), Blocked::read("", theirs[2], "").texts(), "{step}");
        }
        let people = Blocked::read(&kept[1], &kept[2], "").people();
        assert_eq!(texts(&people.into_iter().map(|it| it.1).collect::<Vec<_>>()), *run.at(2));
    }
}

#[test]
fn a_file_has_the_number_it_had_before() {
    for it in recorded().all("numbers") {
        assert_eq!(i64::from(file_number(it.at(0))), it.number(1), "{it}");
    }
}
