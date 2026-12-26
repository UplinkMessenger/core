use super::*;
use crate::running::tests::Device;
use serde::Deserialize;
use serde_json::{Value, json};

/// What the Dart answered that kept these before (`vectors/chats_v1.json`).
#[derive(Deserialize)]
struct Run {
    base: i64,
    notes: bool,
    /// Whether how the conversations stood was noted before the first step.
    found: bool,
    start: Value,
    steps: Vec<Step>,
}
#[derive(Deserialize)]
struct Step {
    now: i64,
    op: Vec<Value>,
    said: Value,
    read: Value,
    changed: Vec<String>,
    marks: Value,
    history: (Option<i64>, Option<i64>, Option<u32>, Value),
    unread: Value,
    list: Value,
    state: Value,
}

fn text(value: &Value) -> &str {
    value.as_str().unwrap()
}

fn past(rows: &Value) -> Vec<PastRow> {
    let row = |row: &Value| PastRow {
        body: text(&row[0]).into(),
        at: row[1].as_i64().unwrap(),
        out: row[2].as_bool().unwrap(),
        mid: row[3].as_str().unwrap_or_default().into(),
        kept: 0,
    };
    rows.as_array().unwrap().iter().map(row).collect()
}

fn state(chats: &mut Chats) -> Value {
    let all: Value = serde_json::from_slice(&chats.export()).unwrap();
    let short = |t: &Value| {
        let rows = t["rows"].as_array().unwrap();
        let shown: Vec<_> =
            rows[rows.len().saturating_sub(40)..].iter().map(|r| json!([r["i"], r["b"], r["t"], r["o"], r["s"], r["n"], r["m"], r["k"]])).collect();
        (text(&t["a"]).to_owned(), json!([t["m"], t["u"], t["ra"], t["ar"], t["p"], t["mu"], t["d"], shown, rows.len()]))
    };
    let threads: serde_json::Map<_, _> = all["threads"].as_array().unwrap().iter().map(short).collect();
    json!({ "next": all["next"], "threads": threads })
}

/// Does one step, and gives what it answered as the recording has it.
fn step(core: &mut Core, op: &[Value]) -> Value {
    let id = |core: &Core, name: &Value| core.chats.with(text(name)).map_or(-1, |t| core.chats.all[t].head.id);
    let state = |at: &Value| at.as_str().map(|it| ChatState::named(it).unwrap());
    match text(&op[0]) {
        "in" => {
            let kept = chat_in(core, text(&op[1]), text(&op[2]), op[3].as_i64().unwrap(), op[4].as_bool().unwrap(), op[5].as_str());
            return json!([kept.at, kept.added]);
        }
        "out" => return json!(chat_out(core, text(&op[1]), text(&op[2]), op[3].as_i64(), op[4].as_str(), state(&op[5]))),
        "state" => chat_state(core, op[1].as_i64().unwrap(), state(&op[2]).unwrap()),
        "take_back" => chat_take_back(core, op[1].as_i64().unwrap()),
        "delete_row" => {
            chat_delete_row(core, op[1].as_i64().unwrap());
        }
        "call" => chat_call(core, text(&op[1]), text(&op[2]), op[3].as_i64().unwrap(), op[4].as_bool().unwrap()),
        "read_up_to" => return json!(chat_read_up_to(core, text(&op[1]), op[2].as_i64().unwrap())),
        "read" => chat_read(core, id(core, &op[1])),
        "open" => chat_open(core, id(core, &op[1])),
        "archive" => chat_mark(core, id(core, &op[1]), ChatMark::Archived, op[2].as_bool().unwrap()),
        "flag" => chat_mark(core, id(core, &op[1]), ChatMark::named(text(&op[2])).unwrap(), op[3].as_bool().unwrap()),
        "draft" => chat_draft(core, id(core, &op[1]), text(&op[2])),
        "delete" => chats_delete(core, vec![id(core, &op[1])]),
        "marks" => {
            let said = op[1].as_object().unwrap().iter().map(|(name, at)| ChatSaid { name: name.clone(), at: at.as_i64().unwrap() });
            chats_take_marks(core, said.collect());
        }
        "friends" => {
            let names = |at: &Value| at.as_array().unwrap().iter().map(|it| text(it).to_owned()).collect::<Vec<_>>();
            let (yes, all) = (names(&op[1]), names(&op[2]));
            return json!(chats_friends(core, yes.iter().map(String::as_str).collect(), all.iter().map(String::as_str).collect()));
        }
        "thread" => {
            chat_with(core, text(&op[1]));
        }
        "keep" => return json!(chat_keep_history(core, text(&op[1]), past(&op[2]), op[3].as_i64())),
        other => panic!("{other}"),
    }
    Value::Null
}

