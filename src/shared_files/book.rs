//! The signed file log of each open space, with one reading for everyone waiting for it.
use super::Place;
use super::client::{Answer, Body, Refusal, Request, Why};
use super::kept;
use super::list::{List, Op, Rules};
use super::log::{Do, Space, With};
use crate::crypto::name_of;
use crate::json::Json;
use crate::running::{self, Core};
use crate::spaces::{roster::Roster, unhex};
use crate::{calls, wire};
use std::collections::HashMap;

wire! {
    pub struct FileOpWords {
        pub unsigned: String,
        pub words: Vec<u8>,
    }
    pub struct FileOpCheck {
        pub by: String,
        pub seq: i64,
        pub entry: String,
    }
    pub struct FileBelief {
        pub trust:u32,
        pub revision:Option<i64>,
    }
    pub struct FileRequest {
        pub method: String,
        pub path: String,
        pub body: Option<Vec<u8>>,
        pub wait: i64,
        pub most: i64,
    }
    pub struct FileAnswer {
        pub status: i64,
        pub body: Vec<u8>,
        pub pause: Option<i64>,
    }
    pub struct FileFailure {
        pub status: i64,
        pub message: String,
    }
    /// What a file is called now. Its contents only cross in the entry that added it.
    pub struct FileRow {
        pub id: String,
        pub name: String,
        pub folder: Option<String>,
        pub entry: u32,
    }
    pub struct FileChanges {
        pub after: i64,
        pub entries: Vec<String>,
        pub rows: Vec<FileRow>,
        pub removed: Vec<String>,
        pub folders: Vec<String>,
        pub lost: Vec<String>,
        pub revision: i64,
        pub strict: Option<i64>,
        pub info: Option<String>,
        pub locked: bool,
        pub keep: bool,
    }
    pub struct FileRoom {
        pub seed: String,
        pub owner: String,
        pub key: Vec<u8>,
        pub roster: Option<String>,
        pub circle: Option<String>,
        pub room_hash: Option<String>,
        pub own: bool,
    }
}

pub(super) struct Book {
    pub(super) space: Space,
    uploading: Vec<(u32, String)>,
    listing: HashMap<u64, (u32, u64)>,
    own: bool,
    circle: Option<String>,
    reads: Vec<u32>,
    opens: Vec<u32>,
    writes: HashMap<u64, u32>,
    changed: bool,
    keep: bool,
    before: List,
    count: usize,
    last: Option<String>,
    entries: HashMap<String, u32>,
}

fn read_rules(text: &str) -> Option<Roster> {
    Roster::read(&Json::read(text)?)
}

fn rules(owner: &str, roster: Option<&str>) -> Rules {
    match roster.and_then(Json::read).as_ref().and_then(Roster::read) {
        Some(it) => Rules::Roster(it.into()),
        None => Rules::Own(unhex(owner).and_then(|key| name_of(&key))),
    }
}

impl Book {
    pub(super) fn settle(&mut self) {
        if self.changed {
            self.before = self.space.list.clone();
            self.count = self.space.kept.log.len();
            self.last = self.space.kept.log.last().and_then(|it| it.hash.clone());
            self.changed = false;
            self.keep = false;
        }
    }

    fn after(&self) -> usize {
        let log = &self.space.kept.log;
        if self.count > 0 && log.get(self.count - 1).is_some_and(|it| it.hash == self.last) { self.count } else { 0 }
    }

    fn index(&mut self) {
        let after = self.after();
        if after == 0 {
            self.entries.clear();
        }
        for (i, entry) in self.space.kept.log.iter().enumerate().skip(after) {
            if let Some(id) = entry.added() {
                self.entries.entry(id.to_owned()).or_insert(i as u32);
            }
        }
    }

    fn changes(&self, first: bool) -> FileChanges {
        let list = &self.space.list;
        let after = if first { 0 } else { self.after() };
        let empty = List::default();
        let before = if after == 0 { &empty } else { &self.before };
        let rows = list
            .files()
            .filter(|it| before.get(&it.file.id) != Some(it))
            .filter_map(|it| {
                Some(FileRow {
                    id: it.file.id.clone(),
                    name: it.file.name.clone(),
                    folder: it.file.folder.clone(),
                    entry: *self.entries.get(&it.file.id)?,
                })
            })
            .collect();
        FileChanges {
            after: after as i64,
            entries: self.space.kept.log[after..].iter().map(|it| it.write().to_string()).collect(),
            rows,
            removed: before.files().filter(|it| list.get(&it.file.id).is_none()).map(|it| it.file.id.clone()).collect(),
            folders: list.folders.difference(&before.folders).cloned().collect(),
            lost: before.folders.difference(&list.folders).cloned().collect(),
            revision: list.revision,
            strict: self.space.kept.strict_after,
            info: self.space.info().map(|it| it.write().to_string()),
            locked: self.space.needs_key,
            keep: self.keep,
        }
    }
}

