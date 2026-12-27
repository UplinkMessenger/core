//! The disk limits stay in cache-limits.json. Only the host may open the directory, inspect without
//! following links, recheck busy entries and subtract bytes actually removed.
use crate::json::Json;
use crate::time::{DAY, MINUTE};
use crate::{calls, json, wire};
use std::collections::HashSet;

wire! {
    pub struct FileCachePaths {
        pub directory: String,
        pub whole: String,
        pub part: String,
        pub data: String,
        pub index: String,
    }
    pub struct FileCacheSchedule {
        pub bytes: Option<i64>,
        pub age: Option<i64>,
        pub quiet: Option<i64>,
        pub every: Option<i64>,
    }
    pub struct FilesLimits {
        pub mib:Option<i64>,
        pub days:Option<i64>,
    }
    pub struct FileCacheRoot {
        pub path: String,
        pub errors: u32,
        pub sweep: bool,
        pub batch: u32,
    }
    pub struct FileCacheSlot {
        pub id: String,
        pub stream: bool,
    }
    pub struct FileCachePart {
        pub path: String,
        pub bytes: i64,
        pub modified: i64,
    }
    pub struct FileCacheSize {
        pub bytes: i64,
        pub modified: i64,
    }
    pub struct FileCacheCheck {
        pub delta: i64,
        pub unchanged: bool,
    }
    pub struct FilesCacheEntry {
        pub id:String,
        pub stream:bool,
        pub parts:u32,
        pub modified:i64,
        pub busy:bool,
    }
}

impl FilesLimits {
    fn valid(&self) -> bool {
        matches!(self.mib, None | Some(256 | 1024 | 2048 | 5120)) && matches!(self.days, None | Some(7 | 14 | 30 | 90))
    }
    fn read(j: &Json) -> Option<Self> {
        if !j.get("version")?.is_one() {
            return None;
        }
        let number = |key: &str| match j.get(key)? {
            Json::Null => Some(None),
            v => Some(Some(v.int()?)),
        };
        let limits = Self { mib: number("limitMiB")?, days: number("days")? };
        limits.valid().then_some(limits)
    }
}

fn size(parts: &[FileCachePart]) -> FileCacheSize {
    FileCacheSize {
        bytes: parts.iter().fold(0i64, |sum, part| sum.wrapping_add(part.bytes)),
        modified: parts.iter().map(|part| part.modified).max().unwrap_or_default(),
    }
}

fn proper(id: &str) -> bool {
    id.len() == 32 && id.bytes().all(|b| matches!(b,b'0'..=b'9'|b'a'..=b'f'))
}

impl FilesCacheEntry {
    fn orphan(&self) -> bool {
        self.parts < if self.stream { 2 } else { 1 }
    }
}

