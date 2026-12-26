//! One pass keeps the record and its plan between turns. The device writes each batch
//! to disk before doing the one operation for which the plan is waiting.
use super::sync::{Do, Left, Made, Not, Pass, Record, Said, Seen, Stamp, There, Write};
use crate::running::Core;
use crate::{calls, names, wire};

names! {
    pub enum FolderStep { Hash, Send, Bring, Remove, Aside, Over }
    pub enum RecordStep { Record, Journal, More }
    pub enum FolderFault { Skip, Taken, Stop }
}

wire! {
    pub struct LocalStamp {
        pub size:i64,
        pub modified:i64,
    }
    pub struct LocalEntry {
        pub path:String,
        pub stamp:LocalStamp,
    }
    pub struct DriveEntry {
        pub path:String,
        pub id:String,
        pub size:i64,
        pub sha:String,
        pub at:i64,
    }
    pub struct FolderInput {
        pub name:String,
        pub root:String,
        pub record:Option<String>,
        pub journal:Option<Vec<u8>>,
        pub here:Vec<LocalEntry>,
        pub there:Vec<DriveEntry>,
        pub blocked:Vec<String>,
        pub unreadable:bool,
        pub capped:bool,
        pub largest:Option<i64>,
        pub free:Option<i64>,
        pub allow:Vec<String>,
        pub keep:Vec<String>,
        pub most:u32,
        pub hold:u32,
    }
    pub struct RecordWrite {
        pub step:RecordStep,
        pub text:String,
    }
    pub struct FolderReport {
        pub up:u32,
        pub down:u32,
        pub both:u32,
        pub removed_here:u32,
        pub removed_there:u32,
        pub held_here:Vec<String>,
        pub held_there:Vec<String>,
        pub skipped:Vec<String>,
        pub capped:bool,
        pub stopped:bool,
    }
    pub struct FolderJob {
        pub writes:Vec<RecordWrite>,
        pub step:FolderStep,
        pub path:String,
        pub id:String,
        pub to:Vec<String>,
        pub over:Option<LocalStamp>,
        pub left:u32,
        pub report:Option<FolderReport>,
    }
    pub struct FolderResult {
        pub step:FolderStep,
        pub stamp:Option<LocalStamp>,
        pub sha:Option<String>,
        pub found:Option<DriveEntry>,
        pub removed:bool,
        pub fault:Option<FolderFault>,
    }
}

impl From<DriveEntry> for There {
    fn from(it: DriveEntry) -> Self {
        Self { path: it.path, id: it.id, size: it.size, sha: it.sha.to_lowercase(), at: it.at }
    }
}
impl From<Stamp> for LocalStamp {
    fn from(it: Stamp) -> Self {
        Self { size: it.size, modified: it.modified }
    }
}
impl From<LocalStamp> for Stamp {
    fn from(it: LocalStamp) -> Self {
        Self { size: it.size, modified: it.modified }
    }
}
impl From<Write> for RecordWrite {
    fn from(it: Write) -> Self {
        let (step, text) = match it {
            Write::Record(s) => (RecordStep::Record, s),
            Write::Journal(s) => (RecordStep::Journal, s),
            Write::More(s) => (RecordStep::More, s),
        };
        Self { step, text }
    }
}

