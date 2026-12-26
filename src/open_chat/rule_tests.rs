//! What has to stay so, each in a few words, and what a hostile text or an odd clock must not do.
use super::going::{Asks, Back, Chat, Device, Left, Next, NoWay, Step, What, give_back, next_chat, way};
use super::later::{Do, Later, PLANNED};
use super::rows::{Kind, News, Reaction, Row, Rows, Said, Stage, Status};
use super::words::{self, Effect, Forms, Quote};
use crate::time::{DAY, MINUTE};

const NOW: i64 = 1_750_000_000_000;

/// A friend's message, as many seconds after [`NOW`] as its number.
fn theirs(number: i64, words: &str) -> Said {
    let at = NOW + number * 1000;
    Said {
        key: number.to_string(),
        at,
        day: at.div_euclid(DAY) as i32,
        who: "@maya".into(),
        via: String::new(),
        flat: false,
        stage: Stage::Came,
        words: words.into(),
        files: false,
        line: false,
        read: true,
        edited: false,
        reactions: vec![],
    }
}
fn mine(number: i64, words: &str) -> Said {
    Said { stage: Stage::Sent, ..theirs(number, words) }
}
fn chat(all: Vec<Said>) -> Rows {
    let mut rows = Rows::new(Kind::Friend, true);
    rows.change(all, &[], NOW + DAY);
    rows
}
fn keys(rows: &Rows) -> Vec<&str> {
    rows.rows().map(|it| it.key.as_str()).collect()
}
fn row<'a>(rows: &'a Rows, key: &str) -> &'a Row {
    rows.rows().find(|it| it.key == key).unwrap()
}

#[test]
fn a_row_keeps_its_key_when_its_message_was_sent() {
    let mut rows = chat(vec![theirs(1, "Hi")]);
    let sending = |number, words| Said { key: format!("sending {number}"), stage: Stage::Sending, ..mine(number, words) };
    rows.send(sending(10, "Yes"));
    rows.send(sending(11, "Yes"));
    assert_eq!(keys(&rows), ["sending 11", "sending 10", "1"]);
    assert_eq!(row(&rows, "sending 11").look.status, Some(Status::Time));
    let news = rows.change(vec![mine(12, "Yes"), mine(13, "Yes")], &[], NOW + 13_000);
    assert_eq!(news.settled, ["sending 10", "sending 11"]);
    assert_eq!(keys(&rows), ["sending 11", "sending 10", "1"]);
    assert_eq!(rows.rows().map(|it| it.said.key.as_str()).collect::<Vec<_>>(), ["13", "12", "1"]);
    // It keeps it when more is told of it, and when it is dated anew.
    rows.change(vec![Said { stage: Stage::Read, ..mine(12, "Yes") }, Said { at: NOW + 14_000, ..mine(13, "Yes") }], &[], NOW);
    assert_eq!(keys(&rows), ["sending 11", "sending 10", "1"]);
}

#[test]
fn one_that_is_not_heard_of_is_given_up() {
    let mut rows = chat(vec![mine(0, "Yes")]);
    rows.send(Said { key: "words".into(), stage: Stage::Sending, ..mine(1, "Yes") });
    rows.send(Said { key: "files".into(), stage: Stage::Sending, files: true, ..mine(2, "Yes") });
    // One that was here before is none that was sent now, nor is one without the files.
    assert_eq!(rows.wake(), Some(NOW + 1000 + 2 * MINUTE + 1));
    assert_eq!(rows.change(vec![], &[], NOW + 1000 + 2 * MINUTE), News::default());
    assert_eq!(rows.change(vec![], &[], NOW + 1001 + 2 * MINUTE).settled, ["words"]);
    assert_eq!(rows.wake(), Some(NOW + 2001 + 5 * MINUTE));
    assert_eq!(rows.change(vec![mine(3, "Yes")], &[], NOW + 3 * MINUTE).settled, Vec::<String>::new());
    assert_eq!(rows.change(vec![], &["files"], NOW + 3 * MINUTE), News::default());
    assert_eq!((keys(&rows), rows.wake()), (vec!["3", "0"], None));
}