/// Where a device keeps its conversations: a file of its own, or the blocks a browser was handed.
enum Kept {
    File(std::path::PathBuf),
    Blocks,
}

impl Kept {
    fn shelf(&self, device: &Device) -> Desk {
        match self {
            Self::File(path) => open(Some(path.to_str().unwrap()), &[], 0).unwrap(),
            Self::Blocks => open(None, &device.blocks(), 0).unwrap(),
        }
    }
}

/// Runs a recording and compares everything after every step. The core is put away and opened again all along.
fn replay(run: &Run, n: usize, kept: &Kept) {
    let mut device = Device::new([]);
    let shelf = kept.shelf(&device);
    let mut threads = serde_json::Map::new();
    device.now = run.steps[0].now;
    device.turn(|core| {
        *core.chats = Chats::on(shelf, run.base, Marks::default());
        core.chats.notes = run.notes;
        if !run.start.is_null() {
            assert!(chats_import(core, run.start.to_string().as_bytes()));
            if run.found {
                chats_find_marks(core);
            }
        }
        chats_friends(core, vec!["maya", "Sam", "kim@relay.example"], vec!["maya", "Sam", "kim@relay.example", "nobody"]);
    });
    for (i, one) in run.steps.iter().enumerate() {
        // The clock may go back.
        device.now = one.now;
        if i % 3 == n % 3 {
            let was = std::mem::take(&mut *device.core.chats);
            let shelf = kept.shelf(&device);
            let again = Chats::on(shelf, run.base, Marks::default());
            // The rest is told again when a core is opened, but for what is only of the moment.
            *device.core.chats = Chats { marks: was.marks, friends: was.friends, notes: was.notes, open: was.open, rev: was.rev, ..again };
            for (it, had) in device.core.chats.all.iter_mut().zip(&was.all) {
                it.rev = had.rev;
            }
        }
        device.asked.clear();
        let before: Vec<_> = device.core.chats.all.iter().map(|it| (it.head.address.clone(), it.rev)).collect();
        let rev = device.core.chats.rev;
        let place = format!("run {n}, step {i}: {}", json!(one.op));
        let list = |core: &Core| super::chats(core, true).unwrap().chats;
        let mut lines = list(&device.core);
        let (said, news) = device.turn(|core| (step(core, &one.op), super::chats(core, false)));
        assert_eq!(said, one.said, "{place}");
        // Who took in what changed has the list as it is.
        if let Some(news) = news {
            lines.retain(|it| !news.gone.contains(&it.id));
            for line in news.chats {
                match lines.iter_mut().find(|it| it.id == line.id) {
                    Some(had) => *had = line,
                    None => lines.push(line),
                }
            }
        }
        assert_eq!(lines, list(&device.core), "what changed, {place}");
        let noted: Vec<_> = device.asked.iter().map(|it| told(&it.given)).map(|it| json!([it.0, it.1])).collect();
        assert_eq!(json!(noted), one.read, "read, {place}");
        let chats = &device.core.chats;
        let mut changed: Vec<_> = chats
            .all
            .iter()
            .filter(|it| it.rev != before.iter().find(|had| had.0 == it.head.address).map_or(0, |had| had.1))
            .map(|it| it.head.address.clone())
            .collect();
        if chats.rev != rev {
            changed.push(String::new());
        }
        let joined = one.op[0] == "friends" && one.said == true;
        if !joined {
            changed.sort();
            let mut expected = one.changed.clone();
            expected.sort();
            assert_eq!(changed, expected, "changed, {place}");
        }
        assert_eq!(serde_json::from_str::<Value>(&chats.marks.to_keep()).unwrap(), one.marks, "marks, {place}");
        device.turn(|core| {
            let (since, before, most, expected) = &one.history;
            let short = |rows: &[PastRow]| {
                let end = rows.len().saturating_sub(6);
                let shown = rows.iter().enumerate().filter(|(i, _)| *i < 6 || *i >= end);
                shown.map(|(_, r)| json!([r.body, r.at, r.out, Some(&r.mid).filter(|mid| !mid.is_empty()), r.kept])).collect::<Vec<_>>()
            };
            let history: serde_json::Map<_, _> =
                chats_history(core, *most, *since, *before).iter().map(|c| (c.address.clone(), json!(short(&c.rows)))).collect();
            assert_eq!(&Value::Object(history), expected, "history, {place}");
            if run.notes {
                chats_notes(core, true);
            }
            let unread: Vec<_> = core.chats.all.iter().filter(|it| it.head.unread).map(|it| (it.head.id, it.head.address.clone())).collect();
            let unread: serde_json::Map<_, _> = unread
                .into_iter()
                .map(|(id, address)| {
                    let it = chat_unread(core, id, 3);
                    (address, json!([it.total, it.rows.iter().map(|r| r.id).collect::<Vec<_>>()]))
                })
                .collect();
            assert_eq!(Value::Object(unread), one.unread, "unread, {place}");
            // Only the conversations a step changed are in the recording.
            let gone: Vec<String> = serde_json::from_value(one.state["gone"].clone()).unwrap();
            threads.retain(|address, _| !gone.contains(address));
            threads.extend(one.state["threads"].as_object().unwrap().clone());
            let expected = json!({ "next": one.state["next"], "threads": threads });
            assert_eq!(state(&mut core.chats), expected, "state, {place}");
        });
        // The face puts the list in order. It has what it needs for that, and what each line says.
        let list = list(&device.core);
        for (archived, lines) in one.list.as_array().unwrap().iter().enumerate() {
            let shown = list
                .iter()
                .filter(|it| it.archived == (archived == 1) && (it.last.is_some() || it.draft.is_some() || (run.notes && it.address == NOTES)));
            let line = |it: &ChatLine| {
                let last = it.last.as_ref();
                let at = last.map_or(it.made, |row| row.at).min(one.now);
                json!([it.address, at, it.unread, last.is_some_and(|row| row.state == ChatState::Failed), it.draft, last.map(|row| &row.body)])
            };
            let mut shown: Vec<_> = shown.map(|it| line(it).to_string()).collect();
            let mut expected: Vec<_> = lines.as_array().unwrap().iter().map(Value::to_string).collect();
            shown.sort();
            expected.sort();
            assert_eq!(shown, expected, "list, {place}");
        }
    }
}

