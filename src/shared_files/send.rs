//! Uploads use the same file room and signed log as the list on screen.
use super::book::{self, FileAnswer, FileRequest};
use super::client::{Answer, Body, Refusal, Why};
use super::list::{Listed, Op};
use super::uploads::{Do, State, Step, Upload, Uploads};
use crate::json::Json;
use crate::running::{self, Core};
use crate::{calls, names, wire};
use std::collections::HashMap;

names! {
    pub enum UploadState {Queued,Running,Waiting,Failed,Done}
}

wire! {
    pub struct UploadRecord {
        pub channel: String,
        pub path: Option<String>,
        pub name: String,
        pub size: i64,
        pub mime: String,
        pub folder: Option<String>,
        pub owned: bool,
        pub sha: Option<String>,
        pub key: Option<Vec<u8>>,
        pub prefix: Option<Vec<u8>>,
        pub blob: Option<String>,
        pub modified: Option<i64>,
        pub thumb: Option<Vec<u8>>,
        pub width: i64,
        pub height: i64,
        pub error: Option<String>,
        pub retryable: bool,
        pub other: Option<String>,
    }
    pub struct UploadInput {
        pub handle: u32,
        pub space: u32,
        pub record: UploadRecord,
        pub chat: bool,
        pub author: String,
    }
    pub struct UploadView {
        pub handle: u32,
        pub state: UploadState,
        pub retryable: bool,
        pub error: Option<String>,
        pub done: i64,
        pub blob: Option<String>,
        pub tries: u32,
    }
    pub struct UploadPiece {
        pub number: i64,
        pub handle: u32,
        pub first: i64,
        pub count: i64,
        pub skip: i64,
        pub blob: String,
        pub key: Vec<u8>,
        pub prefix: Vec<u8>,
        pub size: i64,
    }
}

struct Input {
    space: u32,
    author: String,
    shown: Option<UploadView>,
}

pub(super) struct Queue {
    uploads: Uploads,
    input: HashMap<u64, Input>,
    rooms: HashMap<String, u32>,
}

impl Queue {
    fn add(&mut self, input: UploadInput) {
        let id = u64::from(input.handle);
        let Some(mut item) = Upload::restore(id, input.record) else { return };
        if self.input.contains_key(&id) {
            return;
        }
        item.chat = input.chat;
        self.rooms.insert(item.seed().into(), input.space);
        self.input.insert(id, Input { space: input.space, author: input.author, shown: None });
        self.uploads.all.push(item);
    }
}

fn view(it: &Upload) -> UploadView {
    let (state, error, retryable) = match &it.state {
        State::Queued => (UploadState::Queued, None, true),
        State::Going => (UploadState::Running, None, true),
        State::Waiting { why, .. } => (
            UploadState::Waiting,
            Some(
                match why {
                    Why::Slow => "The files server is busy. Trying again soon.",
                    _ => "Can't reach the files server. Trying again soon.",
                }
                .into(),
            ),
            true,
        ),
        State::Failed { why, again } => (UploadState::Failed, Some(why.words()), *again),
        State::Done { .. } => (UploadState::Done, None, true),
    };
    UploadView { handle: it.id as u32, state, error, retryable, done: it.done, blob: it.blob().map(Into::into), tries: it.tries }
}