#[test]
fn only_rows_that_changed_have_a_new_number() {
    let mut rows = chat((0..50).map(|it| theirs(it * 600, &format!("Message {it}"))).collect());
    let greatest = |rows: &Rows| rows.rows().map(|it| it.rev).max().unwrap();
    let changed = |rows: &Rows, since| rows.rows().filter(|it| it.rev > since).map(|it| it.key.clone()).collect::<Vec<_>>();
    let since = greatest(&rows);
    rows.change(vec![theirs(600, "Message 1")], &[], NOW);
    assert_eq!(changed(&rows, since), Vec::<String>::new());
    // One more, a reaction to an old one, and one that is gone touch the rows they are about and those beside them.
    rows.change(vec![theirs(49 * 600 + 1, "One more")], &[], NOW);
    assert_eq!(changed(&rows, since), ["29401", "29400"]);
    let since = greatest(&rows);
    rows.change(vec![mine(40_000, "Loved “Message 7”")], &[], NOW);
    assert_eq!(changed(&rows, since), ["4200"]);
    let since = greatest(&rows);
    rows.change(vec![], &["40000"], NOW);
    assert_eq!((changed(&rows, since), row(&rows, "4200").look.reactions.len()), (vec!["4200".to_string()], 0));
    let since = greatest(&rows);
    rows.change(vec![Said { read: false, ..theirs(1200, "Message 2") }], &[], NOW);
    assert_eq!(changed(&rows, since), ["1200"]);
}

#[test]
fn what_is_put_on_a_message_is_nowhere_else() {
    let tip = |on: &str| words::tip_text(5, on, &"a".repeat(32));
    let edited = Said { edited: true, ..mine(1, "At eight") };
    let rows = chat(vec![edited, mine(2, "Correction: At eight"), theirs(3, "Liked “At eight”"), theirs(4, &tip("At eight"))]);
    let look = &row(&rows, "1").look;
    assert_eq!((keys(&rows), look.corrected, look.reactions.len(), look.tips.len()), (vec!["1"], true, 1, 1));
    // What it is about is not here, or is itself put on another: each stays to be read.
    let rows =
        chat(vec![theirs(1, "Hi"), mine(2, "Loved “Hi”"), theirs(3, &tip("Loved “Hi”")), theirs(4, "Loved “Bye”"), mine(5, "Correction: Bye")]);
    assert_eq!(keys(&rows), ["5", "4", "3", "1"]);
    // One paid tip counts once, however often it is said.
    let rows = chat(vec![theirs(1, "Hi"), theirs(2, "Bye"), theirs(3, &tip("Hi")), theirs(4, &tip("Bye"))]);
    assert_eq!((row(&rows, "1").look.tips.len(), row(&rows, "2").look.tips.len(), rows.rows().count()), (1, 0, 2));
    // A tip's words under a picture are a message; only a friend by username is tipped.
    let rows = chat(vec![theirs(1, "Hi"), Said { files: true, ..theirs(2, &tip("Hi")) }]);
    assert_eq!(keys(&rows), ["2", "1"]);
    let mut rows = Rows::new(Kind::Texts, true);
    rows.change(vec![theirs(1, "Hi"), theirs(2, &tip("Hi"))], &[], NOW);
    assert_eq!(keys(&rows), ["2", "1"]);
    // In a chat of a network, and where the person wants no reactions put on messages, a text is a text.
    for (kind, folds) in [(Kind::Network, true), (Kind::Space, true), (Kind::Thread, true), (Kind::Friend, false)] {
        let mut rows = Rows::new(kind, folds);
        rows.change(vec![theirs(1, "Hi"), theirs(2, "Loved “Hi”")], &[], NOW);
        assert_eq!(rows.rows().count(), 2);
    }
}

