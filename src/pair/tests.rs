use super::*;
use crate::files::{hex, unhex};
use crate::running::tests::Device;
use crate::time::MINUTE;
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

#[test]
fn android_pair_admit_keeps_the_endpoint_between_the_line_and_frame() {
    use crate::wire::{In, Out, Put, Take};

    let endpoint = PairEndpoint { local: true, name: "desk", app: "A", how: "both" };
    let mut out = Out::default();
    7u32.put(&mut out);
    endpoint.put(&mut out);
    b"hi".as_slice().put(&mut out);

    // DeskSession.step and receive write a little-endian line, a flag, three texts, then the frame.
    let bytes = b"\x07\0\0\0\x01\x04\0\0\0desk\x01\0\0\0A\x04\0\0\0both\x02\0\0\0hi";
    assert_eq!(out.0.as_slice(), bytes);
    let mut input = In::new(bytes);
    assert_eq!(u32::take(&mut input), Some(7));
    assert_eq!(PairEndpoint::take(&mut input), Some(endpoint));
    assert_eq!(<&[u8]>::take(&mut input), Some(b"hi".as_slice()));
    assert!(input.finished());
}

fn frame(core: &mut Core, step: &PairStep) -> PairStep {
    pair_frame(core, 1, &step.frames[0])
}

