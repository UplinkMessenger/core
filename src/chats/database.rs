//! Conversations in a database of the device's own: one file, a row for every message.
use super::carry::OURS;
use super::shelf::{Block, ChatState, Head, Placed, Row, Shelf};
use rusqlite::{Connection, ErrorCode, OptionalExtension, Params, Result, ffi, params};
use std::fs::{self, File};
use std::io::{self, ErrorKind, Read, Write};
use std::path::{Path, PathBuf};
use std::time::Duration;

/// Raised by whoever changes the tables, who also says how one of the number before becomes one of this.
const VERSION: i64 = 1;

const TABLES: &str = "
    CREATE TABLE threads (
        id INTEGER PRIMARY KEY, address TEXT NOT NULL, made INTEGER NOT NULL, unread INTEGER NOT NULL, read_at INTEGER NOT NULL,
        archived INTEGER NOT NULL, pinned INTEGER NOT NULL, muted INTEGER NOT NULL, draft TEXT, jumbled INTEGER NOT NULL
    );
    CREATE TABLE rows (
        id INTEGER PRIMARY KEY, thread INTEGER NOT NULL, place INTEGER NOT NULL, body TEXT NOT NULL, at INTEGER NOT NULL,
        out INTEGER NOT NULL, state INTEGER NOT NULL, notice TEXT, mid TEXT, kept INTEGER
    );
    CREATE INDEX rows_placed ON rows (thread, place);
    CREATE INDEX rows_written ON rows (thread, out, at, place);
    CREATE INDEX rows_named ON rows (thread, mid, place) WHERE mid IS NOT NULL;
    CREATE TABLE notes (name TEXT PRIMARY KEY, value INTEGER NOT NULL) WITHOUT ROWID;
";

const ROW: &str = "SELECT id, thread, place, body, at, out, state, notice, mid, kept FROM rows";

/// What is read as the app starts: a database with damage there is none to go on with.
const FIRST_READ: [&str; 2] = [
    "SELECT value FROM notes",
    "SELECT length(address), (SELECT length(body) FROM rows WHERE thread = threads.id ORDER BY place DESC LIMIT 1) FROM threads",
];

pub struct Database {
    file: Connection,
    /// The file that has them in the form of before.
    old_form: Option<PathBuf>,
    /// Whether anything was changed since the last commit.
    begun: bool,
}

impl Database {
    /// The one at `path`, made where there is none; one in memory where no path is given. A damaged one is put aside,
    /// named by when that was, and another made. `again`: a turn failed, so all of it is looked at.
    pub fn open(path: Option<&Path>, old_form: Option<&Path>, now: i64, again: bool) -> Result<Self, String> {
        let open = || -> Result<Result<Self, String>> {
            let file = path.map_or_else(Connection::open_in_memory, Connection::open)?;
            // The app begins again by starting another of itself, which may be here before this one has gone.
            file.busy_timeout(Duration::from_secs(8))?;
            file.set_prepared_statement_cache_capacity(32);
            // One app has it open at a time, and needs no file for others to go by, which a full disk has no room for.
            // What was committed outlives the app being ended. A computer losing its power may take the last moments,
            // and never leaves half of anything.
            file.execute_batch(
                "PRAGMA locking_mode = EXCLUSIVE; PRAGMA journal_mode = WAL; PRAGMA synchronous = NORMAL; PRAGMA secure_delete = ON;",
            )?;
            let version: i64 = file.pragma_query_value(None, "user_version", |row| row.get(0))?;
            if version > VERSION {
                return Ok(Err("it was written by a newer version".into()));
            }
            if version == 0 {
                file.execute_batch(&format!("BEGIN; {TABLES} PRAGMA user_version = {VERSION}; COMMIT;"))?;
            }
            if again && file.query_row("PRAGMA quick_check(1)", [], |row| row.get::<_, String>(0))? != "ok" {
                return Err(rusqlite::Error::SqliteFailure(ffi::Error::new(ffi::SQLITE_CORRUPT), None));
            }
            for first in FIRST_READ {
                file.prepare(first)?.query_map([], |_| Ok(()))?.collect::<Result<()>>()?;
            }
            Ok(Ok(Self { file, old_form: old_form.map(Into::into), begun: false }))
        };
        let went = match (open(), path) {
            (Err(error), Some(path)) if matches!(error.sqlite_error_code(), Some(ErrorCode::NotADatabase | ErrorCode::DatabaseCorrupt)) => {
                put_aside(path, now).map_err(|error| error.to_string())?;
                open()
            }
            (went, _) => went,
        };
        // What the database says names no file, and nothing that is in it.
        went.map_err(|error| error.to_string())?
    }

    fn change(&mut self, sql: &str, with: impl Params) {
        let change = || {
            if !self.begun {
                self.file.execute_batch("BEGIN")?;
                self.begun = true;
            }
            self.file.prepare_cached(sql)?.execute(with)
        };
        // A disk that takes no more ends the turn. The core is opened again with all but that.
        change().expect("the database takes a change");
    }

    fn find(&mut self, how: &str, with: impl Params) -> Vec<Placed> {
        let find = || -> Result<Vec<_>> { self.file.prepare_cached(&format!("{ROW} {how}"))?.query_map(with, placed)?.collect() };
        find().expect("the database can be read")
    }
}

/// Names the database at `path` and what SQLite keeps beside it otherwise, for someone to look at.
fn put_aside(path: &Path, now: i64) -> io::Result<()> {
    for part in ["", "-wal", "-shm"] {
        let file = beside(path, part);
        if file.exists() {
            fs::rename(file, beside(path, &format!(".unreadable-{now}{part}")))?;
        }
    }
    Ok(())
}

