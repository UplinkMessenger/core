use super::*;
use cache::*;

#[test]
fn every_pair_of_saved_limits_has_the_recorded_result() {
    let rows = Json::read(include_str!("../../../vectors/file_limits_v1.json")).unwrap();
    let rows = rows.list().unwrap();
    for row in rows {
        let text = row.get("current").unwrap().to_string();
        let current = files_cache_read(&text).unwrap();
        assert_eq!(files_cache_write(current.clone()).unwrap(), text);
        let tighter = row.get("tightens").unwrap().list().unwrap();
        assert_eq!(tighter.len(), rows.len());
        for (next, expected) in rows.iter().zip(tighter) {
            let next = files_cache_read(&next.get("current").unwrap().to_string()).unwrap();
            assert_eq!(files_cache_tighter(current.clone(), next), expected.bool().unwrap());
        }
    }
    for invalid in [r#"{"version":1,"days":7}"#, r#"{"version":1,"limitMiB":1024,"days":1}"#, r#"{"version":2,"limitMiB":256,"days":7}"#] {
        assert!(files_cache_read(invalid).is_none());
    }
}

#[test]
fn orphans_first_then_oldest_skipping_busy_and_unrecognized_paths() {
    let id = "12".repeat(16);
    let names = [id.clone(), format!("{id}.chunks"), format!("{id}.stream"), format!("../{id}"), format!("{id}.new")];
    assert_eq!(files_cache_names(names.iter().map(String::as_str).collect(), false), vec![id, names[2].clone()]);
    let entry = |id: &str, stream, parts, modified, busy| FilesCacheEntry { id: id.repeat(32), stream, parts, modified, busy };
    let entries = vec![
        entry("b", false, 1, 20, false),
        entry("c", true, 1, 30, false),
        entry("b", true, 2, 20, false),
        entry("d", false, 1, 10, false),
        entry("a", false, 0, 0, true),
        entry("G", false, 0, 0, false),
    ];
    assert_eq!(files_cache_order(entries.clone(), None), vec![1, 3, 0, 2]);
    assert_eq!(files_cache_order(entries, Some(true)), vec![1, 2]);
    assert!(!files_cache_remove(false, 0, 0, None, None, None, 0));
    assert!(files_cache_remove(true, 1, 20, None, None, Some(10), 10));
    assert!(!files_cache_remove(false, 1, 20, None, Some(20), Some(10), 10));
    assert!(files_cache_remove(false, 1, 20, None, Some(20), Some(10), 11));
}

#[test]
fn only_the_exact_answer_releases_the_held_names_once() {
    let core = &mut Core::default();
    let here = vec!["here".to_owned()];
    let there = vec!["there".to_owned()];
    assert!(files_sync_start(core, 1).is_some());
    assert!(files_sync_start(core, 1).is_none());
    files_sync_over(core, 1, here.clone(), there.clone(), false);
    assert!(files_sync_review(core, 1).unwrap().wake.is_none());
    core.now = DAY;
    files_sync_changed(core, 1);
    assert!(files_sync_start(core, 1).is_none());
    assert!(!files_sync_decide(core, 1, there.clone(), here.clone(), true));
    assert!(files_sync_decide(core, 1, here, there, true));
    assert_eq!(files_sync_start(core, 1).unwrap().allow, ["here", "there"]);
    files_sync_over(core, 1, vec![], vec![], true);
    core.now += DAY;
    assert!(files_sync_start(core, 1).unwrap().allow.is_empty());
}

#[test]
fn attachment_limits_are_decided_before_a_copy() {
    let paths = vec!["content://a/name.jpg".into(); 6];
    assert_eq!(files_picks(paths.clone(), vec![], false, false, false).problem.as_deref(), Some("many"));
    let accepted = files_picks(paths, vec![], false, true, false);
    assert_eq!(accepted.picks.len(), 5);
    assert!(accepted.picks.iter().all(|v| v.copy));
    assert!(files_picks(vec!["a".into()], vec![(512 << 20) + 1], false, false, true).problem.is_some());
    assert_eq!(files_follow(Some("a/b/c"), "a/b", Some("d")).as_deref(), Some("d/c"));
    assert_eq!(files_follow(Some("a/b/c"), "a/bb", None).as_deref(), Some("a/b/c"));
}

#[test]
fn a_clipboard_read_expires_and_cannot_spend_a_new_grant() {
    let core = &mut Core::default();
    let first = drop_arm(core, true).unwrap();
    let second = drop_arm(core, true).unwrap();
    assert!(!drop_armed(core, first, true, true, true));
    assert!(drop_armed(core, second, true, true, false));
    core.now = 2 * MINUTE;
    assert!(!drop_armed(core, second, true, true, true));
    let third = drop_arm(core, true).unwrap();
    assert!(!drop_armed(core, third, true, false, false));
    assert!(!drop_armed(core, third, true, true, false));
    let url = "https://tile.openstreetmap.org/1/0/1.png";
    assert!(drop_tile(url, "GET", true).is_some());
    assert!(drop_tile(url, "GET", false).is_none());
    assert!(drop_tile(&format!("{url}?x"), "GET", true).is_none());
    assert!(drop_place(f64::NAN, 10.0, false).is_none());
}
