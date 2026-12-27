//! The form a room was kept in before it had rows of its own: a file with its messages, a second one with what was said
//! since that was written, and many choices of the app, each a text of its own. It is taken in whenever another version
//! of the app has written some of it, and is still written, so that the version before this one finds it where it looks.
use super::books::{Book, Books, Paper, Rank, deletion_in, reactions_in, tip_in, votes_in};
use super::shelf::{Message, Shelves};
use crate::files::hex;
use crate::json::Json;
use sha2::{Digest, Sha256};
use std::collections::{HashMap, HashSet};

/// The choice a part of a room is in.
fn choice(room: &str, part: &str) -> String {
    if part.starts_with(':') { format!("hangout_{room}{part}_v") } else { format!("hangout_{room}_{part}") }
}

/// The messages of a room's file, with what its `tail` says of them since. The tail is lots of lines, each lot after a
/// line that says how long the file was that it goes with: a version that knows no tail writes the file alone. None
/// where the file is no list.
fn messages_in(file: &[u8], tail: &[u8]) -> Option<(Vec<Message>, bool)> {
    let Some(Json::List(rows)) = Json::read(str::from_utf8(file).ok()?) else { return None };
    let (mut said, mut is_ours) = (HashMap::new(), true);
    let text = String::from_utf8_lossy(tail);
    let mut complete = matches!(text, std::borrow::Cow::Borrowed(_));
    for line in text.split(['\n', '\r']) {
        if line.trim().is_empty() {
            continue;
        }
        let Some(line @ Json::Map(_)) = Json::read(line) else {
            // A final append may be interrupted. Keep all complete messages
            // visible, but do not retire the original tail.
            complete = false;
            continue;
        };
        if let Some(length) = line.get("on").and_then(Json::int) {
            is_ours = length == file.len() as i64;
            if !is_ours {
                said.clear();
            }
        } else if is_ours {
            let gone = line.get("gone").and_then(Json::list).unwrap_or_default();
            let gone: Vec<_> = gone.iter().filter_map(|id| Some((id.str()?.to_owned(), None))).collect();
            if let Some(Json::Text(id)) = line.get("id") {
                said.insert(id.clone(), message_in(line));
            }
            said.extend(gone);
        }
    }
    let mut all: Vec<_> = rows.into_iter().filter_map(message_in).filter(|it| !said.contains_key(&it.id)).collect();
    all.extend(said.into_values().flatten());
    Some((all, complete))
}

/// A message as it was kept: its own JSON, with its author at the end.
fn message_in(mut row: Json) -> Option<Message> {
    let (id, at) = (row.get("id")?.str()?.to_owned(), row.get("at")?.int()?);
    let Json::Map(it) = &mut row else { return None };
    let Some(Json::Text(author)) = it.remove("f") else { return None };
    Some(Message { id, at, author, body: row.to_string() })
}
fn row_of(message: &Message) -> Option<String> {
    let Some(Json::Map(mut row)) = Json::read(&message.body) else { return None };
    row.remove("f");
    row.set("f", message.author.as_str());
    Some(Json::Map(row).to_string())
}

/// Whether `a` says more of one message than `b`: it was edited later, or is signed and the other not.
fn is_newer(a: &Message, b: &Message) -> bool {
    let of = |it: &Message| {
        let it = Json::read(&it.body)?;
        Some((it.get("ed").and_then(Json::int).unwrap_or(0), it.get("sl").is_some()))
    };
    a.author == b.author && a.body != b.body && of(a) > of(b)
}

fn list(all: &[String]) -> String {
    format!("[{}]", all.join(","))
}
fn map<'a>(all: impl Iterator<Item = (&'a str, String)>) -> String {
    let all: Vec<_> = all.map(|(name, said)| format!("{}:{said}", Json::from(name))).collect();
    format!("{{{}}}", all.join(","))
}