fn connect(desk: &mut Core, phone: &mut Core, key: Option<&[u8]>, link: Option<&[u8]>, next: Option<&[u8]>) -> PairStep {
    let computer = PairEndpoint { local: true, name: "desk", app: "1", how: "both" };
    let device = PairEndpoint { local: true, name: "phone", app: "1", how: "local" };
    let init = pair_dial(desk, 1, computer, key, link);
    let response = pair_accept(phone, 1, device, &init.frames[0], key, None, next);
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
    let endpoint = |local, name| PairEndpoint { local, name, app: "", how: "both" };
    let mut ask = pair_dial(desk, 1, endpoint(true, "desk"), Some(&key), None);
    let mut old = greeting(&ask.frames[0]).unwrap().into_map();
    old.remove("r");
    let reply = pair_accept(phone, 1, endpoint(true, "phone"), &hello(old.into()), Some(&key), None, None);
    let back = frame(phone, &frame(desk, &reply));
    assert!(frame(desk, &back).state.unwrap().live);
    desk.now = 20_000;
    let ping = pair_due(desk, 1);
    frame(desk, &frame(phone, &ping));
    assert!(pair_state(desk, 1).unwrap().live);
    pair_close(desk, 1);
    for local in [true, false] {
        ask = pair_dial(desk, 1, endpoint(local, "desk"), Some(&key), None);
        let reply = pair_accept(phone, 2, endpoint(local, "phone"), &ask.frames[0], None, None, None);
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

#[test]
fn a_malformed_phone_cursor_does_not_truncate_the_mirror() {
    let mut device = Device::new([]);
    let d = &mut device.core;
    pair_texts(d, "{}");
    pair_list(d, r#"[{"id":9}]"#, true);
    pair_page(d, None).unwrap();
    assert!(pair_page(d, Some(r#"{"items":[{"id":1}],"next":"1"}"#)).is_none());
    assert_eq!(pair_order(d), [9]);
    pair_page(d, None).unwrap();
    let done = pair_page(d, Some(r#"{"items":[{"id":2}],"next":null}"#)).unwrap();
    assert!(done.ask.is_none());
    assert_eq!(pair_order(d), [2]);
}

#[test]
fn only_a_complete_read_can_replace_the_conversation_list() {
    let mut device = Device::new([]);
    let d = &mut device.core;
    pair_texts(d, "{}");
    pair_list(d, r#"[{"id":9}]"#, true);
    let first = pair_page(d, None).unwrap();
    assert_eq!(first.ask.as_deref(), Some(r#"{"limit":250,"offset":0,"pinned":true}"#));
    let next = pair_page(d, Some(r#"{"items":[{"id":1,"date":8,"archived":true}],"next":1}"#)).unwrap();
    assert_eq!(next.ask.as_deref(), Some(r#"{"limit":250,"offset":1,"pinned":false}"#));
    assert_eq!(pair_order(d), [9]);
    pair_stale(d, None);
    let done = pair_page(d, Some(r#"{"items":[{"id":1,"date":7},{"id":2,"date":10}]}"#)).unwrap();
    assert!(done.changed && done.ask.is_none());
    assert_eq!(done.gone, [9]);
    assert_eq!(pair_order(d), [2, 1]);
    assert_eq!(pair_visible(d, true, 0), r#"[{"id":1,"date":8,"archived":true}]"#);
    assert_eq!(pair_visible(d, false, 10), "[]");
    let index = pair_index(d);
    assert!(index.whole && !index.current && index.archived == 1);
}

#[test]
fn stale_responses_and_late_disk_completions_cannot_hide_new_rows() {
    let mut device = Device::new([]);
    let d = &mut device.core;
    pair_texts(d, "{}");
    assert_eq!(pair_open_read(d, 7, None, true, false), PairOpenRead { wait_for: None, refresh: false, local_limit: Some(300) });
    assert_eq!(pair_open_read(d, 7, Some(12), false, false).wait_for, Some(12));
    let read = pair_read(d, 7, 10, false);
    pair_stale(d, Some(7));
    let a = pair_arrival(d, 7, "[1]", read.want, false, read.revision);
    assert!(a.record.is_some());
    assert!(pair_open_read(d, 7, Some(10), false, true).refresh);
    assert!(!pair_open_read(d, 7, Some(10), false, false).refresh);
    let again = pair_read(d, 7, 10, false);
    assert!(again.limit > 0);
    let b = pair_arrival(d, 7, "[2]", again.want, false, again.revision);
    assert!(!pair_saved(d, 7, a.revision));
    assert!(pair_saved(d, 7, b.revision));
    assert_eq!(pair_read(d, 7, 10, false).limit, 0);
    pair_edited(d, Some(7));
    let edit = pair_read(d, 7, 10, false);
    assert!(edit.wait);
    let same = pair_arrival(d, 7, "[2]", edit.want, false, edit.revision);
    assert!(!same.retry && same.record.is_none());
    assert_eq!(pair_messages(d, 7, None), "[2]");
}

#[test]
fn an_old_read_receipt_cannot_mark_a_newer_text_as_seen() {
    let mut device = Device::new([]);
    let d = &mut device.core;
    pair_texts(d, "{}");
    pair_list(d, r#"[{"id":4,"unread":true,"date":42}]"#, true);
    let mark = pair_mark_here(d, 4);
    assert!(mark.changed);
    assert_eq!(mark.record, r#"{"4":42}"#);
    assert_eq!(pair_read_debts(d), [4]);
    pair_list(d, r#"[{"id":4,"unread":true,"date":43}]"#, false);
    assert_eq!(pair_receipted(d, 4), "{}");
    assert!(pair_cached(d, 4).unwrap().contains(r#""unread":true"#));
}

#[test]
fn windowed_transfers_wait_for_a_whole_first_chunk_and_confirm_both() {
    let n = PIECE as i64;
    let batch = pair_upload_batch(2 * n + 1, 0, true).unwrap();
    assert!(batch.window);
    assert_eq!(batch.ranges, [PairRange { start: 0, end: n }]);
    assert!(!pair_upload_batch(2 * n, 0, true).unwrap().window);
    assert!(pair_upload_batch(0, 0, true).is_none());
    assert!(pair_upload_batch(12 * 1024 * 1024 + 1, 0, true).is_none());
    let next = pair_upload_batch(2 * n + 1, n, true).unwrap();
    assert_eq!(next.ranges, [PairRange { start: n, end: 2 * n }, PairRange { start: 2 * n, end: 2 * n + 1 }]);
    let receipt = |have| json!({"have":have}).to_string();
    assert_eq!(pair_uploaded(next.clone(), vec![receipt(2 * n), receipt(n)]), None);
    assert_eq!(pair_uploaded(next, vec![receipt(2 * n + 1), receipt(n)]), Some(2 * n + 1));
    assert_eq!(pair_part_offsets(n, 2 * n + 1, n, true, 1, false), [n, 2 * n]);
    assert_eq!(pair_part_offsets(n, 2 * n + 1, n, true, 1, true), [n]);
    assert_eq!(pair_part_offsets(n, 2 * n + 1, n - 1, true, 1, false), [n]);
    assert!(pair_part_valid(0, None, 0, 0, false));
    assert!(!pair_part_valid(0, None, n, 0, false));
    assert!(!pair_part_valid(n, Some(2 * n + 1), 2 * n, n, true));
    assert!(!pair_part_valid(n, Some(2 * n + 1), 2 * n + 1, n - 1, true));
    assert!(pair_part_valid(n, Some(2 * n + 1), 2 * n + 1, n - 1, false));
}

#[test]
fn pressure_evicts_rows_but_does_not_repeat_a_complete_read() {
    let d = &mut Core::default();
    let page = Json::List((1..=64_i64).rev().map(|i| json!({"kind":"sms","id":i,"date":i})).collect()).to_string();
    for id in 1..=12 {
        let read = pair_read(d, id, 120, false);
        let fetched = pair_arrival(d, id, &page, read.want, false, read.revision);
        assert!(pair_saved(d, id, fetched.revision));
    }
    assert_eq!(pair_trim(d, None, vec![1], true), [2, 3, 4, 5]);
    assert!(pair_resident(d, 1));
    assert!(!pair_resident(d, 2));
    assert!(pair_rows(d, 2, &page, 120, false, Some(true)));
    assert_eq!(pair_read(d, 2, 120, false).limit, 0);
    pair_stale(d, Some(3));
    assert!(pair_rows(d, 3, &page, 120, false, Some(true)));
    let stale = pair_read(d, 3, 120, false);
    assert!(stale.window && !stale.wait && stale.limit == 40);
    pair_edited(d, None);
    assert!(pair_rows(d, 4, &page, 120, false, Some(true)));
    assert!(pair_read(d, 4, 120, false).wait);
    pair_clear_cache(d);
    assert!(pair_rows(d, 5, &page, 120, false, Some(true)));
    assert_eq!(pair_read(d, 5, 120, false).limit, 120);
}
