//! Choosing work for the device's handles. No file data, signers or Flutter objects are needed.
use super::Kind;
use super::send::{UploadState, UploadView};
use crate::{calls, names, wire};
use std::collections::HashSet;

pub(super) const RESTORE: usize = 128;
const PAGE: u64 = 256 << 10;
const IMAGE: i64 = crate::pictures::thumbnail::FILE as i64;

pub(super) fn page_count(lengths: Vec<u32>, window: usize, page: u64) -> u32 {
    let (mut n, mut size) = (0, 0);
    for len in lengths.into_iter().take(window) {
        size += u64::from(len);
        n += 1;
        if size >= page {
            break;
        }
    }
    n
}

names! {
    pub enum FileThumbSource { Skip, Disk, Bytes }
    pub enum FileChatAction { Reuse, Retry, Queue }
}
wire! {
    pub struct FileDriveSeen<'a> {
        pub seed: &'a str,
        pub drive: bool,
    }
    pub struct FileDriveExit {
        pub seeds: Vec<String>,
        pub stop: Vec<u32>,
    }
    pub struct FileQueueItem {
        pub up: bool,
        pub cancelled: bool,
        pub state: UploadState,
        pub registered: bool,
    }
    pub struct FileQueueWork {
        pub register: Vec<u32>,
        pub waiting: bool,
    }
    pub struct FileSpaceStart {
        pub group: Option<String>,
        pub defer: bool,
        pub window: u32,
    }
    pub struct FileUpdate {
        pub notify: bool,
        pub moved: bool,
        pub renamed: bool,
        pub error: Option<String>,
        pub clear_status: bool,
        pub failure: Option<i64>,
    }
    pub struct FileThumbnailSize {
        pub width: Option<u32>,
        pub height: Option<u32>,
    }
}

calls! {
    now {
        /// One drive may occur in the list and in several transfers, including a transfer with an old channel.
        pub fn files_exit(spaces: Vec<FileDriveSeen>, transfers: Vec<FileDriveSeen>) -> FileDriveExit {
            let mut seen = HashSet::new();
            let seeds = spaces.iter().chain(&transfers).filter(|c| c.drive && seen.insert(c.seed)).map(|c| c.seed.to_owned()).collect();
            let stop = transfers.iter().enumerate().filter_map(|(i, t)| seen.contains(t.seed).then_some(i as u32)).collect();
            FileDriveExit { seeds, stop }
        }
        /// A reconnect wakes waiting uploads. On a restart every outstanding upload is registered again.
        pub fn files_queue_work(rows: Vec<FileQueueItem>) -> FileQueueWork {
            let mut work = FileQueueWork { register: vec![], waiting: false };
            for (i, row) in rows.into_iter().enumerate().filter(|(_, r)| r.up) {
                work.waiting |= row.state == UploadState::Waiting;
                if !row.cancelled && row.state != UploadState::Done && !row.registered {
                    work.register.push(i as u32);
                }
            }
            work
        }
        /// A completed chat attachment is reused. A transfer still in the queue keeps its slot.
        pub fn files_chat_action(finished: bool, present: bool) -> FileChatAction {
            if finished { FileChatAction::Reuse } else if present { FileChatAction::Retry } else { FileChatAction::Queue }
        }
        pub fn files_begin_space(blend: bool, circle: Option<&str>, signer: bool, circles: bool, kept: bool, count: u32) -> FileSpaceStart {
            let group = circle.filter(|_| !blend).map(String::from);
            let defer = !signer || group.is_some() && !circles;
            let window = if kept && count as usize > RESTORE { RESTORE as u32 } else { 0 };
            FileSpaceStart { group, defer, window }
        }
        /// Admit the entry crossing the size threshold. Even a single large operation must make progress.
        pub fn files_restore_count(lengths: Vec<u32>) -> u32 {
            page_count(lengths, RESTORE, PAGE)
        }
        /// The app owns the role callbacks. Anonymous uploads are permitted only where the circle allows them.
        pub fn files_upload_allowed(circle: bool, role: Option<bool>) -> bool {
            circle && role.unwrap_or(true)
        }
        pub fn files_upload_current(left: bool, owner: Option<&str>, me: Option<&str>) -> bool {
            !left && owner == me
        }
        /// The relay's Done does not reach the view until the local copy has also landed.
        pub fn files_upload_change(previous: UploadView, row: UploadView, keys: Option<&str>) -> Option<FileUpdate> {
            use UploadState::*;
            if row.state == Done { return None; }
            let error = keys.filter(|_| row.state == Waiting).map(String::from).or(row.error);
            Some(FileUpdate {
                notify: row.state != previous.state || previous.error != error || previous.retryable != row.retryable,
                moved: previous.done != row.done,
                renamed: previous.blob != row.blob,
                error,
                clear_status: row.state != Running,
                failure: (row.state == Failed).then_some(if row.retryable { 0 } else { 413 }),
            })
        }
        pub fn files_progress(done: i64, size: i64, state: UploadState) -> f64 {
            if size <= 0 { f64::from(u8::from(state == UploadState::Done)) } else { (done as f64 / size as f64).clamp(0.0, 1.0) }
        }
        pub fn files_hash_percent(read: i64, size: i64) -> u32 {
            ((i128::from(read) * 100) / i128::from(size.max(1))).clamp(0, 99) as u32
        }
        /// The same image bound applies to the picker, upload and the local preview queue.
        pub fn files_thumb_source(kind: u32, size: i64, path: bool, enabled: bool) -> FileThumbSource {
            let image = kind == Kind::Image as u32;
            if !enabled || image && size > IMAGE { FileThumbSource::Skip }
            else if path { FileThumbSource::Disk }
            else if image { FileThumbSource::Bytes }
            else { FileThumbSource::Skip }
        }
        pub fn files_thumb_local(kind: u32, size: i64) -> bool {
            kind == Kind::Video as u32 || kind == Kind::Image as u32 && size <= IMAGE
        }
        pub fn files_thumb_slots(running: u32, waiting: u32) -> u32 {
            2_u32.saturating_sub(running).min(waiting)
        }
        pub fn files_thumb_sizes(width: u32, height: u32, most: u32) -> Vec<FileThumbnailSize> {
            super::send::upload_sides(most).into_iter().map(|side| FileThumbnailSize {
                width: (width >= height).then_some(side), height: (height > width).then_some(side),
            }).collect()
        }
    }
}