fn beside(path: &Path, suffix: &str) -> PathBuf {
    [path.as_os_str(), suffix.as_ref()].join("".as_ref()).into()
}

fn placed(row: &rusqlite::Row) -> Result<Placed> {
    Ok(Placed {
        thread: row.get(1)?,
        place: row.get(2)?,
        row: Row {
            id: row.get(0)?,
            body: row.get(3)?,
            at: row.get(4)?,
            out: row.get(5)?,
            state: ChatState::ALL.get(row.get::<_, u8>(6)? as usize).copied().unwrap_or(ChatState::Received),
            notice: row.get(7)?,
            mid: row.get(8)?,
            kept: row.get(9)?,
        },
    })
}

impl Shelf for Database {
    fn heads(&mut self) -> Vec<Head> {
        let read = || -> Result<Vec<_>> {
            let of = "SELECT id, address, made, unread, read_at, archived, pinned, muted, draft, jumbled FROM threads ORDER BY made, id";
            self.file
                .prepare(of)?
                .query_map([], |row| {
                    Ok(Head {
                        id: row.get(0)?,
                        address: row.get(1)?,
                        made: row.get(2)?,
                        unread: row.get(3)?,
                        read_at: row.get(4)?,
                        archived: row.get(5)?,
                        pinned: row.get(6)?,
                        muted: row.get(7)?,
                        draft: row.get(8)?,
                        jumbled: row.get(9)?,
                    })
                })?
                .collect()
        };
        read().expect("the database can be read")
    }
    fn set_head(&mut self, it: &Head) {
        self.change(
            "REPLACE INTO threads VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
            params![it.id, it.address, it.made, it.unread, it.read_at, it.archived, it.pinned, it.muted, it.draft, it.jumbled],
        );
    }
    fn drop_head(&mut self, thread: i64) {
        self.change("DELETE FROM rows WHERE thread = ?1", [thread]);
        self.change("DELETE FROM threads WHERE id = ?1", [thread]);
    }

    fn put(&mut self, Placed { thread, place, row }: &Placed) {
        self.change(
            "REPLACE INTO rows (id, thread, place, body, at, out, state, notice, mid, kept) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
            params![row.id, thread, place, row.body, row.at, row.out, row.state as u8, row.notice, row.mid, row.kept],
        );
    }
    fn drop_row(&mut self, id: i64) {
        self.change("DELETE FROM rows WHERE id = ?1", [id]);
    }
    fn row(&mut self, id: i64) -> Option<Placed> {
        self.find("WHERE id = ?1", [id]).pop()
    }
    fn named(&mut self, thread: i64, mid: &str) -> Option<Placed> {
        self.find("WHERE thread = ?1 AND mid = ?2 ORDER BY place LIMIT 1", params![thread, mid]).pop()
    }
    fn before(&mut self, thread: i64, place: i64, most: usize) -> Vec<Placed> {
        self.find("WHERE thread = ?1 AND place < ?2 ORDER BY place DESC LIMIT ?3", params![thread, place, most as i64])
    }
    fn written(&mut self, thread: i64, out: bool, from: i64, to: i64, most: usize) -> Vec<Placed> {
        let how = "WHERE thread = ?1 AND out = ?2 AND at BETWEEN ?3 AND ?4 ORDER BY at DESC, place DESC LIMIT ?5";
        self.find(how, params![thread, out, from, to, most as i64])
    }
    fn after(&mut self, thread: i64, at: i64, jumbled: bool) -> Option<i64> {
        let first = |out: bool| -> Result<Option<i64>> {
            let how = if jumbled {
                "SELECT min(place) FROM rows WHERE thread = ?1 AND out = ?2 AND at > ?3"
            } else {
                "SELECT place FROM rows WHERE thread = ?1 AND out = ?2 AND at > ?3 ORDER BY at, place LIMIT 1"
            };
            self.file.prepare_cached(how)?.query_row(params![thread, out, at], |row| row.get(0)).optional().map(Option::flatten)
        };
        [first(false), first(true)].into_iter().filter_map(|it| it.expect("the database can be read")).min()
    }

    fn note(&mut self, name: &str) -> Option<i64> {
        let read = || self.file.prepare_cached("SELECT value FROM notes WHERE name = ?1")?.query_row([name], |row| row.get(0)).optional();
        read().expect("the database can be read")
    }
    fn set_note(&mut self, name: &str, value: i64) {
        self.change("REPLACE INTO notes VALUES (?1, ?2)", params![name, value]);
    }

    fn commit(&mut self) -> Vec<Block> {
        if std::mem::take(&mut self.begun) {
            self.file.execute_batch("COMMIT").expect("the database keeps a turn");
        }
        Vec::new()
    }

    fn old_form(&mut self, whole: bool) -> io::Result<Option<Vec<u8>>> {
        let Some(path) = &self.old_form else { return Ok(None) };
        let read = || {
            let mut text = Vec::new();
            File::open(path)?.take(if whole { u64::MAX } else { OURS.len() as u64 }).read_to_end(&mut text)?;
            Ok(Some(text))
        };
        read().or_else(|error: io::Error| if error.kind() == ErrorKind::NotFound { Ok(None) } else { Err(error) })
    }
    fn keep_old_form(&mut self, text: Vec<u8>) -> io::Result<()> {
        let Some(path) = &self.old_form else { return Ok(()) };
        // Written beside its place and then put there, so that there is always a whole one.
        let new = beside(path, ".new");
        let mut file = File::create(&new)?;
        file.write_all(&text)?;
        file.sync_all()?;
        fs::rename(new, path)
    }
    fn put_old_form_aside(&mut self, now: i64) -> io::Result<()> {
        self.old_form.as_ref().map_or(Ok(()), |path| fs::rename(path, beside(path, &format!(".unreadable-{now}"))))
    }
}