#[test]
fn a_message_is_looked_for_among_the_400_before() {
    let far = |between: i64| {
        let more = (2..between + 2).map(|it| theirs(it, "More"));
        chat([theirs(1, "Hi")].into_iter().chain(more).chain([theirs(between + 2, "Loved “Hi”")]).collect()).rows().count() as i64 - between
    };
    assert_eq!((far(399), far(400)), (1, 2));
}

#[test]
fn a_person_has_one_reaction_of_a_kind() {
    let from = |number, who: &str, words: &str| Said { who: who.into(), ..theirs(number, words) };
    let given = |all: Vec<Said>| {
        let rows = chat([theirs(1, "Hi")].into_iter().chain(all).collect());
        rows.rows().last().unwrap().look.reactions.iter().map(|it| format!("{} {}", it.emoji, it.by)).collect::<Vec<_>>()
    };
    assert_eq!(given(vec![from(2, "+15550100199", "Loved “Hi”"), from(3, "555 010 0199", "Loved “Hi”")]), ["❤️ 555 010 0199"]);
    assert_eq!(given(vec![from(2, "+15550100199", "Loved “Hi”"), from(3, "5550100199", "Removed a heart from “Hi”")]), Vec::<String>::new());
    // Names with the same digits are two people.
    assert_eq!(given(vec![from(2, "@ann24", "Loved “Hi”"), from(3, "@ben24", "Loved “Hi”")]), ["❤️ @ann24", "❤️ @ben24"]);
    assert_eq!(given(vec![from(2, "@ann", "Loved “Hi”"), mine(3, "Loved “Hi”"), mine(4, "Liked “Hi”")]), ["❤️ @ann", "❤️ ", "👍 "]);
}

#[test]
fn an_effect_plays_once() {
    let opened = |all| {
        let mut rows = Rows::new(Kind::Friend, true);
        let news = rows.change(all, &[], NOW + 5000);
        (rows, news)
    };
    // As the chat is opened only a reaction plays that just came, and no message.
    let (mut rows, news) = opened(vec![theirs(1, "Congrats"), theirs(2, "Reacted 🎈 to “Congrats”")]);
    assert_eq!((news.play, news.fresh), (vec![(Effect::Balloons, "Congrats".into())], None));
    assert_eq!(rows.change(vec![theirs(3, "Removed 🎈 from “Congrats”")], &[], NOW + 5000), News::default());
    assert_eq!(rows.change(vec![theirs(4, "Reacted 🎈 to “Congrats”")], &[], NOW + 5000), News::default());
    let news = rows.change(vec![mine(5, "wow (sent with Slam effect)")], &[], NOW + 5000);
    assert_eq!((news.play, news.fresh), (vec![(Effect::Wow, "wow".into())], Some("5".into())));
    // Not again for the one before a message that is deleted, for one that failed, or for a line that is none.
    assert_eq!(rows.change(vec![theirs(6, "Hi")], &[], NOW).fresh, Some("6".into()));
    assert_eq!(rows.change(vec![], &["6"], NOW), News::default());
    assert_eq!(rows.change(vec![Said { stage: Stage::Failed, ..mine(7, "wow") }], &[], NOW), News::default());
    assert_eq!(rows.change(vec![Said { line: true, ..theirs(8, "Ann called the group wow") }], &[], NOW), News::default());
    // An older one read in later, and a reaction of a while ago, play nothing.
    assert_eq!(rows.change(vec![theirs(0, "Boo")], &[], NOW), News::default());
    let (_, news) = opened(vec![theirs(1, "Hi"), theirs(-41, "Hi"), theirs(-40, "Reacted 🎈 to “Hi”")]);
    assert_eq!(news.play, [(Effect::Balloons, "Hi".into())]);
    let (_, news) = opened(vec![theirs(-42, "Hi"), theirs(-41, "Reacted 🎈 to “Hi”")]);
    assert_eq!(news.play, []);
}

