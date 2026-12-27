use super::*;
use crate::json;
use crate::running::tests::Device;
use crate::wire::{In, Put, Take};
use outside::{handle_request, heard};

fn start(core: &mut Core) {
    profile_begin(core, &[], 1, 2, false);
    let dir = &mut core.own_profile.directory;
    dir.link = Some(7);
    dir.up = true;
    dir.sent = Some(vec![]);
}
fn sent(device: &mut Device) -> Vec<String> {
    std::mem::take(device.core.own_profile.directory.sent.as_mut().unwrap())
}
fn observe(d: &mut Device) {
    d.feed(91, |core, first, _, out| {
        if let Some(tasks) = profile_tasks(core, first) {
            tasks.put(out)
        }
        crate::calls::Outcome::Done
    });
}
fn effects(d: &Device) -> Vec<tasks::ProfileTask> {
    d.seen.iter().filter(|seen| seen.watch == 91).flat_map(|it| Vec::take(&mut In::new(&it.what)).unwrap()).collect()
}
fn results(device: &Device) -> Vec<(u32, Option<String>)> {
    effects(device).into_iter().filter(|one| one.kind == "done").map(|one| (one.number, one.other)).collect()
}

#[test]
fn numbers_handles_and_the_marks_a_relay_knows() {
    let all = Json::read(include_str!("../../vectors/handles_v1.json")).unwrap();
    for row in all.list().unwrap() {
        let [typed, number, whole, shown, split, networks @ ..] = row.list().unwrap() else { panic!() };
        let typed = typed.str().unwrap();
        let got = rules::handle_number(typed);
        assert_eq!((got.number.as_str(), got.whole, got.shown.as_str()), (number.str().unwrap(), whole.bool().unwrap(), shown.str().unwrap()));
        assert_eq!(Json::from(rules::handle_split(typed)), *split);
        for network in networks {
            let [network, fits, hash] = network.list().unwrap() else { panic!() };
            let network = network.str().unwrap();
            assert_eq!(rules::handle_fits(network, &rules::handle_tidy(typed)), fits.bool().unwrap());
            assert_eq!(rules::handle_key(network, typed), hash.str().unwrap())
        }
    }
    assert_eq!(rules::handle_text_code("Your Ghost Messaging verification code is: 482913").as_deref(), Some("482913"));
    assert_eq!(rules::handle_text_code("Your other verification code is: 482913"), None);
}