enum Earlier<'a> {
    Choices,
    File(&'a [u8], &'a [u8]),
    Unavailable,
}

impl Shelves {
    /// Takes in what another version of the app wrote of a room since the core last read or wrote it, as what came from
    /// another device: what is kept already stays, and the newer word counts. `file`: that with its messages, and the
    /// one with what was said since. `choices`: those about the room, by name.
    ///
    /// What is signed is as unchecked as it was there.
    pub fn take_old(&mut self, room: &str, file: Option<(&[u8], &[u8])>, choices: &[(String, String)], now: i64) {
        let source = file.map_or(Earlier::Choices, |(file, tail)| Earlier::File(file, tail));
        self.take_parts(room, source, choices, now, false);
        // A good transfer in memory can be exported in memory. It does not
        // establish that a physical file has been checked.
        if self.file_reads.get(room) == Some(&true) {
            self.file_reads.remove(room);
        }
    }

    /// The two files are one record. A missing base with a tail still beside
    /// it is not a fresh installation. The room's other choices remain usable.
    pub fn take_files(&mut self, room: &str, readable: bool, file: Option<&[u8]>, tail: Option<&[u8]>, choices: &[(String, String)], now: i64) {
        let source = match (readable, file, tail) {
            (false, _, _) | (true, None, Some(_)) => Earlier::Unavailable,
            (true, Some(file), tail) => Earlier::File(file, tail.unwrap_or_default()),
            (true, None, None) => Earlier::Choices,
        };
        self.take_parts(room, source, choices, now, true);
    }

    fn take_parts(&mut self, room: &str, source: Earlier<'_>, choices: &[(String, String)], now: i64, disk: bool) {
        let text = |part: &str| choices.iter().find(|it| it.0 == choice(room, part)).map_or("", |it| &it.1);

        self.take_old_messages(room, source, [":d", "m", "amh"].map(text), now, disk);
        let (said, seals) = self.sealed_news(room, [":r", ":rs"], text);
        for it in reactions_in(&said, &seals) {
            self.books(room, |books| books.react(&it));
        }
        // The newest poll stands first there.
        let (said, seals) = self.sealed_news(room, ["v", ":vs"], text);
        for it in votes_in(&said, &seals).chunk_by(|a, b| a.poll == b.poll).rev().flatten() {
            self.books(room, |books| books.vote(it));
        }
        for part in [":t", ":n", ":cx", ":i", ":p", "ama", ":o", ":u", ":s"] {
            if self.is_news(room, part, text(part).as_bytes(), b"")
                && let Some(it) = Json::read(text(part))
            {
                self.books(room, |books| books.take_part(part, &it));
            }
        }
        for paper in Paper::ALL {
            let text = text(paper.name());
            if self.is_news(room, paper.name(), text.as_bytes(), b"")
                && let Some(it) = Json::read(text)
                && let Some(rank) = rank_of(paper, &it)
            {
                self.books(room, |books| books.take_paper(paper, &rank, text));
            }
        }
    }

    fn take_old_messages(&mut self, room: &str, source: Earlier<'_>, [deletions, messages, held]: [&str; 3], now: i64, disk: bool) {
        // Deletions go first, for nothing they took away to come back.
        for it in self.news(room, ":d", deletions).iter().filter_map(deletion_in) {
            self.books(room, |books| books.bury(&it));
            if it.writer.is_some() && self.shelf.message(room, &it.id).map(|had| had.author) == it.writer {
                self.let_go(room, &it.id);
            }
        }

        // Validate before recording a fingerprint. In particular, a bad
        // snapshot must not replace the last successful import mark.
        let (readable, messages) = match source {
            Earlier::Unavailable => (false, Vec::new()),
            Earlier::Choices if messages.is_empty() => (true, Vec::new()),
            Earlier::Choices => self.take_rows(room, messages.as_bytes(), b"", disk),
            Earlier::File(file, tail) => self.take_rows(room, file, tail, disk),
        };
        self.file_reads.insert(room.into(), readable);
        for it in &messages {
            if self.shelf.message(room, &it.id).is_some_and(|had| is_newer(it, &had)) {
                self.put(room, it);
            }
        }
        self.add(room, messages, now);
        for it in self.news(room, "amh", held).into_iter().filter_map(message_in) {
            let is_here = self.shelf.message(room, &it.id).is_some();
            self.books(room, |books| {
                let is_new = books.held_message(&it.id).is_none_or(|had| is_newer(&it, &had));
                if !is_here && is_new && !books.took_away(&it) {
                    books.hold(&it);
                }
            });
        }
    }