#[test]
fn the_new_messages_begin_where_they_did_as_it_was_first_read() {
    let unread = |number, words: &str| Said { read: false, ..theirs(number, words) };
    let mut rows = Rows::new(Kind::Texts, true);
    let line = Said { line: true, ..unread(2, "Missed call") };
    rows.change(vec![theirs(1, "Hi"), line, unread(3, "Loved “Hi”"), unread(4, "There?"), unread(5, "?")], &[], NOW);
    let new = |rows: &Rows| rows.rows().filter(|it| it.look.new).map(|it| it.key.clone()).collect::<Vec<_>>();
    assert_eq!(new(&rows), Vec::<String>::new());
    assert!(rows.read());
    assert_eq!(new(&rows), ["4"]);
    rows.change(vec![theirs(4, "There?"), theirs(5, "?"), unread(6, "Hey")], &[], NOW);
    assert!(rows.read());
    assert_eq!(new(&rows), ["4"]);
    let mut rows = Rows::new(Kind::Texts, true);
    rows.change(vec![mine(1, "Hi")], &[], NOW);
    assert!(!rows.read());
    rows.change(vec![unread(2, "Hi")], &[], NOW);
    assert!(rows.read());
    assert_eq!(new(&rows), Vec::<String>::new());
}

#[test]
fn how_long_one_person_goes_on() {
    let day = |it: Said, day| Said { day, ..it };
    let goes_on = |kind, flat, after: i64, other_day: bool| {
        let first = day(Said { flat, ..theirs(0, "a") }, 1);
        let next = day(Said { flat, key: "next".into(), at: NOW + after, ..theirs(0, "b") }, if other_day { 2 } else { 1 });
        let mut rows = Rows::new(kind, true);
        rows.change(vec![first, next], &[], NOW);
        !row(&rows, "next").look.first
    };
    let longest = [
        (Kind::Texts, false, 3 * MINUTE - 1, true),
        (Kind::Friend, true, 3 * MINUTE - 1, true),
        (Kind::Network, false, 11 * MINUTE - 1, false),
        (Kind::Network, true, 5 * MINUTE, true),
        (Kind::Thread, true, 5 * MINUTE - 1, false),
        (Kind::Space, true, 5 * MINUTE, true),
    ];
    for (kind, flat, most, one_day) in longest {
        assert_eq!((goes_on(kind, flat, most, false), goes_on(kind, flat, most + 1, false)), (true, false), "{kind:?} {flat}");
        assert_eq!(goes_on(kind, flat, 1, true), !one_day, "{kind:?} {flat}");
    }
}

/// Whatever is told in whatever order, the rows are those of a chat that is opened with the same messages.
#[test]
fn rows_changed_bit_by_bit_are_those_made_at_once() {
    let mut next = numbers(7);
    for round in 0..100 {
        let kind = [Kind::Friend, Kind::Friend, Kind::Network][round % 3];
        let mut rows = Rows::new(kind, true);
        let mut all: Vec<Said> = Vec::new();
        for _ in 0..25 {
            let mut put = Vec::new();
            for _ in 0..next(4) {
                let number = next(40) as i64;
                let at = NOW + [number, number, next(60) as i64][next(3)] * 7000;
                let to = ["one", "two", "“one”", "Loved “one”"][next(4)];
                let words = match next(9) {
                    0 | 1 => to.into(),
                    2 | 3 => words::reaction_text(["❤️", "🎈"][next(2)], to, false, next(3) == 0),
                    4 => words::tip_text(5, to, &["a", "b"][next(2)].repeat(32)),
                    5 => format!("Correction: {to}"),
                    6 => "Liked an image".into(),
                    7 => "Tipped ✦5 to a picture · tip ".to_string() + &"c".repeat(32),
                    _ => String::new(),
                };
                let stage = [Stage::Came, Stage::Came, Stage::Sent, Stage::Failed][next(4)];
                let who = ["@maya", "@ben"][next(2)].into();
                let one = Said {
                    at,
                    words,
                    stage,
                    who,
                    files: next(6) == 0,
                    edited: next(3) == 0,
                    line: next(12) == 0,
                    flat: next(5) == 0,
                    ..theirs(number, "")
                };
                all.retain(|it| it.key != one.key || it.at == one.at);
                match all.iter_mut().find(|it| it.key == one.key) {
                    Some(it) => *it = one.clone(),
                    None => all.push(one.clone()),
                }
                put.push(one);
            }
            let gone: Vec<String> = (0..next(3)).map(|_| next(40).to_string()).filter(|key| put.iter().all(|it| it.key != *key)).collect();
            all.retain(|it| !gone.contains(&it.key));
            rows.change(put, &gone.iter().map(String::as_str).collect::<Vec<_>>(), NOW);
            let mut whole = Rows::new(kind, true);
            whole.change(all.clone(), &[], NOW);
            let look = |rows: &Rows| rows.rows().map(|it| (it.said.clone(), it.look.clone())).collect::<Vec<_>>();
            assert_eq!(look(&rows), look(&whole), "round {round}");
        }
    }
}