fn checked(room: &str, entry: FileOpCheck) -> FileBelief {
    let op = Json::read(&entry.entry).unwrap_or(Json::Null);
    let (trust, revision) = super::list::check(&op, room, entry.seq, &entry.by);
    FileBelief { trust: trust as u32, revision }
}

calls! {
    now {
        /// Check the device's roster or a roster that came in the log against the room owner.
        pub fn files_trusted(roster:&str, owner:&str)->bool{
            read_rules(roster).is_some_and(|it|super::list::is_trusted(&it,owner))
        }
        pub fn files_follows(roster:&str, last:Option<&str>,held:Option<&str>)->bool{
            read_rules(roster).is_some_and(|it|super::list::follows(&it,last.and_then(read_rules).as_ref(),held.and_then(read_rules).as_ref()))
        }
        pub fn files_permits(roster:&str,by:&str,adder:Option<&str>)->bool{
            let Some(roster)=read_rules(roster) else{return false};
            let rules=Rules::Roster(roster.into());
            adder.map_or_else(||rules.may_add(by),|adder|rules.may_change(by,adder))
        }
        /// Words for the holder of the device key.
        pub fn file_op_words(entry:&str,room:&str,after:i64,hash:&str,revision:i64,key:&[u8])->FileOpWords {
            let (op,words)=super::list::to_sign(Json::read(entry).unwrap_or(Json::Null),room,after,hash,revision,key);
            FileOpWords{unsigned:op.to_string(),words}
        }
        pub fn file_belief(room:&str,entry:FileOpCheck)->FileBelief {checked(room,entry)}
        pub fn file_clean_name(name:&str)->String {crate::spaces::file::clean_name(name)}
        pub fn file_clean_folder(path:&str)->Option<String> {crate::spaces::file::clean_folder(path)}
    }
    aside {
        pub fn file_beliefs(room:&str,entries:Vec<FileOpCheck>)->Vec<FileBelief> {
            entries.into_iter().map(|it|checked(room,it)).collect()
        }
    }
    turn {
        /// Begins with the signed log this device has already shown.
        pub fn files_begin(core: &mut Core, space:u32, room:FileRoom, held:&str) -> bool {
            let Some(place) = Place::of(&room.seed) else {return false};
            let kept = kept::read(held,None,&place.room);
            let rules = rules(&room.owner,room.roster.as_deref());
            let mut log = Space::new(place,&room.owner,room.key,room.room_hash,rules,kept);
            log.slice = 32;
            let mut book = Book {space:log,uploading:Vec::new(),listing:HashMap::new(),own:room.own,circle:room.circle,reads:Vec::new(),opens:Vec::new(),writes:HashMap::new(),changed:true,keep:false,before:List::default(),count:0,last:None,entries:HashMap::new()};
            book.index();
            core.files.books.insert(space,book);
            true
        }
        /// Leaves this space. Late answers can no longer reach it.
        pub fn files_end(core:&mut Core,space:u32) {
            core.files.books.remove(&space);
            wake(core);
        }
        /// The room has a different roster now.
        pub fn files_roster(core:&mut Core,space:u32,owner:&str,roster:Option<&str>) {
            run(core,space,|book,_| book.space.revise(rules(owner,roster)));
        }
        /// Finds or creates the room before asking for space for an upload.
        pub fn files_open(core:&mut Core,space:u32,task:u32,again:bool) {
            run(core,space,|book,with| {
                book.opens.push(task);
                book.space.open(again,with);
            });
        }
        /// Brings the list up to date.
        pub fn files_read(core:&mut Core,space:u32,task:u32) {
            run(core,space,|book,with| {
                book.reads.push(task);
                book.space.read(with);
            });
        }
        /// Adds an entry, or just the newest roster.
        pub fn files_write(core:&mut Core,space:u32,task:u32,entry:Option<&str>) -> bool {
            let mut accepted=false;
            run(core,space,|book,with| {
                let log=&mut book.space;
                let number=match entry {
                    None=>log.push_roster(with),
                    Some(text)=>{
                        let Some(op)=Json::read(text).and_then(|j|Op::read(&j,&log.me,with.now,true)) else {return};
                        log.write(op,with)
                    }
                };
                book.writes.insert(number,task);
                accepted=true;
            });
            accepted
        }
    }
    feed {
        /// The list and log, then just what changed.
        pub fn files_shown(core:&Core,first:bool,space:u32) -> Option<FileChanges> {
            let book=core.files.books.get(&space)?;
            (first||book.changed).then(|| book.changes(first))
        }
    }
}

