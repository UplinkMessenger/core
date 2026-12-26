//! The database of a device: one file, in which every engine has tables of its own. All that a turn changes in it, by
//! whichever engine, is kept together or not at all.
use rusqlite::{Connection, ErrorCode, OptionalExtension, Params, Result, Row, ffi};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

/// Each engine's tables, in the order they came to be. A database has as many of these as its version says, and is given
/// the rest as it is opened. So one is only ever added, at the end, and changes the tables before it where they are to
/// be other than they were.
const TABLES: &[&str] = &[
    crate::chats::TABLES,
    crate::spaces::TABLES,
    crate::linked::TABLES,
    crate::search::TABLES,
    crate::recaps::TABLES,
    crate::assistant::TABLES,
    crate::chats::ON_THE_WAY,
];

/// What each engine reads as the app starts: a database with damage there is none to go on with.
const FIRST_READ: &[&[&str]] = &[crate::chats::FIRST_READ];

/// A hold on it, one for each engine that has something in the file.
#[derive(Clone)]
pub struct Database(Arc<Mutex<File>>);

struct File {
    it: Connection,
    /// Whether anything was changed since the last commit.
    begun: bool,
}

impl Database {
    /// The one at `path`, made where there is none; one in memory where no path is given. A damaged one is put aside,
    /// named by when that was, and another made. `again`: a turn failed, so all of it is looked at.
    pub fn open(path: Option<&Path>, now: i64, again: bool) -> Result<Self, String> {
        let went = match (open(path, again), path) {
            (Err(error), Some(at)) if matches!(error.sqlite_error_code(), Some(ErrorCode::NotADatabase | ErrorCode::DatabaseCorrupt)) => {
                put_aside(at, now).map_err(|error| error.to_string())?;
                open(path, again)
            }
            (went, _) => went,
        };
        // What the database says names no file, and nothing that is in it.
        let it = went.map_err(|error| error.to_string())?.ok_or("it was written by a newer version")?;
        Ok(Self(Arc::new(Mutex::new(File { it, begun: false }))))
    }

    fn file(&self) -> MutexGuard<'_, File> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub fn change(&self, sql: &str, with: impl Params) {
        let mut file = self.file();
        let change = || {
            if !file.begun {
                file.it.execute_batch("BEGIN")?;
                file.begun = true;
            }
            file.it.prepare_cached(sql)?.execute(with)
        };
        // A disk that takes no more ends the turn. The core is opened again with all but that.
        change().expect("the database takes a change");
    }

    pub fn find<T>(&self, sql: &str, with: impl Params, read: impl FnMut(&Row) -> Result<T>) -> Vec<T> {
        let find = || self.file().it.prepare_cached(sql)?.query_map(with, read)?.collect::<Result<_>>();
        find().expect("the database can be read")
    }

    /// The first that is found.
    pub fn one<T>(&self, sql: &str, with: impl Params, read: impl FnOnce(&Row) -> Result<T>) -> Option<T> {
        let find = || self.file().it.prepare_cached(sql)?.query_row(with, read).optional();
        find().expect("the database can be read")
    }

    /// Has everything kept that was changed since the last time, by all that have a hold on it.
    pub fn commit(&self) {
        let mut file = self.file();
        if std::mem::take(&mut file.begun) {
            file.it.execute_batch("COMMIT").expect("the database keeps a turn");
        }
    }
}