/// The same numbers at every run.
fn numbers(seed: u64) -> impl FnMut(usize) -> usize {
    let mut state = seed;
    move |under| {
        state = state.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
        ((state >> 33) as usize) % under
    }
}

#[test]
fn no_text_and_no_time_is_too_odd() {
    let mut next = numbers(3);
    let parts = [
        "Loved ",
        "Reacted ",
        "Removed ",
        " to ",
        " from ",
        "a heart",
        "“",
        "”",
        "\"",
        "'",
        "…",
        "...",
        "🎈",
        "\u{fe0f}",
        "\u{200d}",
        "é",
        "İ",
        "ß",
        "\n",
        "\u{85}",
        "\u{feff}",
        "(sent with ",
        " effect",
        ")",
        "Lasers",
        "> ",
        "Tipped ✦",
        "5",
        " · tip ",
        "a",
        " ",
        "Correction: ",
        "an image",
        "\u{0}",
        "boo",
    ];
    let mut all = Vec::new();
    for i in 0..4000 {
        let text: String = (0..next(9)).map(|_| parts[next(parts.len())]).collect();
        let (said, _) = words::sent_with(&text);
        assert!(text.starts_with(said));
        let read = (words::read_reaction(&text), words::read_tip(&text), words::read_answer(&text), Effect::of_message(&text));
        let made = (words::reaction_line(&text).is_some(), words::in_a_line(&text).len() <= text.len(), words::answered(&text).chars().count() <= 80);
        assert_eq!(made, (read.0.is_some(), true, true));
        let at = [i64::MIN, i64::MAX, 0, NOW, next(1000) as i64][next(5)];
        all.push(Said {
            key: i.to_string(),
            at,
            day: next(3) as i32,
            files: next(9) == 0,
            edited: true,
            ..if next(2) == 0 { mine(0, &text) } else { theirs(0, &text) }
        });
    }
    let mut rows = Rows::new(Kind::Friend, true);
    for some in all.chunks(500) {
        rows.change(some.to_vec(), &["3", "none"], [i64::MIN, i64::MAX, NOW][next(3)]);
        rows.send(Said { at: [i64::MIN, i64::MAX][next(2)], ..some[0].clone() });
        rows.wake();
        rows.read();
    }
    let gone: Vec<String> = (0..4000).map(|it| it.to_string()).collect();
    rows.change(vec![], &gone.iter().map(String::as_str).collect::<Vec<_>>(), NOW);
    assert_eq!(rows.rows().count(), 0);
}

#[test]
fn a_very_long_text_is_a_message_and_no_longer_quote_names_it() {
    let long = "é".repeat(3000);
    assert_eq!(words::read_reaction(&format!("Loved “{long}”")), None);
    assert_eq!(words::read_tip(&words::tip_text(5, "", &"a".repeat(32)).replace("a picture", &format!("“{long}”"))), None);
    let quote = |length| Quote::of(&"é".repeat(length));
    let whole = Forms::of(&"é".repeat(1990));
    assert_eq!((whole.named_by(&quote(1990)), whole.named_by(&quote(1989)), Forms::of(&long).named_by(&quote(2000))), (true, false, false));
    assert!(Forms::of(&long).named_by(&Quote::of(&("é".repeat(1990) + "…"))));
}