    fn take_rows(&mut self, room: &str, file: &[u8], tail: &[u8], disk: bool) -> (bool, Vec<Message>) {
        let Some((rows, complete)) = messages_in(file, tail) else { return (false, vec![]) };
        // A partial tail can still contribute rows to a transfer in memory,
        // but never authorizes replacing the two files on disk.
        if !complete {
            return (!disk, rows);
        }
        (true, if self.is_news(room, "m", file, tail) { rows } else { vec![] })
    }

    pub fn files_checked(&self, room: &str) -> bool {
        self.file_reads.contains_key(room)
    }

    pub fn file_write_failed(&mut self, room: &str) {
        self.file_reads.remove(room);
        self.books(room, |it| it.strike(Book::Before, "m", ""));
    }

    /// What of a room the version before this one doesn't find as it is now, each by the name of its choice. Where
    /// messages are kept in files, the text named `hangout_<room>_m` is the room's file, and the one beside it is to go.
    pub fn give_old(&mut self, room: &str) -> Vec<(String, String)> {
        let mut all = self.old_books(room);
        if self.file_reads.get(room) != Some(&false) {
            all.push(("m".into(), choice(room, "m"), self.old_rows(room)));
        }
        // An empty one that was never there is not missed, but for `:i`: that none of the messages is the circle's alone, and
        // that nobody has asked yet, are two things.
        all.retain(|(part, _, text)| {
            let known = self.books(room, |books| books.is_marked(Book::Before, part));
            (known || part == ":i" || !matches!(text.as_str(), "[]" | "{}")) && self.is_news(room, part, text.as_bytes(), b"")
        });
        all.into_iter().map(|(_, name, text)| (name, text)).collect()
    }

    fn old_rows(&self, room: &str) -> String {
        list(&self.shelf.before(room, None, self.most).iter().rev().filter_map(row_of).collect::<Vec<_>>())
    }

    /// The other parts of a room, each with the name it is known by and that of its choice.
    fn old_books(&mut self, room: &str) -> Vec<(String, String, String)> {
        let polls: Vec<_> = self.books(room, |books| books.all(Book::Votes).rev().map(str::to_owned).collect());
        let (mut polls, others): (Vec<_>, Vec<_>) = polls.into_iter().partition(|id| self.shelf.message(room, id).is_some());
        polls.extend(others);
        self.books(room, |books| {
            let (reactions, on_reactions) = books.reactions_said(|_| true, |_, _| true);
            let (votes, on_votes) = books.votes_said(polls.iter().map(String::as_str), |_, _| true);
            let ids = |book| list(&books.all(book).filter(|id| !id.is_empty()).map(|id| Json::from(id).to_string()).collect::<Vec<_>>());
            let mut all = vec![
                (":r", reactions.to_string()),
                (":rs", on_reactions.to_string()),
                ("v", votes.to_string()),
                (":vs", on_votes.to_string()),
                (":d", list(&books.texts(Book::Deleted))),
                (":t", map(books.all(Book::Tips).map(|id| (id, list(&books.texts_on(Book::Tips, id)))))),
                (":n", map(books.each(Book::Names).map(|(person, line)| (person, Json::from(line.said.as_str()).to_string())))),
                (":cx", map(books.each(Book::Worn).map(|(person, line)| (person, line.said.clone())))),
                (":p", ids(Book::Proved)),
                (":u", list(&books.texts(Book::Unsaid))),
                (":s", list(&books.texts(Book::Signing))),
                (":o", list(&[books.texts(Book::Awaiting), books.texts(Book::Unsent)].concat())),
                ("amh", list(&books.held().iter().filter_map(row_of).collect::<Vec<_>>())),
                ("ama", list(&books.texts(Book::Approvals))),
            ];
            all.extend(Paper::ALL.iter().filter_map(|paper| Some((paper.name(), books.paper(*paper)?))));
            if books.knows_inside() {
                all.push((":i", ids(Book::Inside)));
            }
            all.into_iter().map(|(part, text)| (part.to_owned(), choice(room, part), text)).collect()
        })
    }