calls! {
    now {
        /// Inspect the entries a pass would resume with, without starting a pass.
        pub fn folder_entries(record: Option<&str>, journal: Option<&[u8]>) -> String {
            Record::read("", record, journal).shown().to_string()
        }
        /// A folder's kept name is tied to the room and the full local path.
        pub fn folder_record(room: &str, root: &str) -> String {
            Record::name(room, root)
        }
    }
    turn {
        pub fn folder_begin(core: &mut Core, handle: u32, input: FolderInput) -> FolderJob {
            let record = Record::read(&input.root, input.record.as_deref(), input.journal.as_deref());
            let seen = Seen {
                here: input.here.into_iter().map(|it| (it.path, it.stamp.into())).collect(),
                there: input.there.into_iter().map(Into::into).collect(),
                blocked: input.blocked.into_iter().collect(),
                left: if input.unreadable { vec![Left::Unreadable] } else { Vec::new() },
                capped: input.capped,
                largest: input.largest,
                free: input.free,
            };
            let said = Said { allow: input.allow.into_iter().collect(), keep: input.keep.into_iter().collect() };
            let mut pass = Pass::limited(&input.name, seen, record, &said, input.most as usize, input.hold as usize);
            let job = next(&mut pass);
            core.files.folders.insert(handle, pass);
            job
        }
        pub fn folder_next(core: &mut Core, handle: u32, answer: FolderResult) -> Option<FolderJob> {
            let pass = core.files.folders.get_mut(&handle)?;
            let yes = match answer.fault {
                None => Ok(()),
                Some(FolderFault::Skip) => Err(Not::Left(Left::Unreadable)),
                Some(FolderFault::Taken) => Err(Not::Taken),
                Some(FolderFault::Stop) => Err(Not::Stop),
            };
            let made = answer.stamp.zip(answer.sha.as_ref()).map(|(it, sha)| Made { stamp: it.into(), sha: sha.clone() });
            match answer.step {
                FolderStep::Hash => pass.hashed(answer.sha.as_deref()),
                FolderStep::Send => pass.sent(yes.map(|()| (answer.found.map(Into::into), made))),
                FolderStep::Bring => pass.brought(yes.and_then(|()| made.ok_or(Not::Left(Left::Changed)))),
                FolderStep::Remove => pass.removed(yes.map(|()| answer.removed)),
                FolderStep::Aside => pass.moved(yes),
                FolderStep::Over => pass.stop(),
            }
            Some(next(pass))
        }
        /// A failed journal is replaced by the complete state, before continuing.
        pub fn folder_whole(core: &mut Core, handle: u32) -> Option<RecordWrite> {
            Some(core.files.folders.get_mut(&handle)?.record.whole().into())
        }
        pub fn folder_end(core: &mut Core, handle: u32) {
            core.files.folders.remove(&handle);
        }
    }
}

fn next(pass: &mut Pass) -> FolderJob {
    use FolderStep as Step;
    let mut job =
        FolderJob { writes: Vec::new(), step: Step::Over, path: String::new(), id: String::new(), to: Vec::new(), over: None, left: 0, report: None };
    for action in pass.todo() {
        job.step = match action {
            Do::Keep(it) => {
                job.writes.push(it.into());
                continue;
            }
            Do::Hash(path) => {
                job.path = path;
                Step::Hash
            }
            Do::Send(path) => {
                job.path = path;
                Step::Send
            }
            Do::Remove(id) => {
                job.id = id;
                Step::Remove
            }
            Do::Bring { id, to, over } => {
                job.id = id;
                job.to = to;
                job.over = over.map(Into::into);
                Step::Bring
            }
            Do::Aside { path, stamp, to } => {
                job.path = path;
                job.to = to;
                job.over = Some(stamp.into());
                Step::Aside
            }
            Do::Over => {
                let r = &pass.report;
                let skipped = r
                    .left
                    .iter()
                    .filter(|(why, _)| *why != Left::Unreadable)
                    .flat_map(|(why, n)| std::iter::repeat_n(format!("{why:?}"), *n))
                    .collect();
                job.report = Some(FolderReport {
                    up: r.up as u32,
                    down: r.down as u32,
                    both: r.both as u32,
                    removed_here: r.removed_here as u32,
                    removed_there: r.removed_there as u32,
                    held_here: r.held_here.clone(),
                    held_there: r.held_there.clone(),
                    skipped,
                    capped: r.capped,
                    stopped: r.stopped,
                });
                Step::Over
            }
        };
    }
    job.left = pass.left() as u32;
    job
}