#[test]
fn a_username_is_never_handed_to_texting() {
    let people: [&[&str]; 4] = [&["@maya"], &["@maya", "@ben"], &["+15550100199", "@maya"], &["@maya", "+15550100199"]];
    let mut ways = 0;
    for to in people {
        for asks in Asks::ALL {
            for device in Device::ALL {
                for bits in 0..64 {
                    let on = |bit: u32| bits >> bit & 1 == 1;
                    let what = What { words: on(0), files: on(1) };
                    let Ok(mut going) = way(*asks, Chat::People { to, friend: on(2) }, what, *device) else { continue };
                    ways += 1;
                    assert_ne!(going.step, Step::Text);
                    // Whether its ways take it or not, and whoever is signed in by then.
                    for bit in [3, 4] {
                        if let Next::Do(step) = going.went(on(bit), on(5)) {
                            assert_ne!(step, Step::Text, "{to:?} {asks:?} {device:?}");
                        }
                    }
                }
            }
        }
    }
    assert!(ways > 100);
}

#[test]
fn files_go_first_and_the_words_after_them() {
    let what = What { words: true, files: true };
    let begin = || way(Asks::Written, Chat::People { to: &["@maya"], friend: true }, what, Device::Own).unwrap();
    let mut going = begin();
    assert_eq!((going.step, going.went(true, true), going.went(true, true)), (Step::Files, Next::Do(Step::Friend), Next::Done));
    let mut going = begin();
    assert_eq!(going.went(false, true), Next::Failed(NoWay::Refused));
    // Once the files went, only the words are left to send, and not to another friend or as another account.
    let mut going = begin();
    assert_eq!((going.went(true, true), going.went(false, true)), (Next::Do(Step::Friend), Next::Failed(NoWay::CaptionLeft)));
    assert_eq!(begin().went(true, false), Next::Failed(NoWay::CaptionLeft));
}

#[test]
fn a_message_sent_again_is_sent_before_the_old_one_is_deleted() {
    let words = What { words: true, files: false };
    let begin = |to| way(Asks::Again, Chat::People { to, friend: true }, words, Device::Own).unwrap();
    let mut going = begin(&["+15550100199"]);
    assert_eq!((going.step, going.went(true, true), going.went(false, true)), (Step::Text, Next::Do(Step::DeleteOld), Next::Done));
    assert_eq!(begin(&["+15550100199"]).went(false, true), Next::Failed(NoWay::Refused));
    assert_eq!(begin(&["@maya"]).went(false, true), Next::Failed(NoWay::NoRoute));
}

#[test]
fn a_failure_never_writes_over_what_was_typed_since() {
    let left = |words, same_place, in_use| Left { words, same_place, in_use };
    let back = |left| give_back("Dinner?", NoWay::Refused, left);
    assert_eq!(back(left("", true, false)), Back::Put { files: true });
    assert_eq!(give_back("Dinner?", NoWay::CaptionLeft, left("", true, false)), Back::Put { files: false });
    assert_eq!((back(left("Or", true, false)), back(left("", false, false)), back(left("", true, true))), (Back::Offer, Back::Offer, Back::Offer));
    assert_eq!((back(left(" Dinner?", true, false)), give_back(" ", NoWay::Refused, left("Or", true, false))), (Back::Nothing, Back::Nothing));
}

#[test]
fn the_next_message_goes_where_the_last_one_was_or_was_chosen() {
    assert_eq!((next_chat(&[], Some((0, 9))), next_chat(&[3, 7, 7], None)), (None, Some(1)));
    assert_eq!((next_chat(&[3, 7], Some((0, 8))), next_chat(&[3, 9], Some((0, 8)))), (Some(0), Some(1)));
    assert_eq!((next_chat(&[3, 7], Some((1, 0))), next_chat(&[3, 7], Some((5, 8)))), (Some(1), Some(1)));
}

