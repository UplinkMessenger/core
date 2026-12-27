use super::*;
use crate::files::{hex, unhex};
use crate::running::tests::Device;
use phone::*;
use texts::*;

#[test]
fn both_ends_match_the_recorded_pairing_and_frames() {
    let v = Json::read(include_str!("../../vectors/desk_vectors.json")).unwrap();
    let field = |k| v.get_str(k).unwrap();
    let bytes = |k| unhex(field(k)).unwrap();
    let input = |k| unhex(v.get("input").unwrap().get_str(k).unwrap()).unwrap();
    let offer = Offer::read(field("offerText")).unwrap();
    assert_eq!(offer.as_text(true), field("offerLink"));
    assert_eq!(Offer::read(field("offerLink")).unwrap().as_text(false), field("offerText"));
    let secret = input("secret");
    let desk = outside::agree(&input("deskPrivate"), &bytes("phonePublic"), &secret).unwrap();
    let phone = outside::agree(&input("phonePrivate"), &bytes("deskPublic"), &secret).unwrap();
    assert!(crate::crypto::same(&desk, &phone) && hex(&phone) == field("pairKey"));
    assert_eq!(generation(&desk), field("gen"));
    assert_eq!(code(&desk), field("code"));
    for (key, who, channel, token) in [(&desk[..], "id", "relayChannel", "relayToken"), (&secret[..], "pairingId", "pairingChannel", "pairingToken")]
    {
        let info = Json::read(&outside::pair_relay(key, false, &offer.relay).unwrap()).unwrap();
        assert_eq!(info.get_str("id"), Some(field(who)));
        assert_eq!(info.get_str("channel"), Some(field(channel)));
        assert!(info.get("hello").unwrap().get_str("auth") == Some(field(token)));
    }
    let mut pair = vec![];
    for (phone, own, peer) in [(false, "deskEphemeral", "phoneEphemeralPublic"), (true, "phoneEphemeral", "deskEphemeralPublic")] {
        let (channel, next) = Channel::open(phone, &desk, &input(own), &bytes(peer), &input("deskNonce"), &input("phoneNonce")).unwrap();
        assert!(hex(&next) == field("nextLink"));
        assert_eq!(generation(&next), field("nextGen"));
        pair.push(channel);
    }
    for frame in v.get("frames").unwrap().list().unwrap() {
        let send = usize::from(frame.get_str("from") == Some("phone"));
        let m = Json::read(frame.get_str("text").unwrap()).unwrap();
        let sealed = pair[send].seal(&m).unwrap();
        assert!(hex(&sealed[1..]) == frame.get_str("sealed").unwrap());
        assert!(pair[1 - send].read(&sealed).as_ref() == Some(&m));
        assert!(pair[1 - send].read(&sealed).is_none());
    }
}

#[test]
fn stamps_match_the_device() {
    let examples = Json::read(include_str!("../../vectors/desk_stamp_v1.json")).unwrap();
    for v in examples.list().unwrap() {
        let m = v.get("m").unwrap().to_string();
        assert_eq!(pair_stamp(&m).as_deref(), v.get_str("s"));
        let answer = Json::read(&pair_stamped(v.get_str("s"), &m).unwrap()).unwrap();
        assert!(answer.get("same").unwrap().is_one())
    }
}

fn frame(core: &mut Core, step: &PairStep) -> PairStep {
    pair_frame(core, 1, &step.frames[0])
}

fn connect(desk: &mut Core, phone: &mut Core, key: Option<&[u8]>, link: Option<&[u8]>, next: Option<&[u8]>) -> PairStep {
    let init = pair_dial(desk, 1, true, "desk", "1", "both", key, link);
    let response = pair_accept(phone, 1, true, "phone", "1", "local", &init.frames[0], key, None, next);
    let ready = frame(desk, &response);
    frame(phone, &ready)
}