fn told(given: &[u8]) -> (String, i64) {
    use crate::wire::{In, Take};
    let mut from = In::new(given);
    (String::take(&mut from).unwrap(), i64::take(&mut from).unwrap())
}

/// A new folder, gone when the test is over.
struct Folder(std::path::PathBuf);

impl Folder {
    fn new(name: &str) -> Self {
        let path = std::env::temp_dir().join(format!("uplink-core-{}-{name}", std::process::id()));
        std::fs::create_dir_all(&path).unwrap();
        Self(path)
    }
    fn file(&self, name: &str) -> String {
        self.0.join(name).to_str().unwrap().into()
    }
}
impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

#[test]
fn the_same_comes_of_everything_as_did_in_dart() {
    let file = std::env::var("CHATS").unwrap_or(concat!(env!("CARGO_MANIFEST_DIR"), "/vectors/chats_v1.json").into());
    let runs: Vec<Run> = serde_json::from_slice(&std::fs::read(file).unwrap()).unwrap();
    let folder = Folder::new("replay");
    std::thread::scope(|scope| {
        let (runs, folder) = (&runs, &folder);
        for part in 0..8 {
            scope.spawn(move || {
                for (n, run) in runs.iter().enumerate().filter(|(n, _)| n % 8 == part) {
                    replay(run, n, &Kept::Blocks);
                    replay(run, n, &Kept::File(folder.0.join(n.to_string())));
                }
            });
        }
    });
}