fn sends(later: &mut Later) -> Vec<String> {
    later.todo().into_iter().filter_map(|it| if let Do::Send { id, .. } = it { Some(id) } else { None }).collect()
}

#[test]
fn a_message_that_waits_is_sent_once_and_kept_until_it_went() {
    let to = ("text", "@maya", "Maya");
    let mut later = Later::new("", "", "");
    let first = later.plan(to, "One", NOW + 5000, NOW);
    let second = later.plan(to, "Two", NOW + 5000, NOW);
    assert_ne!(first, second);
    assert_eq!(later.wake(), Some(NOW + 5000));
    later.tick(NOW + 4999);
    assert_eq!(sends(&mut later), Vec::<String>::new());
    // One after another, and not twice, whoever asks.
    later.tick(NOW + 5000);
    later.tick(NOW + 6000);
    assert_eq!((later.send_now(&first), later.move_to(&first, NOW, NOW), sends(&mut later), later.wake()), (false, false, vec![first.clone()], None));
    later.went(&first, None, NOW + 6000);
    assert_eq!(sends(&mut later), [second.as_str()]);
    // Three times by itself, and then when the person says.
    for at in [6000, 21_000, 36_000] {
        assert_eq!(later.planned().len(), 1);
        later.went(&second, Some("Offline"), NOW + at);
        assert_eq!((sends(&mut later), later.wake()), (vec![], Some(NOW + at + 15_000).filter(|_| at < 36_000)));
        later.tick(NOW + at + 15_000);
        assert_eq!(sends(&mut later).len(), usize::from(at < 36_000));
    }
    assert!(later.send_now(&second));
    // Cancelled on its way it stays gone, whatever is heard of it.
    later.cancel(&second);
    later.went(&second, Some("Offline"), NOW);
    assert_eq!((later.planned().len(), later.wake()), (0, None));
}

#[test]
fn what_was_kept_is_read_whatever_is_in_it() {
    let kept = r#"[{"id":"b","k":"text","t":"1","x":"Later","at":9,"w":7,"n":"no","p":[],"new":{"a":1}},7,{"id":"c"},
        {"id":"a","k":"poem","t":"","x":"Sooner","at":3}]"#;
    let mut later = Later::new(kept, "", "");
    // One field that can't be read loses nothing else, and what a later version added stays.
    assert!(later.move_to("b", 2, NOW));
    let Some(Do::Keep(PLANNED, text)) = later.todo().pop() else { panic!() };
    assert_eq!(
        text,
        format!(
            r#"[{{"id":"{}-1","k":"text","t":"1","x":"Later","at":2,"w":7,"new":{{"a":1}}}},{{"id":"a","k":"poem","t":"","x":"Sooner","at":3}}]"#,
            NOW * 1000
        )
    );
    for odd in [
        "",
        "7",
        "{}",
        "[[]]",
        "{\"u\":7,\"w\":{},\"m\":[1],\"r\":{\"a\":1,\"b\":{\"at\":\"x\"}},\"mirrored\":[1]}",
        "\u{1f}\u{1e}\u{1e}",
        "a\u{1e}-1\u{1e}5\u{1f}b\u{1e}99999999999999999999\u{1e}5",
    ] {
        let mut later = Later::new(odd, odd, odd);
        later.tick(i64::MAX);
        later.tick(i64::MIN);
        assert_eq!((later.wake(), later.todo(), later.offered(&["👍"], true)), (None, vec![], vec!["👍"]));
    }
    let mut later = Later::new("", "", "");
    later.gave("a\u{1e}b", NOW);
    assert_eq!(later.todo(), []);
}