pub(super) fn fail(no: Refusal) -> FileFailure {
    let status = match no.why {
        Why::Unreached | Why::Strange => 0,
        Why::NoRoom | Why::NoFile => 404,
        Why::TooBig => 413,
        Why::Moved => 409,
        Why::Slow => 429,
        Why::Failing => 500,
        Why::SpaceFull | Why::RelayFull => 507,
        Why::Refused(_) => 403,
    };
    let message = match no.why {
        Why::Refused(words) => words,
        Why::Strange => "Incomplete files log.".into(),
        _ => String::new(),
    };
    FileFailure { status, message }
}

impl From<Request> for FileRequest {
    fn from(request: Request) -> Self {
        Self {
            method: request.method.into(),
            wait: request.patience(),
            most: request.most(),
            path: request.path,
            body: match request.body {
                Body::Bytes(bytes) => Some(bytes),
                _ => None,
            },
        }
    }
}

pub(super) fn open_upload(core: &mut Core, space: u32, queue: u32, seed: String, again: bool) {
    run(core, space, |book, with| {
        book.uploading.push((queue, seed));
        book.space.open(again, with);
    });
}

pub(super) fn list_upload(core: &mut Core, space: u32, queue: u32, upload: u64, entry: Op) {
    run(core, space, |book, with| {
        let number = book.space.write(entry, with);
        book.listing.insert(number, (queue, upload));
    });
}

fn run(core: &mut Core, space: u32, turn: impl FnOnce(&mut Book, With)) {
    let Some(book) = core.files.books.get_mut(&space) else { return };
    let circle = book.circle.clone();
    let with = With { now: core.now, circle: core.circles.keys.as_ref().zip(circle.as_deref()) };
    turn(book, with);
    drain(core, space)
}

fn drain(core: &mut Core, space: u32) {
    let Some(book) = core.files.books.get_mut(&space) else { return };
    let work = book.space.todo();
    let mut done = Vec::new();
    let mut opened = Vec::new();
    let mut listed = Vec::new();
    let mut outside = Vec::new();
    for action in work {
        match action {
            Do::Keep(_) => book.keep = true,
            Do::Changed => {
                book.changed = true;
                book.index();
            }
            Do::Opened(result) => {
                opened.extend(book.uploading.drain(..).map(|(queue, seed)| (queue, seed, result.clone())));
                let failure = result.err().map(fail);
                done.extend(book.opens.drain(..).map(|task| (task, failure.clone())));
            }
            Do::Written(number) | Do::NotWritten(number, _) => {
                if let Some((queue, upload)) = book.listing.remove(&number) {
                    let result = if let Do::NotWritten(_, no) = action { Err(no) } else { Ok(()) };
                    listed.push((queue, upload, result));
                } else if let Some(task) = book.writes.remove(&number) {
                    let failure = if let Do::NotWritten(_, no) = action { Some(fail(no)) } else { None };
                    done.push((task, failure));
                }
            }
            _ => outside.push(action),
        }
    }
    if !book.space.reading() && !book.reads.is_empty() {
        let failure = book.space.trouble.clone().map(fail);
        done.extend(book.reads.drain(..).map(|task| (task, failure.clone())));
    }
    for action in outside {
        match action {
            Do::Ask { number, request } => running::file_request(core, space, request.into(), move |core, said| {
                let answer = said.map(|it| Answer { status: it.status, body: it.body, pause: it.pause }).unwrap_or_default();
                run(core, space, |book, with| book.space.answered(number, &answer, with));
            }),
            Do::Sign { number, words } => running::file_sign(core, space, &words, move |core, sig| {
                run(core, space, |book, with| book.space.signed(number, sig.as_deref(), with))
            }),
            Do::Tell(seq) => {
                if !core.files.books[&space].own {
                    running::file_tell(core, space, seq)
                }
            }
            Do::NeedsKey => running::file_locked(core, space),
            _ => {}
        }
    }
    for (queue, seed, done) in opened {
        super::send::opened(core, space, queue, &seed, done);
    }
    for (queue, upload, done) in listed {
        super::send::listed(core, queue, upload, done);
    }
    for (task, failure) in done {
        running::file_done(core, space, task, failure);
    }
    wake(core);
}

fn wake(core: &mut Core) {
    let soon = core.files.books.values().filter_map(|it| it.space.wake()).min();
    match soon {
        None => core.not_later("files.log"),
        Some(at) => core.later("files.log", (at - core.now).max(1), |core| {
            let due =
                core.files.books.iter().filter(|(_, it)| it.space.wake().is_some_and(|at| at <= core.now)).map(|(&id, _)| id).collect::<Vec<_>>();
            for id in due {
                run(core, id, |it, with| it.space.pass(with));
            }
        }),
    }
}
