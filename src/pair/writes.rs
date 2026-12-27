//! Decisions between the host's atomic file replacements. Only operation
//! descriptors cross this boundary. Pending bytes, keys and futures stay put.
use crate::settings::record::{settings_delay, settings_place};
use crate::{calls, names, wire};

names! {
    pub enum MirrorMutation { Write, Forget, Clear }
    pub enum DeskPersist { Skip, Delta, Snapshot }
    pub enum MirrorFile { Ignore, Record, Thread }
}
wire! {
    pub struct MirrorPending { pub kind:MirrorMutation, pub thread:Option<i64> }
    pub struct MirrorQueue {
        pub generation:i64, pub replace:Option<u32>, pub cancel:Vec<u32>,
    }
    pub struct MirrorPath { pub file:String, pub temp:String }
    pub struct DeskWriteState {
        pub torn:bool,pub fold:bool,pub marked:bool,pub previous:bool,
        pub same:bool,pub base:bool,pub revision:bool,
    }
    pub struct DeskSaveTimer {pub delay:i64,pub ordinary:bool}
    pub struct DeskSigning {pub local:bool, pub vault:bool}
}

calls! {
    now {
        /// Preserve the first write's position, and every earlier clear. The
        /// host transfers the cancelled futures to the cancelling operation.
        pub fn mirror_queue(pending:Vec<MirrorPending>, add:MirrorPending, generation:i64)->MirrorQueue {
            use MirrorMutation::*;
            let mut cancel=Vec::new();
            let mut replace=None;
            for (index,old) in pending.into_iter().enumerate() {
                if add.kind==Clear {
                    if old.kind!=Clear {cancel.push(index as u32)}
                } else if old.kind==Write && old.thread==add.thread {
                    match add.kind {
                        Write=>replace=Some(index as u32),
                        Forget=>cancel.push(index as u32),
                        Clear=>unreachable!(),
                    }
                    break
                }
            }
            MirrorQueue{generation:generation+i64::from(add.kind==Clear),replace,cancel}
        }
        pub fn mirror_path(folder:&str,thread:Option<i64>,sequence:i64)->MirrorPath {
            let name=thread.map_or_else(|| "list".into(),|id|format!("t{id}"));
            let file=format!("{folder}/{name}.bin");
            MirrorPath{temp:format!("{file}.{sequence}.tmp"),file}
        }
        pub fn mirror_file(name:&str)->MirrorFile {
            if !name.ends_with(".bin") {MirrorFile::Ignore}
            else if name.starts_with('t') {MirrorFile::Thread}
            else {MirrorFile::Record}
        }
        pub fn mirror_idle()->i64 {200}
        pub fn desk_persist(state:DeskWriteState)->DeskPersist {
            if state.torn || !state.previous {return DeskPersist::Snapshot}
            if state.same && !(state.fold && state.marked) {return DeskPersist::Skip}
            if state.base && state.revision {DeskPersist::Delta} else {DeskPersist::Snapshot}
        }
        pub fn desk_revision(keys:Vec<String>,fold:bool,micros:i64,process:i64,writes:i64)->Option<String> {
            keys.iter().any(|key| match settings_place(key).as_str(){
                "activity"=>true,"marks"=>!fold,_=>false
            }).then(||format!("{micros}-{process}-{writes}"))
        }
        pub fn desk_save_timer(mac:bool, key:Option<&str>, ordinary:bool, bookkeeping:bool)->DeskSaveTimer {
            let fast=settings_delay("");
            let delay=settings_delay(key.unwrap_or_default());
            let slow=mac && delay>fast;
            let delay=if ordinary || slow && bookkeeping {0} else if slow {delay} else {fast};
            DeskSaveTimer{ordinary:!slow,delay}
        }
        pub fn desk_signing(mac:bool, keychain:bool, signed:bool)->DeskSigning {
            let local=mac && (!keychain || !signed);
            DeskSigning{local,vault:keychain && !local}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn queue_and_save_recordings() {
        use MirrorMutation::*;
        let mut rows = include_str!("../../vectors/desktop_writes_v1.txt").lines();
        for row in rows.by_ref().take(6) {
            let (ops, expected) = row.split_once('=').unwrap();
            let mut pending = Vec::new();
            let mut handles = Vec::new();
            let mut generation = 0;
            for step in ops.split(' ') {
                let kind = match step {
                    "c" => Clear,
                    s if s.starts_with('f') => Forget,
                    _ => Write,
                };
                let thread = step[1..].parse::<i64>().ok();
                let result = mirror_queue(pending.clone(), MirrorPending { kind, thread }, generation);
                generation = result.generation;
                if result.replace.is_some() {
                    continue;
                }
                for i in result.cancel.into_iter().rev() {
                    pending.remove(i as usize);
                    handles.remove(i as usize);
                }
                pending.push(MirrorPending { kind, thread });
                let name = thread.map_or_else(|| "list".into(), |id| format!("t{id}"));
                handles.push(match kind {
                    Clear => format!("c{generation}"),
                    Forget => format!("f{name}"),
                    Write => format!("w{name}"),
                });
            }
            assert_eq!(handles.join(" "), expected);
        }
        for n in 0..128 {
            let got = desk_persist(DeskWriteState {
                torn: n & 1 != 0,
                fold: n & 2 != 0,
                marked: n & 4 != 0,
                previous: n & 8 != 0,
                same: n & 16 != 0,
                base: n & 32 != 0,
                revision: n & 64 != 0,
            });
            assert_eq!(format!("{got:?}"), rows.next().unwrap());
        }
        for mac in [false, true] {
            for key in ["", "analytics_queue"] {
                for ordinary in [false, true] {
                    for bookkeeping in [false, true] {
                        assert_eq!(desk_save_timer(mac, Some(key), ordinary, bookkeeping).delay.to_string(), rows.next().unwrap());
                    }
                }
            }
        }
        for keychain in [false, true] {
            for mac in [false, true] {
                for signed in [false, true] {
                    let plan = desk_signing(mac, keychain, signed);
                    assert_eq!(format!("{} {}", plan.local, plan.vault), rows.next().unwrap());
                }
            }
        }
        assert!(rows.next().is_none());
    }

    #[test]
    fn old_paths_and_revision_tags() {
        assert_eq!(mirror_path("d", None, 1).file, "d/list.bin");
        assert_eq!(mirror_path("d", Some(7), 2).temp, "d/t7.bin.2.tmp");
        assert_eq!(mirror_file("t7.bin"), MirrorFile::Thread);
        assert_eq!(mirror_file("t7.bin.1.tmp"), MirrorFile::Ignore);
        assert_eq!(desk_revision(vec!["voice_read".into()], false, 123, 4, 5).as_deref(), Some("123-4-5"));
        assert_eq!(desk_revision(vec!["voice_read".into()], true, 123, 4, 5), None);
        assert!(desk_revision(vec!["fs_seen".into()], true, 123, 4, 5).is_some());
    }
}