#[test]
fn what_another_device_put_away_is_told_by_that_one() {
    let mut later = Later::new("", "", "");
    later.snooze("space:aa", NOW + 5, "Owls", "");
    later.mirror(&[("space:bb".into(), NOW + 5), ("text:7".into(), NOW + 5), ("space:cc#1".into(), NOW)], NOW);
    assert_eq!((later.is_away("space:bb"), later.is_away("text:7"), later.wake()), (true, false, Some(NOW + 5)));
    later.todo();
    later.tick(NOW + 5);
    let told = later.todo();
    assert_eq!(told[..told.len() - 1], [Do::Woke { chat: "space:aa".into(), message: None, title: "Owls".into() }]);
    assert!(later.is_woken("space:aa") && later.is_woken("space:bb"));
    later.opened("space:bb");
    assert!(!later.is_woken("space:bb"));
    // A chat it puts a message of away in is no longer one that just came back.
    later.mirror(&[("space:aa#1".into(), NOW + 9)], NOW + 5);
    assert!(!later.is_woken("space:aa"));
}

#[test]
fn a_draft_is_kept_when_the_typing_stops_and_typing_is_told_once_in_a_while() {
    let say = |on| Do::Say { chat: "room:aa".into(), on };
    let draft = |words: &str| Do::Draft { chat: "room:aa".into(), words: words.into() };
    let mut later = Later::new("", "", "");
    later.wrote("room:aa", "a", false, NOW);
    later.wrote("room:aa", "ab", false, NOW + 400);
    assert_eq!((later.todo(), later.wake()), (vec![say(true)], Some(NOW + 900)));
    later.tick(NOW + 899);
    assert_eq!(later.todo(), []);
    later.tick(NOW + 900);
    assert_eq!((later.todo(), later.wake()), (vec![draft("ab")], None));
    later.wrote("room:aa", "abc", false, NOW + 3000);
    later.emptied("room:aa");
    assert_eq!((later.todo(), later.wake()), (vec![say(true), say(false), draft("")], None));
    // What is written into an older message is no draft, and nobody is told; what is left is kept at once.
    later.wrote("room:aa", "Old words", true, NOW + 9000);
    assert_eq!((later.todo(), later.wake()), (vec![], None));
    later.wrote("room:aa", "abc", false, NOW + 9000);
    later.left("room:aa");
    assert_eq!(later.todo(), [say(true), say(false), draft("abc")]);
}

#[test]
fn nobody_types_for_ever() {
    let mut later = Later::new("", "", "");
    let who = |later: &Later, now| later.typing("group:a", now).map(String::from).collect::<Vec<_>>();
    later.heard("group:a", "ann", true, None, NOW);
    later.heard("group:a", "ben", true, Some(NOW - 30_001), NOW);
    later.heard("group:a", "cas", true, Some(NOW + 30_000), NOW + 1000);
    later.heard("group:a", "ann", true, None, NOW + 2000);
    assert_eq!((who(&later, NOW + 2000), later.wake()), (vec!["ann".into(), "cas".into()], Some(NOW + 7000)));
    later.tick(NOW + 7000);
    assert_eq!((who(&later, NOW + 7000), later.todo().len()), (vec!["ann".into()], 3));
    for it in 0..1000 {
        later.heard(&format!("room:{it}"), "ann", true, None, NOW);
    }
    assert_eq!(later.todo().len(), 199);
}

#[test]
fn reactions_kept_with_a_message_stand_beside_those_sent_as_texts() {
    let kept = |emoji: &str, by: &str| Reaction { emoji: emoji.into(), by: by.into(), at: NOW, count: 1 };
    let one = Said { reactions: vec![kept("❤️", "?"), kept("👍", "?"), kept("❤️", "@ben"), kept("👍", "?")], ..theirs(1, "Hi") };
    let rows = chat(vec![one, theirs(2, "Loved “Hi”")]);
    let all: Vec<_> = row(&rows, "1").look.reactions.iter().map(|it| (it.emoji.as_str(), it.by.as_str())).collect();
    assert_eq!(all, [("❤️", "@maya"), ("👍", "?"), ("❤️", "@ben")]);
}