#[test]
fn half_an_emoji_an_old_version_kept_is_read_all_the_same() {
    let old = br#"{"next":9,"threads":[{"id":3,"a":"@maya","m":5,"d":"half \ud83d","rows":[{"i":7,"b":"\ud83d\ude80 cut \ud83d","t":6}]}]}"#;
    let mut device = Device::new([]);
    assert!(device.turn(|core| chats_import(core, old)));
    let line = &super::chats(&device.core, true).unwrap().chats[0];
    assert_eq!((line.draft.as_deref(), line.last.as_ref().unwrap().body.as_str()), (Some("half \u{fffd}"), "\u{1f680} cut \u{fffd}"));
    assert_eq!((line.read_at, line.unread), (6, false), "read, from before there were read marks");
    assert!(!device.turn(|core| chats_import(core, b"{\"threads\":7}")));
}

#[test]
fn what_an_older_version_went_on_with_is_taken_in_again() {
    let folder = Folder::new("older");
    let mut device = Device::new([]);
    device.now = 1000;
    let begin = |device: &mut Device| {
        device.turn(|core| {
            chats_begin(core, Some(&folder.file("chats")), 0).unwrap();
            chats_friends(core, vec!["maya"], vec!["maya"]);
        });
    };
    begin(&mut device);
    let went = device.turn(|core| {
        chat_in(core, "@maya", "hello", 900, true, Some("a"));
        chat_out(core, "@maya", "hi", None, Some("b"), None)
    });
    let ours = device.turn(chats_export);
    // The core's own is what is here already, or less.
    device.turn(|core| chat_in(core, "@maya", "more", 1100, true, Some("c")));
    device.turn(|core| assert!(chats_import(core, &ours)));
    let words = |device: &mut Device| {
        let id = device.core.chats.all[0].head.id;
        device.turn(|core| chat_rows(core, id, 0)).iter().rev().map(|row| (row.body.clone(), row.state)).collect::<Vec<_>>()
    };
    let more = ("more".to_owned(), ChatState::Received);
    assert_eq!(words(&mut device), [("hello".into(), ChatState::Received), ("hi".into(), ChatState::Sending), more.clone()]);
    // An older version read it, went on, and wrote it without the core's sign.
    let mut old: Value = serde_json::from_slice(&ours).unwrap();
    old.as_object_mut().unwrap().remove("core");
    let rows = old["threads"][0]["rows"].as_array_mut().unwrap();
    rows[1]["s"] = json!("delivered");
    rows.push(json!({"i": went + 1, "b": "then", "t": 1050, "o": true, "s": "sent", "m": "d", "k": 1050}));
    old["threads"][0]["mu"] = json!(true);
    for _ in 0..2 {
        device.turn(|core| assert!(chats_import(core, old.to_string().as_bytes())));
        let then = ("then".to_owned(), ChatState::Sent);
        assert_eq!(words(&mut device), [("hello".into(), ChatState::Received), ("hi".into(), ChatState::Delivered), then, more.clone()]);
        assert!(device.core.chats.all[0].head.muted);
        begin(&mut device);
    }
}

#[test]
fn many_find_room_in_one_place() {
    for shelf in [Desk::default(), Desk(Box::new(database::Database::open(None, 0).unwrap()))] {
        let mut chats = Chats::on(shelf, 0, Marks::default());
        let t = chats.thread("@maya", 0);
        let mut times: Vec<i64> = (0..300).map(|n| n * 10_000).collect();
        // All between two that are here, from either end, and one after another at the same time.
        times.extend((1..900).map(|n| 1_500_000 + n));
        times.extend((1..900).map(|n| 1_409_999 - n));
        times.extend([1_200_000; 900]);
        for (n, &at) in times.iter().enumerate() {
            let row = chats.new_row(Row::said(&n.to_string(), at, false, ChatState::Received, None), 0);
            chats.insert(t, row);
        }
        let thread = chats.all[t].head.id;
        let stand: Vec<_> = chats.rows(thread).into_iter().map(|it| (it.row.at, it.row.id)).collect();
        assert_eq!(stand.len(), times.len());
        assert!(stand.is_sorted(), "by when they were written, and those of one time as they came");
    }
}

