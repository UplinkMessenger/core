use super::*;
use crate::json;
use crate::json::Json;
use std::sync::LazyLock;

static CASES: LazyLock<Json> = LazyLock::new(|| Json::read(include_str!("../../../vectors/stream_v1.json")).unwrap());

#[test]
fn player_ranges() {
    for row in CASES.get("ranges").unwrap().list().unwrap() {
        let r = row.list().unwrap();
        let got = range(r[0].str().unwrap(), r[1].int().unwrap());
        assert_eq!(Json::from(got.map(|(a, b)| json!([a, b]))), r[2], "{}", r[0]);
    }
}

#[test]
fn short_last_chunk_and_incomplete_write() {
    let case = CASES.get("resume").unwrap();
    let n = |key| case.get(key).unwrap().int().unwrap();
    let index = case.get("index").unwrap().list().unwrap().iter().map(|v| v.int().unwrap() as u8).collect::<Vec<_>>();
    let mut file = Partial::new(n("size"), n("chunk")).unwrap();
    assert!(file.resume(&index, n("length")));
    assert_eq!(file.bytes, n("bytes"));
    assert_eq!(file.next, 3);
    let held = file.held().iter().map(|&(a, b)| json!([a, b])).collect::<Vec<_>>();
    assert_eq!(Some(&Json::List(held)), case.get("held"));
    let plan = file.write(0, 5).unwrap();
    assert_eq!((plan.first, plan.last, plan.offset, plan.length), (1, 1, 786432, 262144));
    assert_eq!(plan.words(), [3, 0, 0, 0]);
    assert!(file.written(&plan));
    assert!(!file.written(&plan));
    let plan = file.write(0, 5).unwrap();
    assert_eq!((plan.first, plan.last), (3, 4));
    assert_eq!(plan.words(), [4, 0, 0, 0, 5, 0, 0, 0]);
    assert!(file.written(&plan));
    assert_eq!(file.bytes, file.size);
    assert_eq!(file.held(), [(0, file.size)]);
    assert!(file.write(0, 5).is_none());
    assert!(!file.resume(&index[1..], n("length")));
    assert!(file.held().is_empty());
}

#[test]
fn a_seek_protects_waiters_and_a_whole_download() {
    let mut file = Partial::new(1003, 10).unwrap();
    let mut reads = Reads::new(8, 160, &file);
    assert_eq!(reads.need(&file, 0, 0, true), Some(Need::Fetch(1, 0, 25)));
    assert_eq!(reads.ahead(&file, 1, Some(0)), [Need::Fetch(2, 26, 233)]);
    assert_eq!(reads.ahead(&file, 9, None), [Need::Fetch(3, 234, 441), Need::Fetch(4, 442, 649)]);
    assert_eq!(reads.need(&file, 3, 30, true), Some(Need::Waiting(2)));
    assert!(reads.seek(97, true).is_empty());
    assert_eq!(reads.seek(97, false), [3, 4]);
    assert_eq!(reads.need(&file, 97, 97, true), Some(Need::Fetch(5, 2522, 2547)));
    assert_eq!(reads.ahead(&file, 98, Some(970)), [Need::Fetch(6, 2548, 2618)]);
    assert_eq!(reads.need(&file, 9, 16, false), Some(Need::Fetch(7, 234, 441)));
    assert!(reads.finished(3).is_none());
    assert_eq!(reads.need(&file, 9, 16, true), Some(Need::Waiting(7)));
    let run = reads.finished(7).unwrap();
    let plan = file.write(run.first, run.last).unwrap();
    assert!(file.written(&plan));
    assert_eq!(reads.need(&file, 9, 10, true), Some(Need::Here));
    assert_eq!(reads.need(&file, 101, 101, true), None);
}

#[test]
fn empty_files_still_have_one_sealed_chunk() {
    let mut empty = Partial::new(0, 8).unwrap();
    assert_eq!(empty.sealed(0, 0), (0, TAG - 1));
    assert!(empty.resume(&[0; 4], 0));
    assert!(empty.held().is_empty());
    assert!(Partial::new(10, 0).is_none());
    assert!(Partial::new(i64::MAX, 10).is_none());
}