#[test]
fn both_confirm_then_a_send_and_a_change_of_keys() {
    let (desk, phone) = (&mut Core::default(), &mut Core::default());
    let offer = pair_offer(desk, "computer", "both", "wss://relay").unwrap();
    assert!(pair_scan(phone, &offer, Some("local")));
    let back = connect(desk, phone, None, None, None);
    let ready = frame(desk, &back);
    assert_eq!(ready.state.unwrap().code, back.state.unwrap().code);
    assert!(pair_request(desk, 1, "send", None, 20_000).frames.is_empty());
    let mine = pair_confirm(desk, 1);
    assert!(pair_material(desk, 1).is_none());
    frame(phone, &mine);
    let theirs = pair_confirm(phone, 1);
    for f in theirs.frames {
        pair_frame(desk, 1, &f);
    }
    let key = pair_material(desk, 1).unwrap();
    assert!(pair_material(phone, 1).unwrap() == key);
    for it in [&mut *desk, &mut *phone] {
        assert!(!pair_stored(it, 1, true).state.unwrap().pairing)
    }
    let req = pair_request(desk, 1, "conversations", None, 20_000);
    assert!(frame(phone, &req).message.is_some());
    let reply = pair_answer(phone, 1, 1, "[]", None);
    assert!(frame(desk, &reply).message.is_some());
    assert!(frame(desk, &reply).state.is_none());
    pair_close(phone, 1);
    let hold = connect(desk, phone, Some(&key), None, None);
    assert!(hold.frames.is_empty());
    assert_eq!(hold.state.unwrap().save, PairSave::Hold);
    let next = pair_material(phone, 1).unwrap();
    let ready = pair_stored(phone, 1, true);
    let write = frame(desk, &ready);
    assert!(write.frames.is_empty());
    assert_eq!(write.state.unwrap().save, PairSave::Link);
    assert!(pair_material(desk, 1).unwrap() == next);
    let changed = pair_stored(desk, 1, true);
    assert_eq!(frame(phone, &changed).state.unwrap().save, PairSave::Promote);
    assert!(pair_stored(phone, 1, true).state.unwrap().live);
    assert!(choose(&key, Some(&next), None, None).is_none());
    assert!(choose(&key, None, Some(&next), Some(&generation(&next))).unwrap().1);
    assert!(choose(&key, None, Some(&next), None).is_some());
}

#[test]
fn interrupted_rotation_does_not_acknowledge_an_unsaved_key() {
    let (desk, phone) = (&mut Core::default(), &mut Core::default());
    let key = [1; 32];
    connect(desk, phone, Some(&key), None, None);
    let ready = pair_stored(phone, 1, true);
    frame(desk, &ready);
    let end = pair_stored(desk, 1, false);
    assert!(end.state.is_none() && end.frames.is_empty());
    let next = pair_material(phone, 1);
    assert!(next.is_none());
}

#[test]
fn old_hello_and_refusal_on_different_routes() {
    let (desk, phone) = (&mut Core::default(), &mut Core::default());
    let key = [2; 32];
    let mut ask = pair_dial(desk, 1, true, "desk", "", "both", Some(&key), None);
    let mut old = greeting(&ask.frames[0]).unwrap().into_map();
    old.remove("r");
    let reply = pair_accept(phone, 1, true, "phone", "", "both", &hello(old.into()), Some(&key), None, None);
    let back = frame(phone, &frame(desk, &reply));
    assert!(frame(desk, &back).state.unwrap().live);
    desk.now = 20_000;
    let ping = pair_due(desk, 1);
    frame(desk, &frame(phone, &ping));
    assert!(pair_state(desk, 1).unwrap().live);
    pair_close(desk, 1);
    for local in [true, false] {
        ask = pair_dial(desk, 1, local, "desk", "", "both", Some(&key), None);
        let reply = pair_accept(phone, 2, local, "phone", "", "both", &ask.frames[0], None, None, None);
        assert_eq!(frame(desk, &reply).refused, !local);
    }
}