#[test]
fn a_time_no_calendar_has_does_no_harm() {
    let mut device = Device::new([]);
    device.now = 1_700_000_000_000;
    device.turn(|core| {
        chats_friends(core, vec!["maya"], vec!["maya"]);
        for at in [i64::MIN, i64::MAX, 0, -1] {
            let name = at.to_string();
            chat_in(core, "@maya", "now", at, true, Some(&name));
            chat_in(core, "@maya", "then", at, false, None);
            chat_out(core, "@maya", "mine", Some(at), Some(&format!("mine {at}")), None);
            chat_call(core, "@maya", "a call", at, false);
            chat_read_up_to(core, "@maya", at);
            chats_take_marks(core, vec![ChatSaid { name: "archived:@maya".into(), at }]);
            chat_keep_history(core, "@maya", vec![PastRow { body: "past".into(), at, out: false, mid: String::new(), kept: at }], Some(at));
        }
        let id = chat_with(core, "@maya");
        chat_mark(core, id, ChatMark::Archived, true);
        assert!(chat_rows(core, id, 0).iter().all(|row| row.at.abs() <= 8_640_000_000_000_000 + 9));
    });
}

#[test]
fn a_turn_that_fails_leaves_nothing_behind() {
    let folder = Folder::new("fails");
    let begin = |core: &mut Core| chats_begin(core, Some(&folder.file("chats")), 0).unwrap();
    let mut device = Device::new([]);
    device.turn(begin);
    device.turn(|core| chat_in(core, "@maya", "one", 5, true, None));
    let failed = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        device.turn(|core| {
            chat_in(core, "@maya", "two", 6, true, None);
            panic!("half way");
        })
    }));
    assert!(failed.is_err());
    // Whoever runs it opens another.
    let mut device = Device::new([]);
    device.turn(begin);
    let chats = super::chats(&device.core, true).unwrap().chats;
    assert_eq!((chats.len(), chats[0].last.as_ref().unwrap().body.as_str()), (1, "one"));
}

#[test]
fn a_damaged_database_is_put_aside_and_a_newer_one_refused() {
    let folder = Folder::new("refused");
    let begin = |name: &str| Device::new([]).turn(|core| chats_begin(core, Some(&folder.file(name)), 0));
    let text = "no database, but long enough to be looked at as one".repeat(99);
    std::fs::write(folder.file("text"), &text).unwrap();
    assert_eq!(begin("text").ok(), Some(false));
    assert_eq!(std::fs::read_to_string(folder.file("text.unreadable-0")).unwrap(), text);

    assert_eq!(begin("newer").ok(), Some(false));
    rusqlite::Connection::open(folder.file("newer")).unwrap().pragma_update(None, "user_version", 99).unwrap();
    assert_eq!(begin("newer").err().unwrap().0, "it was written by a newer version");
    assert!(open(None, &[Block { name: "rows-0".into(), bytes: Some(b"[".to_vec()) }], 0).is_err());
}

#[test]
fn the_form_before_is_written_again_after_a_while() {
    let mut device = Device::new([]);
    let mut again = |now: i64| {
        device.now = now;
        device.turn(|core| chats_export_again(core, 100)).is_some()
    };
    // A clock put back is no reason to wait for it.
    assert_eq!([1000, 1099, 1100, 1150, 900, 950].map(&mut again), [true, false, true, false, true, false]);
}