#[test]
fn contacts_reopen_and_agree_after_the_shared_record() {
    let mut d = Device::new([
        ("me_links", r#"{"phone":"+15550100199","x":"old"}"#),
        ("me_dropped", "x,telegram"),
        ("me_watch", r#"["github:maya","x:jo"]"#),
        ("me_username", "sam"),
        ("me_listed_chosen", "on"),
    ]);
    observe(&mut d);
    d.turn(start);
    d.turn(profile_wake);
    let phone = rules::handle_key("phone", "+15550100199");
    let maya = rules::handle_key("github", "maya");
    let jo = rules::handle_key("x", "jo");
    let words = json!({"dir":"hello","needPhoneRoute":true,"links":json!([json!({"p":"phone","k":phone})]),"listed":true}).to_string();
    assert!(!d.turn(|c| heard(c, 7, &words)));
    assert_eq!(
        sent(&mut d),
        vec![
            r#"{"dir":"hello","sync":2,"name":"sam"}"#.to_owned(),
            r#"{"dir":"phone-route","number":"+15550100199"}"#.into(),
            r#"{"dir":"unlink","p":"x"}"#.into(),
            r#"{"dir":"unlink","p":"telegram"}"#.into(),
            json!({"dir":"watch","add":vec![maya.clone(),jo]}).to_string()
        ]
    );
    let ticket = effects(&d).iter().find(|q| q.kind == "shared").unwrap().ticket;
    d.turn(|core| profile_answer(core, ticket, Some(true), None, None));
    assert_eq!(sent(&mut d), [r#"{"dir":"listed","on":false}"#]);
    let joined = json!({"dir":"joined","list":vec![maya]}).to_string();
    d.turn(|c| heard(c, 7, &joined));
    d.turn(|c| heard(c, 7, &joined));
    d.turn(handle_seen);
    d.open_again();
    observe(&mut d);
    d.turn(start);
    assert_eq!(d.kept("me_joined"), r#"[{"p":"github","h":"maya","at":0,"seen":true}]"#);
    assert_eq!(d.kept("me_links"), r#"{"phone":"+15550100199"}"#);
    assert_eq!(handle_changes(&d.core, true).unwrap().unseen, 0);
    d.turn(|c| handle_remove(c, WatchedHandle { network: "github".into(), handle: "maya".into() }));
    assert_eq!(d.kept("me_joined"), "[]");
}

#[test]
fn watch_only_fresh_handles_in_batches() {
    let mut d = Device::new([("me_links", r#"{"github":"me"}"#)]);
    observe(&mut d);
    d.turn(start);
    let all: Vec<_> = (0..5100).map(|i| format!("name{i}")).collect();
    let count =
        d.turn(|c| handle_watch(c, "github", ["ME", "bad input", "@@NAME1", "name1"].into_iter().chain(all.iter().map(String::as_str)).collect()));
    assert_eq!(count, 5000);
    let sent = sent(&mut d);
    assert_eq!(sent.len(), 13);
    for (i, words) in sent.iter().enumerate() {
        let message = Json::read(words).unwrap();
        assert_eq!(message.get("add").unwrap().list().unwrap().len(), if i == 12 { 200 } else { 400 });
    }
}

#[test]
fn pending_answers_are_by_network_and_end_when_the_link_changes() {
    let mut d = Device::new([]);
    observe(&mut d);
    d.turn(start);
    for (n, op, net) in [(1, "check", "github"), (2, "check", "github"), (3, "code", "phone"), (4, "unlink", "telegram")] {
        d.turn(|c| handle_request(c, n, op, net, "maya", ""));
    }
    assert_eq!(results(&d), [(2, Some("busy".into()))]);
    d.turn(|c| heard(c, 7, r#"{"dir":"err","about":"code","p":"phone","err":"again"}"#));
    d.wait(8_000, |_| {});
    assert_eq!(d.kept("me_dropped"), "telegram");
    d.turn(outside::reset);
    assert_eq!(results(&d), [(2, Some("busy".into())), (3, Some("relay".into())), (4, None), (1, Some("connection".into()))]);
}

#[test]
fn explicit_username_errors_reach_the_editor_and_leave_the_name_retryable() {
    let mut d = Device::new([]);
    observe(&mut d);
    d.turn(start);
    d.turn(|c| outside::profile_greeted(c, crate::relays::choice::HOME));
    d.turn(|c| handle_request(c, 1, "claim", "", "maya", ""));
    let failed = r#"{"dir":"err","about":"claim","err":"Connection lost"}"#;
    d.turn(|c| heard(c, 7, failed));
    assert_eq!(d.kept("me_username"), "");
    d.turn(|c| handle_request(c, 2, "claim", "", "maya", ""));
    d.turn(|c| heard(c, 7, r#"{"dir":"claim","ok":true}"#));
    assert_eq!(d.kept("me_username"), "maya");
    d.turn(|c| handle_request(c, 3, "release", "", "", ""));
    d.turn(|c| heard(c, 7, r#"{"dir":"name"}"#));
    let offline = r#"{"dir":"err","about":"release","err":"Offline, try later"}"#;
    d.turn(|c| heard(c, 7, offline));
    assert_eq!(d.kept("me_username"), "maya");
    assert_eq!(results(&d), [(1, Some("relay".into())), (2, None), (3, Some("relay".into()))]);
    let replies: Vec<_> = effects(&d).into_iter().filter(|it| it.kind == "done").map(|it| it.value).collect();
    assert_eq!(replies, [failed, "", offline]);
}

#[test]
fn holdings_subscribed_before_profile_begin_follow_kept_and_incoming_badges() {
    let mut d = Device::new([]);
    d.feed(92, |core, first, _, out| {
        if let Some(held) = profile_held(core, first) {
            held.put(out)
        }
        crate::calls::Outcome::Done
    });
    d.turn(|c| c.keep("me_special", "founder,alpha".into()));
    d.turn(start);
    d.turn(|c| profile_holdings(c, r#"{"special":["alpha","founder"],"show":"alpha"}"#));
    let held: Vec<_> = d.seen.iter().filter(|it| it.watch == 92).map(|it| badges::ProfileHeld::take(&mut In::new(&it.what)).unwrap()).collect();
    assert_eq!(held.len(), 3);
    assert!(held[0].special.is_empty());
    assert_eq!(held[1].special, ["founder", "alpha"]);
    assert_eq!(held[1].shown.as_deref(), Some("founder"));
    assert_eq!(held[2].shown.as_deref(), Some("alpha"));
}

#[test]
fn badges_and_items_have_their_own_orders() {
    let mut d = Device::new([("me_packs", "wings"), ("me_owned", "old")]);
    observe(&mut d);
    d.turn(start);
    d.turn(|c| profile_holdings(c, r#"{"packs":["extra","wings","-","UP"],"owned":["next"],"special":["helper","team"],"show":"helper"}"#));
    assert_eq!(d.kept("me_packs"), "wings,extra,-");
    assert_eq!(d.kept("me_owned"), "next");
    let held = profile_held(&d.core, true).unwrap();
    assert_eq!(held.shown.as_deref(), Some("helper"));
    d.turn(|c| profile_badges(c, vec![BadgeFace { id: "a".into(), username: "Maya".into() }]));
    d.turn(|c|heard(c,7,r#"{"dir":"badges","special":{"a":["helper"]},"specialNames":{"maya":["founder","alpha"]},"showNames":{"maya":"alpha"},"names":["MAYA"]}"#));
    let rows = face_badges(&d.core, true).unwrap();
    assert_eq!(rows[0].badges, ["founder", "alpha", "helper"]);
    assert_eq!(rows[0].shown.as_deref(), Some("alpha"));
    assert_eq!(rows[0].verified, Some(true));
}

#[test]
fn newer_words_and_pictures_stay_after_reopening() {
    let mut d = Device::new([("acct_address", "OWN"), ("me_callsign_own", "orbit-15"), ("me_username", "old")]);
    observe(&mut d);
    d.turn(start);
    d.now = 200;
    d.turn(|c| profile_words(c, Some(" Sam  "), None, Some(" here \n now "), None));
    d.turn(|c| profile_picture(c, "sharp", "small", "large"));
    assert!(!d.turn(|c| profile_take(c, "words", 150, r#"{"n":"too old"}"#)));
    assert!(d.turn(|c| profile_take(c, "words", 300, r#"{"n":"New"}"#)));
    d.open_again();
    observe(&mut d);
    d.turn(start);
    let view = profile_now(&d.core).unwrap();
    assert_eq!((view.name.as_str(), view.notes.as_str(), view.status.as_str()), ("New", "orbit-15", "here now"));
    assert_eq!(d.kept("me_picture_full"), "large");
    assert_eq!(pieces(&d.core, "picture").unwrap(), [r#"{"p":"small"}"#, r#"{"pp":"sharp"}"#]);
}