    /// Whether a part of a room, with what is beside it, is another than the core last read or wrote. From now on it is
    /// not.
    fn is_news(&mut self, room: &str, part: &str, bytes: &[u8], beside: &[u8]) -> bool {
        let sum = hex(&Sha256::new().chain_update(bytes).chain_update(beside).finalize());
        self.books(room, |books| {
            let is_known = books.line(Book::Before, part, "").is_some_and(|line| line.said == sum);
            !bytes.is_empty() && !is_known && books.write(Book::Before, part, "", sum)
        })
    }
    /// What is in a list that is news.
    fn news(&mut self, room: &str, part: &str, text: &str) -> Vec<Json> {
        match self.is_news(room, part, text.as_bytes(), b"").then(|| Json::read(text)) {
            Some(Some(Json::List(all))) => all,
            _ => Vec::new(),
        }
    }
    /// What is in a part and in the one with its seals, where either is news.
    fn sealed_news<'a>(&mut self, room: &str, parts: [&str; 2], text: impl Fn(&str) -> &'a str) -> (Json, Json) {
        if !parts.map(|part| self.is_news(room, part, text(part).as_bytes(), b"")).contains(&true) {
            return (Json::Null, Json::Null);
        }
        let [said, seals] = parts.map(|part| Json::read(text(part)).into());
        (said, seals)
    }
}

/// How new a paper says it is.
fn rank_of(paper: Paper, it: &Json) -> Option<Rank<'_>> {
    let it = if let Paper::WebRoster = paper { it.get("r")? } else { it };
    // Of two rosters of one version the one that is here stays.
    let signature = if let Paper::Roster | Paper::WebRoster = paper { "" } else { it.get("s")?.str()? };
    Some(Rank { epoch: it.get("e").and_then(Json::int).unwrap_or(0), version: it.get("v")?.int()?, signature })
}

impl Books {
    /// Takes what an older version kept in a choice of its own.
    fn take_part(&mut self, part: &str, it: &Json) {
        let ids = || it.list().into_iter().flatten().filter_map(Json::str);
        match part {
            ":t" => {
                for (message, tips) in it.members() {
                    for tip in tips.list().into_iter().flatten().filter_map(tip_in) {
                        self.tip(message, &tip);
                    }
                }
            }
            ":n" => {
                for (person, name) in it.members() {
                    self.name(person, name.str().unwrap_or_default());
                }
            }
            ":cx" => {
                for (person, worn) in it.members().iter().filter(|it| it.1.map().is_some()) {
                    self.wear(person, &worn.to_string());
                }
            }
            ":i" => self.know_inside(ids()),
            ":p" => self.mark(Book::Proved, ids()),
            "ama" => {
                for approval in it.list().into_iter().flatten() {
                    self.approve(approval);
                }
            }
            _ => self.take_waiting(part, it.list().unwrap_or_default()),
        }
    }