calls! {
    now {
        pub fn uploads_read(text: &str) -> Vec<UploadRecord> {
            Uploads::read(text).all.into_iter().filter(|it| it.path.is_some()).map(Upload::record).collect()
        }
        /// Rewrite a queue after signing out before the first upload starts.
        pub fn uploads_keep(records: Vec<UploadRecord>) -> String {
            let entries = records.into_iter().filter_map(|it| Upload::restore(0, it)).map(|it| it.write()).collect::<Vec<_>>();
            Json::from(entries).to_string()
        }
    }
    turn {
        /// Adds local files, including any recovered from the kept queue, before the first one starts.
        pub fn upload_add(core: &mut Core, queue: u32, files: Vec<UploadInput>, chunks: u32) {
            let uploads =
                core.files.queues.entry(queue).or_insert_with(|| Queue { uploads: Uploads::read(""), input: HashMap::new(), rooms: HashMap::new() });
            uploads.uploads.chunks = i64::from(chunks.clamp(1, 16));
            for file in files {
                uploads.add(file);
            }
            uploads.uploads.keep(core.now);
            uploads.uploads.pass(core.now);
            drive(core, queue);
        }
        /// Stops this device's queue without removing its files.
        pub fn upload_end(core: &mut Core, queue: u32) {
            core.files.queues.remove(&queue);
            wake(core);
        }
        /// Cancels the file, including any pieces the host prepared for it.
        pub fn upload_cancel(core: &mut Core, queue: u32, handle: u32) {
            change(core, queue, |it, now| {
                it.cancel(u64::from(handle), now);
                it.keep(now);
            });
        }
        /// Tries again at the person's request.
        pub fn upload_retry(core: &mut Core, queue: u32, handle: u32) {
            change(core, queue, |it, now| it.retry(u64::from(handle), now));
        }
        /// The relay is reachable again.
        pub fn upload_back(core: &mut Core, queue: u32) {
            change(core, queue, Uploads::back);
        }
        /// The device has signed out.
        pub fn upload_leave(core: &mut Core, queue: u32, seed: &str) {
            change(core, queue, |it, now| it.leave(seed, now));
        }
        /// The file's size and stamp, if it is still there.
        pub fn upload_looked(core: &mut Core, queue: u32, handle: u32, size: Option<i64>, modified: Option<i64>) {
            change(core, queue, |it, now| it.looked(u64::from(handle), size.zip(modified), now));
        }
        /// Its checksum. A resumed transfer is checked before its next piece.
        pub fn upload_hashed(core: &mut Core, queue: u32, handle: u32, sha: Option<String>) {
            change(core, queue, |it, now| it.hashed(u64::from(handle), sha, now));
        }
        /// Its small picture, where there is one.
        pub fn upload_drawn(core: &mut Core, queue: u32, handle: u32, png: Option<Vec<u8>>, width: i64, height: i64) {
            change(core, queue, |it, now| it.drawn(u64::from(handle), png.map(|p| (p, width, height)), now));
        }
        /// What the sealed piece consists of. The bytes stay with the host until the request.
        pub fn upload_sealed(core: &mut Core, queue: u32, number: i64, sha: Option<String>, length: i64) {
            change(core, queue, |it, now| it.sealed(number as u64, sha.map(|s| (s, length)), now));
        }
        /// An answer to a request, which can take longer than a minute on a slow connection.
        pub fn upload_answered(core: &mut Core, queue: u32, number: i64, answer: FileAnswer) {
            let answer = Answer { body: answer.body, status: answer.status, pause: answer.pause };
            change(core, queue, |it, now| it.answered(number as u64, &answer, now));
        }
        /// The write has finished. A file waits for its key to be on disk before anything goes out.
        pub fn upload_kept(core: &mut Core, queue: u32, number: i64, written: bool) {
            change(core, queue, |it, now| if written { it.kept(number as u64, now) } else { it.not_kept(number as u64, now) });
        }
    }
}

fn change(core: &mut Core, queue: u32, turn: impl FnOnce(&mut Uploads, i64)) {
    let Some(q) = core.files.queues.get_mut(&queue) else { return };
    turn(&mut q.uploads, core.now);
    drive(core, queue);
}

pub(super) fn opened(core: &mut Core, space: u32, queue: u32, seed: &str, done: Result<(), Refusal>) {
    let Some(info) = core.files.books.get(&space).and_then(|it| it.space.info()).cloned() else {
        return change(core, queue, |it, now| it.opened(seed, Err(&done.err().unwrap_or_else(|| Why::Unreached.into())), now));
    };
    change(core, queue, |it, now| it.opened(seed, done.as_ref().map(|_| &info), now));
}

pub(super) fn listed(core: &mut Core, queue: u32, upload: u64, done: Result<(), Refusal>) {
    change(core, queue, |it, now| it.listed(upload, done, now));
}