#[test]
fn limits_and_the_two_piece_upload_window() {
    let core = &mut Core::default();
    let id = "01234567";
    let bytes = (0..2 * PIECE + 9).map(|n| n as u8).collect::<Vec<_>>();
    let put =
        |core: &mut Core, args: &str| Json::read(&pair_phone(core, "desk", "put", args, None)).unwrap().get("r").and_then(|r| r.get("have")?.int());
    let first = pair_put(id, &bytes, 0, true);
    assert_eq!(put(core, &first[0]), Some(PIECE as i64));
    let both = pair_put(id, &bytes, PIECE as i64, true);
    assert_eq!(put(core, &both[1]), Some(PIECE as i64));
    assert!(pair_take(core, "desk", id).is_none());
    assert_eq!(put(core, &both[0]), Some(bytes.len() as i64));
    assert!(pair_take(core, "other", id).is_none());
    assert!(pair_take(core, "desk", id).unwrap() == bytes);
    assert!(pair_take(core, "desk", id).is_none());
    assert_eq!(put(core, &first[0]), Some(PIECE as i64));
    core.now = 5 * MINUTE + 1;
    assert_eq!(put(core, &both[0]), None);
    let send = r#"{"body":"a","addresses":["1"],"key":"k1"}"#;
    assert!(pair_phone(core, "desk", "send", send, None).contains("method"));
    assert!(pair_phone(core, "desk", "send", send, None).contains("wait"));
    pair_sent(core, "k1");
    assert!(pair_phone(core, "desk", "send", send, Some(-123)).contains("again"));
}

#[test]
fn the_list_is_whole_before_it_is_kept_and_the_same_send_waits_for_reconnection() {
    let mut device = Device::new([]);
    let d = &mut device.core;
    pair_texts(d, "{}");
    let rows = r#"[{"id":4,"unread":true,"date":42,"people":[{"address":"+1 (555) 000-1000"}]},{"id":4,"date":4}]"#;
    pair_list(d, rows, false);
    assert!(pair_keep_list(d).is_none());
    pair_list(d, rows, true);
    assert_eq!(pair_ahead(d), vec![4]);
    assert_eq!(pair_mark(d, 4, false), r#"{"4":42}"#);
    assert!(pair_owe_read(d, 4, r#"{"unread":true,"date":42}"#));
    assert!(!pair_owe_read(d, 4, r#"{"unread":true,"date":43}"#));
    assert_eq!(pair_queue(d, "k", vec!["5550001000".into()], "waiting"), Some(4));
    assert_eq!(pair_flush(d, None, false), pair_flush(d, None, false));
    assert!(pair_messages(d, 4, None).contains("waiting"));
    assert_eq!(pair_messages(d, 4, Some(100)), "[]");
    pair_flush(d, Some("k"), false);
    assert_eq!(pair_messages(d, 4, None), "[]");
    assert!(pair_read(d, 4, 10, false).wait);
    assert_eq!(pair_list(d, "[]", true), [4]);
}

#[test]
fn windows_only_join_at_an_overlap() {
    let d = &mut Core::default();
    let page = |n: i64| Json::List((n..n + 40).rev().map(|i| json!({"kind":"sms","id":i,"date":i})).collect()).to_string();
    pair_rows(d, 1, &page(1), 120, false, None);
    assert!(!pair_rows(d, 1, &page(100), 120, true, None));
    assert!(pair_rows(d, 1, &page(20), 120, true, None));
    assert_eq!(Json::read(&pair_messages(d, 1, None)).unwrap().list().unwrap().len(), 59);
    let sealed = outside::pair_cache(&[1; 32], b"[]").unwrap();
    assert_eq!(outside::pair_recall(&[1; 32], &sealed).unwrap(), b"[]");
    assert!(outside::pair_recall(&[2; 32], &sealed).is_none());
}