calls! {
    now {
        /// A playback, a fetch and an explicit removal must agree on every sibling.
        pub fn files_cache_paths(root: &str, id: &str, name: &str) -> FileCachePaths {
            let directory = format!("{root}/{id}");
            let whole = format!("{directory}/{}", super::super::store::files_cached_name(name));
            FileCachePaths {
                part: format!("{directory}.part"), data: format!("{directory}.stream"),
                index: format!("{directory}.chunks"), directory, whole,
            }
        }
        /// User limits apply only after opting in. Partial streams have their own
        /// bounds, even when no automatic maintenance timer is running.
        pub fn files_cache_schedule(limits: FilesLimits, running: bool, streams: bool) -> FileCacheSchedule {
            let active = running && (limits.mib.is_some() || limits.days.is_some());
            FileCacheSchedule {
                bytes: if streams {Some(1 << 30)} else {limits.mib.map(|n|n << 20)},
                age: if streams {Some(14 * DAY)} else {limits.days.map(|n|n.saturating_mul(DAY))},
                quiet: active.then_some(MINUTE),
                every: active.then_some(DAY),
            }
        }

        /// A trailing separator can make an lstat follow a link. An initially empty root means no cache.
        pub fn files_cache_root(path: &str, windows: bool, clear: Option<bool>, limit: Option<i64>, age: Option<i64>) -> FileCacheRoot {
            let clean = path.trim_end_matches(|c| c == '/' || windows && c == '\\');
            FileCacheRoot {
                path: clean.into(), errors: u32::from(clean.is_empty() && !path.is_empty()),
                sweep: clear.is_some() || limit.is_some() || age.is_some(), batch: 16,
            }
        }
        /// A stream is as fresh as its most recently touched sibling.
        pub fn files_cache_size(parts: Vec<FileCachePart>) -> FileCacheSize {
            size(&parts)
        }
        /// Account for a replacement, even though it must not be removed on this pass.
        pub fn files_cache_check(before: Vec<FileCachePart>, fresh: Option<Vec<FileCachePart>>) -> FileCacheCheck {
            let delta = fresh.as_deref().map_or(0, |parts| size(parts).bytes).wrapping_sub(size(&before).bytes);
            FileCacheCheck { delta, unchanged: fresh.as_ref() == Some(&before) }
        }
        /// The paths eligible for inspection, once per entry. Inspect both stream siblings together.
        pub fn files_cache_slots(names: Vec<&str>, streams_only: bool) -> Vec<FileCacheSlot> {
            let mut seen = HashSet::new();
            names
                .into_iter()
                .filter_map(|name| {
                    let id = name.strip_suffix(".stream").or_else(|| name.strip_suffix(".chunks"));
                    match id {
                        Some(id) if proper(id) && seen.insert(id) => Some(FileCacheSlot { id: id.into(), stream: true }),
                        None if !streams_only && proper(name) => Some(FileCacheSlot { id: name.into(), stream: false }),
                        _ => None,
                    }
                })
                .collect()
        }
        /// A broken policy must be reported, never replaced with a smaller one.
        pub fn files_cache_read(text: &str) -> Option<FilesLimits> {
            FilesLimits::read(&Json::read(text)?)
        }
        /// Encode the two choices in the order kept since version one.
        pub fn files_cache_write(limits: FilesLimits) -> Option<String> {
            limits.valid().then(|| json!({"version":1,"limitMiB":limits.mib,"days":limits.days}).to_string())
        }
        /// Tightening either bound calls for a sweep immediately after the new policy is durable.
        pub fn files_cache_tighter(current: FilesLimits, next: FilesLimits) -> bool {
            let lower = |a: Option<i64>, b: Option<i64>| b.is_some_and(|b| a.is_none_or(|a| b < a));
            next.valid() && (lower(current.mib, next.mib) || lower(current.days, next.days))
        }
        /// A candidate's turn. The host passes live byte counts, including failed removals and replacements.
        pub fn files_cache_remove(stream: bool, parts: u32, modified: i64, clear: Option<bool>, cutoff: Option<i64>, limit: Option<i64>, total: i64) -> bool {
            if let Some(group) = clear {
                return group == stream;
            }
            if cutoff.is_none() && limit.is_none() {
                return false;
            }
            parts < (if stream { 2 } else { 1 }) || cutoff.is_some_and(|at| modified < at) || limit.is_some_and(|max| total > max)
        }
    }
    aside {
        /// Indices in deletion order. A stream's modified time is the later of its parts' times.
        pub fn files_cache_order(entries: Vec<FilesCacheEntry>, clear: Option<bool>) -> Vec<u32> {
            let mut order: Vec<_> = entries
                .iter()
                .enumerate()
                .filter(|(_, e)| {
                    !e.busy && proper(&e.id) && clear.is_none_or(|v| v == e.stream) && if e.stream { (1..=2).contains(&e.parts) } else { e.parts <= 1 }
                })
                .collect();
            order.sort_by_key(|(_, e)| (!e.orphan(), if e.orphan() { 0 } else { e.modified }, e.id.as_str(), e.stream));
            order.into_iter().map(|(i, _)| i as u32).collect()
        }
    }
}