fn drive(core: &mut Core, queue: u32) {
    let Some(q) = core.files.queues.get_mut(&queue) else { return };
    let mut actions = q.uploads.todo();
    let mut views = Vec::new();
    for item in &q.uploads.all {
        if let Some(input) = q.input.get_mut(&item.id) {
            let now = view(item);
            if input.shown.as_ref() != Some(&now) {
                input.shown = Some(now.clone());
                views.push(now);
            }
        }
    }
    if views.iter().any(|it| matches!(it.state, UploadState::Failed | UploadState::Done)) {
        q.uploads.keep(core.now);
        actions.extend(q.uploads.todo());
    }
    let mut gone = Vec::new();
    q.input.retain(|&id, _| {
        if q.uploads.get(id).is_some() {
            true
        } else {
            gone.push(id as u32);
            false
        }
    });
    if !views.is_empty() || !gone.is_empty() {
        running::upload_show(core, queue, views, gone);
    }
    for action in actions {
        let q = &core.files.queues[&queue];
        match action {
            Do::Look(id) => running::upload_look(core, queue, id as u32),
            Do::Open { space, again } => {
                if let Some(&handle) = q.rooms.get(&space) {
                    book::open_upload(core, handle, queue, space, again);
                }
            }
            Do::Hash(id) => {
                let check = q.uploads.get(id).is_some_and(|it| it.step == Step::Checking);
                running::upload_hash(core, queue, id as u32, check);
            }
            Do::Draw(id) => running::upload_draw(core, queue, id as u32),
            Do::Keep { number, queue: text } => running::upload_keep(core, queue, number as i64, &text),
            Do::Ask { number, space, request } => {
                let piece = match &request.body {
                    Body::Piece { number, .. } => Some(*number as i64),
                    _ => None,
                };
                if let Some(&handle) = q.rooms.get(&space) {
                    running::upload_send(core, queue, handle, number as i64, FileRequest::from(request), piece);
                }
            }
            Do::Seal { number, upload, first, count, skip } => {
                if let Some(file) = q.uploads.get(upload).and_then(Upload::sealed) {
                    let piece = UploadPiece {
                        number: number as i64,
                        handle: upload as u32,
                        first,
                        count,
                        skip,
                        blob: file.id.into(),
                        key: file.key.to_vec(),
                        prefix: file.prefix.to_vec(),
                        size: file.size,
                    };
                    running::upload_seal(core, queue, piece);
                }
            }
            Do::Forget(number) => running::upload_forget(core, queue, number as i64),
            Do::List { upload, file } => {
                if let Some(input) = q.input.get(&upload) {
                    let space = input.space;
                    let by = core.files.books.get(&space).map(|it| it.space.me.clone()).unwrap_or_default();
                    let entry = Listed { file, by, by_name: input.author.clone(), at: core.now, verified: true };
                    book::list_upload(core, space, queue, upload, Op::Add(entry.into()));
                }
            }
            Do::Up { upload, file } => {
                let author = q.input.get(&upload).map(|it| it.author.clone()).unwrap_or_default();
                running::upload_up(core, queue, upload as u32, &file.write().to_string(), &author, core.now);
            }
            Do::LetGo(path) => running::upload_release(core, queue, &path),
            Do::Changed | Do::Moved => {}
        }
    }
    wake(core);
}

fn wake(core: &mut Core) {
    let soon = core.files.queues.values().filter_map(|it| it.uploads.wake()).min();
    match soon {
        None => core.not_later("files.send"),
        Some(at) => core.later("files.send", (at - core.now).max(1), |core| {
            let due =
                core.files.queues.iter().filter(|(_, it)| it.uploads.wake().is_some_and(|at| at <= core.now)).map(|(&id, _)| id).collect::<Vec<_>>();
            for id in due {
                change(core, id, Uploads::pass);
            }
        }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::running::tests::Device;

    #[test]
    fn a_restored_upload_waits_for_its_space_and_can_be_cancelled() {
        let mut it = Device::new([]);
        let text =
            r#"[{"c":{"s":"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"},"p":"a.txt","n":"a.txt","z":4,"m":"text/plain"}]"#;
        let record = uploads_read(text).pop().unwrap();
        let file = UploadInput { handle: 3, space: 2, record, chat: false, author: "Maya".into() };
        it.turn(|core| upload_add(core, 1, vec![file], 1));
        it.turn(|core| upload_looked(core, 1, 3, Some(4), Some(1000)));
        let uploads = &it.core.files.queues[&1].uploads;
        assert!(matches!(uploads.get(3).unwrap().state, State::Waiting { .. }));
        assert!(uploads.wake().is_some());
        it.turn(|core| upload_cancel(core, 1, 3));
        assert!(it.core.files.queues[&1].uploads.all.is_empty());
    }
}
