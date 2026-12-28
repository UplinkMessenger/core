//! Spaces in the device's database: a row for every room, message and line of a book.
use super::books::{Book, Line};
use super::shelf::{Message, Shelf, units};
use crate::blocks::Block;
use crate::database::Database;
use rusqlite::{Result, Row, params};
use std::cell::RefCell;
use std::collections::HashMap;

pub const TABLES: &str = "
    CREATE TABLE spaces (id INTEGER PRIMARY KEY, name TEXT NOT NULL UNIQUE);
    CREATE TABLE space_messages (
        space INTEGER NOT NULL, id BLOB NOT NULL, at INTEGER NOT NULL, author TEXT NOT NULL, body TEXT NOT NULL,
        PRIMARY KEY (space, id)
    );
    CREATE INDEX space_messages_placed ON space_messages (space, at, id);
    CREATE TABLE space_books (
        space INTEGER NOT NULL, book INTEGER NOT NULL, about TEXT NOT NULL, who TEXT NOT NULL,
        first INTEGER NOT NULL, last INTEGER NOT NULL, said TEXT NOT NULL,
        PRIMARY KEY (space, book, about, who)
    ) WITHOUT ROWID;
";

pub struct Shelved {
    db: Database,
    rooms: RefCell<HashMap<String, i64>>,
}

fn message(row: &Row) -> Result<Message> {
    Ok(Message { id: id(row.get(0)?), at: row.get(1)?, author: row.get(2)?, body: row.get(3)? })
}

/// The id with these [`units`].
fn id(units: Vec<u8>) -> String {
    String::from_utf16_lossy(&units.as_chunks::<2>().0.iter().map(|&unit| u16::from_be_bytes(unit)).collect::<Vec<_>>())
}

impl Shelved {
    pub fn new(db: Database) -> Self {
        Self { db, rooms: RefCell::new(HashMap::new()) }
    }

    fn room_id(&self, room: &str) -> Option<i64> {
        if let Some(&id) = self.rooms.borrow().get(room) {
            return Some(id);
        }
        let id = self.db.one("SELECT id FROM spaces WHERE name = ?1", [room], |row| row.get(0))?;
        self.rooms.borrow_mut().insert(room.to_owned(), id);
        Some(id)
    }

    fn ensure_room(&self, room: &str) -> i64 {
        if let Some(id) = self.room_id(room) {
            return id;
        }
        self.db.change("INSERT OR IGNORE INTO spaces (name) VALUES (?1)", [room]);
        let id = self.db.one("SELECT id FROM spaces WHERE name = ?1", [room], |row| row.get(0)).expect("the room was just inserted");
        self.rooms.borrow_mut().insert(room.to_owned(), id);
        id
    }
}

impl Shelf for Shelved {
    fn forget(&mut self) {
        self.rooms.get_mut().clear();
        self.db.change("DELETE FROM space_messages", []);
        self.db.change("DELETE FROM space_books", []);
        self.db.change("DELETE FROM spaces", []);
    }

    fn message(&self, room: &str, id: &str) -> Option<Message> {
        let space = self.room_id(room)?;
        self.db.one("SELECT id, at, author, body FROM space_messages WHERE space = ?1 AND id = ?2", params![space, units(id)], message)
    }
    fn put(&mut self, room: &str, it: &Message) {
        let space = self.ensure_room(room);
        self.db.change(
            "REPLACE INTO space_messages (space, id, at, author, body) VALUES (?1, ?2, ?3, ?4, ?5)",
            params![space, units(&it.id), it.at, it.author, it.body],
        );
    }
    fn take_out(&mut self, room: &str, id: &str) {
        let Some(space) = self.room_id(room) else { return };
        self.db.change("DELETE FROM space_messages WHERE space = ?1 AND id = ?2", params![space, units(id)]);
    }
    fn count(&self, room: &str) -> usize {
        let Some(space) = self.room_id(room) else { return 0 };
        let count = self.db.one("SELECT count(*) FROM space_messages WHERE space = ?1", [space], |row| row.get::<_, i64>(0));
        count.unwrap_or(0) as usize
    }
    fn before(&self, room: &str, place: Option<(i64, &str)>, most: usize) -> Vec<Message> {
        let Some(space) = self.room_id(room) else { return Vec::new() };
        let most = most as i64;
        match place {
            Some((at, id)) => self.db.find(
                "SELECT id, at, author, body FROM space_messages WHERE space = ?1 AND (at, id) < (?3, ?4) ORDER BY at DESC, id DESC LIMIT ?2",
                params![space, most, at, units(id)],
                message,
            ),
            None => self.db.find(
                "SELECT id, at, author, body FROM space_messages WHERE space = ?1 ORDER BY at DESC, id DESC LIMIT ?2",
                params![space, most],
                message,
            ),
        }
    }
    fn first(&self, room: &str) -> Option<(i64, String)> {
        let space = self.room_id(room)?;
        self.db.one("SELECT at, id FROM space_messages WHERE space = ?1 ORDER BY at, id LIMIT 1", [space], |row| Ok((row.get(0)?, id(row.get(1)?))))
    }

    fn lines(&self, room: &str) -> Vec<(Book, String, Line)> {
        let Some(space) = self.room_id(room) else { return Vec::new() };
        let lines = self.db.find("SELECT book, about, who, first, last, said FROM space_books WHERE space = ?1", [space], |row| {
            let line = Line { who: row.get(2)?, first: row.get(3)?, last: row.get(4)?, said: row.get(5)? };
            Ok((row.get::<_, u8>(0)?, row.get(1)?, line))
        });
        lines.into_iter().filter_map(|(book, about, line)| Some((*Book::ALL.get(book as usize)?, about, line))).collect()
    }
    fn write(&mut self, room: &str, book: Book, about: &str, line: &Line) {
        let space = self.ensure_room(room);
        self.db.change(
            "REPLACE INTO space_books (space, book, about, who, first, last, said) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            params![space, book as u8, about, line.who, line.first, line.last, line.said],
        );
    }
    fn strike(&mut self, room: &str, book: Book, about: &str, who: &str) {
        let Some(space) = self.room_id(room) else { return };
        self.db.change("DELETE FROM space_books WHERE space = ?1 AND book = ?2 AND about = ?3 AND who = ?4", params![space, book as u8, about, who]);
    }

    fn commit(&mut self) -> Vec<Block> {
        self.db.commit();
        Vec::new()
    }
}