    /// Has the packets that wait there wait here, where they don't yet.
    fn take_waiting(&mut self, part: &str, all: &[Json]) {
        let books = [Book::Awaiting, Book::Unsent, Book::Unsaid, Book::Signing];
        let had: HashSet<_> = books.iter().flat_map(|book| self.waiting(*book)).map(|it| it.what.to_string()).collect();
        for it in all {
            let is = |name: &str| it.get(name).and_then(Json::bool) == Some(true);
            let Some(what) = it.get("w").filter(|what| what.map().is_some() && !had.contains(&what.to_string())) else { continue };
            let book = match part {
                ":u" => Book::Unsaid,
                ":s" => Book::Signing,
                _ if is("receipt") => Book::Awaiting,
                _ => Book::Unsent,
            };
            self.queue(book, what, is("k"), is("r"));
        }
    }

    /// The texts of a book's lines, as they stand in it.
    fn texts(&self, book: Book) -> Vec<String> {
        self.all(book).flat_map(|about| self.texts_on(book, about)).collect()
    }
    fn texts_on(&self, book: Book, about: &str) -> Vec<String> {
        self.lines(book, about).iter().map(|line| line.said.clone()).collect()
    }
}

#[cfg(test)]
mod file_tests {
    use super::*;

    fn shelves() -> Shelves {
        Shelves::in_blocks(&[], super::super::FEW).unwrap()
    }

    fn checked(kept: &mut Shelves, room: &str) -> bool {
        kept.books(room, |books| books.is_marked(Book::Before, "m"))
    }

    #[test]
    fn a_failed_read_blocks_only_this_rooms_file_until_a_good_read() {
        let mut kept = shelves();
        let names = [(choice("one", ":n"), r#"{"aa":"Ada"}"#.to_owned())];
        let message = br#"[{"id":"news","at":1,"x":"hello","f":"aa"}]"#;
        let row = messages_in(message, b"").unwrap().0;
        assert!(!kept.files_checked("one"));
        kept.take_files("one", false, None, None, &names, 3);
        assert!(kept.files_checked("one"));
        assert_eq!(kept.read("one").name_of("aa"), Some("Ada"));
        for room in ["one", "two"] {
            kept.add(room, row.clone(), 4);
        }
        kept.take_files("two", true, None, None, &[], 4);
        assert!(kept.give_old("one").is_empty());
        assert!(!checked(&mut kept, "one"));
        assert!(kept.give_old("two").iter().any(|(name, _)| name == &choice("two", "m")));
        kept.take_files("one", true, None, Some(b"orphan"), &[], 4);
        assert!(kept.give_old("one").is_empty());
        kept.take_files("one", true, Some(b"[]"), None, &[], 5);
        assert!(kept.give_old("one").iter().any(|(name, _)| name == &choice("one", "m")));
        kept.file_write_failed("one");
        assert!(!kept.files_checked("one"));
        assert!(!checked(&mut kept, "one"));
        kept.take_files("one", true, Some(b"[]"), None, &[], 6);
        assert!(kept.give_old("one").iter().any(|(_, text)| text.contains("news")));
        kept.forget();
        assert!(!kept.files_checked("one"));
    }

    #[test]
    fn an_interrupted_tail_still_shows_complete_rows_without_retiring_the_original() {
        let mut kept = shelves();
        let row = br#"{"id":"news","at":1,"x":"hello","f":"aa"}"#;
        for partial in [b"{".as_slice(), b"\xff"] {
            let tail = [row.as_slice(), b"\n", partial].concat();
            kept.take_files("one", true, Some(b"[]"), Some(&tail), &[], 4);
            assert_eq!(kept.page("one", None, 10).len(), 1);
            assert!(!checked(&mut kept, "one"));
            assert!(kept.give_old("one").is_empty());
        }
        kept.take_files("one", true, Some(b"[]"), Some(row), &[], 4);
        assert!(checked(&mut kept, "one"));
        assert!(kept.give_old("one").iter().any(|(_, text)| text.contains("news")));
    }
}