#[test]
fn a_database_says_whether_what_was_kept_before_is_in_it() {
    let folder = Folder::new("begun");
    let mut device = Device::new([]);
    let begin = |core: &mut Core| chats_begin(core, Some(&folder.file("chats")), 0).unwrap();
    assert!(!device.turn(begin));
    // Something came in before that was done.
    device.turn(|core| chat_in(core, "@maya", "first", 5, true, None));
    assert!(!device.turn(begin));
    let old = json!({"next": 9, "threads": [{"id": 1, "a": "@Maya", "m": 0, "rows": [{"i": 1, "b": "old", "t": 2, "s": "received"}]}]}).to_string();
    assert!(device.turn(|core| chats_import(core, old.as_bytes())));
    let chats = super::chats(&device.core, true).unwrap().chats;
    assert_eq!(chats.iter().map(|chat| chat.address.as_str()).collect::<Vec<_>>(), ["@maya"]);
    assert_eq!(device.turn(|core| chat_rows(core, chats[0].id, 0)).len(), 2);
    assert!(device.turn(begin));
}

/// Told by `cargo test --release -- --ignored --nocapture long_history`: what everyday turns take in a conversation of
/// 200,000 messages.
#[test]
#[ignore = "takes a while, and tells times rather than right from wrong"]
fn long_history() {
    let folder = Folder::new("long");
    let rows: Vec<_> = (0..200_000_i64)
        .map(|i| json!({"i": i + 1, "b": format!("message {i} of a long talk about this and that"), "t": i * 60_000, "o": i % 3 == 0, "s": if i % 3 == 0 { "delivered" } else { "received" }, "m": format!("{i:032x}"), "k": i * 60_000 + 5}))
        .collect();
    let old = json!({"next": 200_001, "threads": [{"id": 3, "a": "@maya", "m": 0, "ra": 199_999 * 60_000_i64, "rows": rows}]}).to_string();
    for file in [Some(folder.file("chats")), None] {
        let mut device = Device::new([]);
        device.now = 200_000 * 60_000;
        let mut took = |name: &str, times: u32, what: &mut dyn FnMut(&mut Core, i64)| {
            let began = std::time::Instant::now();
            for i in 0..times {
                device.now += 1000;
                device.turn(|core| what(core, i64::from(i)));
            }
            println!("{:>10} {name}: {:?}", if file.is_some() { "database" } else { "memory" }, began.elapsed() / times);
        };
        took("open", 1, &mut |core, _| {
            chats_begin(core, file.as_deref(), 0).unwrap();
        });
        took("friends", 1, &mut |core, _| {
            chats_friends(core, vec!["maya"], vec!["maya"]);
        });
        took("import", 1, &mut |core, _| assert!(chats_import(core, old.as_bytes())));
        if file.is_some() {
            took("open again", 5, &mut |core, _| {
                chats_begin(core, file.as_deref(), 0).unwrap();
            });
            took("friends", 1, &mut |core, _| {
                chats_friends(core, vec!["maya"], vec!["maya"]);
            });
        }
        took("a message in", 200, &mut |core, i| {
            chat_in(core, "@maya", "something new", core.now, true, Some(&format!("in{i}")));
        });
        took("one from long ago", 200, &mut |core, i| {
            chat_in(core, "@maya", "something old", 5000 + i, false, Some(&format!("old{i}")));
        });
        took("a message out", 200, &mut |core, i| {
            chat_out(core, "@maya", "something said", None, Some(&format!("out{i}")), None);
        });
        took("the newest 60", 50, &mut |core, _| assert_eq!(chat_rows(core, 3, 60).len(), 60));
        took("a handover of 300", 5, &mut |core, i| {
            let row = |n: i64| PastRow { body: format!("handed {n}"), at: n * 660_000 + i, out: false, mid: format!("h{i}-{n}"), kept: 0 };
            assert_eq!(chat_keep_history(core, "@maya", (0..300).map(row).collect(), None), 300);
        });
        took("all since an hour ago", 5, &mut |core, _| {
            assert!(!chats_history(core, None, Some(core.now - 3_600_000), None).is_empty());
        });
        took("export", 1, &mut |core, _| assert!(chats_export(core).len() > 1_000_000));
    }
}