/// None for one that a newer version wrote, which has tables this one knows nothing of.
fn open(path: Option<&Path>, again: bool) -> Result<Option<Connection>> {
    let file = path.map_or_else(Connection::open_in_memory, Connection::open)?;
    // The app begins again by starting another of itself, which may be here before this one has gone.
    file.busy_timeout(Duration::from_secs(8))?;
    file.set_prepared_statement_cache_capacity(64);
    // One app has it open at a time, and needs no file for others to go by, which a full disk has no room for. What was
    // committed outlives the app being ended. A computer losing its power may take the last moments, and never leaves half
    // of anything.
    file.execute_batch("PRAGMA locking_mode = EXCLUSIVE; PRAGMA journal_mode = WAL; PRAGMA synchronous = NORMAL; PRAGMA secure_delete = ON;")?;
    let version: u32 = file.pragma_query_value(None, "user_version", |row| row.get(0))?;
    let Some(missing) = TABLES.get(version as usize..) else { return Ok(None) };
    if !missing.is_empty() {
        file.execute_batch(&format!("BEGIN; {} PRAGMA user_version = {}; COMMIT;", missing.concat(), TABLES.len()))?;
    }
    if again && file.query_row("PRAGMA quick_check(1)", [], |row| row.get::<_, String>(0))? != "ok" {
        return Err(rusqlite::Error::SqliteFailure(ffi::Error::new(ffi::SQLITE_CORRUPT), None));
    }
    for first in FIRST_READ.concat() {
        file.prepare(first)?.query_map([], |_| Ok(()))?.collect::<Result<()>>()?;
    }
    Ok(Some(file))
}

/// Names the database at `path` and what SQLite keeps beside it otherwise, for someone to look at.
fn put_aside(path: &Path, now: i64) -> std::io::Result<()> {
    for part in ["", "-wal", "-shm"] {
        let file = beside(path, part);
        if file.exists() {
            std::fs::rename(file, beside(path, &format!(".unreadable-{now}{part}")))?;
        }
    }
    Ok(())
}

/// Writes a file beside its place and then puts it there, so that there is always a whole one.
pub fn put_file(path: &Path, what: &[u8]) -> std::io::Result<()> {
    let new = beside(path, ".new");
    let mut file = std::fs::File::create(&new)?;
    file.write_all(what)?;
    file.sync_all()?;
    std::fs::rename(new, path)
}

/// The file whose name is that one's with `suffix` after it.
pub fn beside(path: &Path, suffix: &str) -> PathBuf {
    [path.as_os_str(), suffix.as_ref()].join("".as_ref()).into()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_from_before_an_engine_had_tables_is_given_them_and_keeps_the_rest() {
        let path = std::env::temp_dir().join(format!("uplink-core-{}-before.db", std::process::id()));
        let _ = std::fs::remove_file(&path);
        let before = Connection::open(&path).unwrap();
        before.execute_batch(&format!("{} PRAGMA user_version = 1; INSERT INTO notes VALUES ('next', 7);", TABLES[0])).unwrap();
        drop(before);
        for _ in 0..2 {
            let it = Database::open(Some(&path), 0, false).unwrap();
            assert_eq!(it.one("SELECT value FROM notes", [], |row| row.get(0)), Some(7));
            assert_eq!(it.find("SELECT name FROM spaces", [], |row| row.get::<_, String>(0)), [""; 0]);
            assert_eq!(it.one("PRAGMA user_version", [], |row| row.get(0)), Some(TABLES.len() as i64));
        }
        std::fs::remove_file(&path).unwrap();
    }

    #[test]
    fn what_two_engines_change_in_a_turn_is_kept_together() {
        let path = std::env::temp_dir().join(format!("uplink-core-{}-together.db", std::process::id()));
        let _ = std::fs::remove_file(&path);
        for ends in [true, false] {
            let one = Database::open(Some(&path), 0, false).unwrap();
            let other = one.clone();
            one.change("REPLACE INTO notes VALUES ('one', ?1)", [ends]);
            other.change("INSERT INTO spaces (name) VALUES (?1)", [ends]);
            if ends {
                one.commit();
                other.commit();
            }
        }
        let it = Database::open(Some(&path), 0, false).unwrap();
        assert_eq!(it.find("SELECT value FROM notes", [], |row| row.get::<_, i64>(0)), [1]);
        assert_eq!(it.find("SELECT name FROM spaces", [], |row| row.get::<_, String>(0)), ["1"]);
        // Windows deletes no open file.
        drop(it);
        std::fs::remove_file(&path).unwrap();
    }
}
