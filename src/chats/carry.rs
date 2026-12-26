//! The form conversations were kept in before they had rows of their own: one JSON text with all of them. It is read
//! once, and still written now and then, so that the version before this one finds them where it looks.
use super::shelf::{self, ChatState, Head};
use serde::de::{Deserializer, Error, Visitor};
use serde::{Deserialize, Serialize};

/// The whole of it.
#[derive(Serialize, Deserialize)]
pub struct All {
    /// Written by the core, and nobody has written over it since: 1.
    #[serde(default, skip_serializing_if = "is_no")]
    core: u8,
    pub next: Option<i64>,
    #[serde(default)]
    pub threads: Vec<Thread>,
}

fn is_no(core: &u8) -> bool {
    *core == 0
}

impl All {
    pub fn read(text: &[u8]) -> Option<Self> {
        serde_json::from_slice(text).ok()
    }
    pub fn of(next: i64, threads: Vec<Thread>) -> Self {
        Self { core: 1, next: Some(next), threads }
    }
    /// Whether no other version has written it since the core did.
    pub fn is_ours(&self) -> bool {
        self.core == 1
    }
}

#[derive(Serialize, Deserialize)]
pub struct Thread {
    id: i64,
    a: String,
    m: Option<i64>,
    #[serde(default)]
    u: bool,
    ra: Option<i64>,
    #[serde(default)]
    ar: bool,
    #[serde(default)]
    p: bool,
    #[serde(default)]
    mu: bool,
    #[serde(default, deserialize_with = "maybe_loose")]
    d: Option<String>,
    /// [`Head::jumbled`], which only a browser's blocks have.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    j: bool,
    #[serde(default)]
    pub rows: Vec<Row>,
}

impl Thread {
    pub fn of(head: &Head, rows: Vec<Row>) -> Self {
        let it = head.clone();
        Self {
            id: it.id,
            a: it.address,
            m: Some(it.made),
            u: it.unread,
            ra: Some(it.read_at),
            ar: it.archived,
            p: it.pinned,
            mu: it.muted,
            d: it.draft,
            j: it.jumbled,
            rows,
        }
    }
    /// What it says beside its rows; made at `now` where it doesn't say when.
    pub fn head(&self, now: i64) -> Head {
        Head {
            id: self.id,
            address: self.a.clone(),
            made: self.m.unwrap_or(now),
            unread: self.u,
            read_at: self.ra.unwrap_or(0),
            archived: self.ar,
            pinned: self.p,
            muted: self.mu,
            draft: self.d.clone(),
            jumbled: self.j,
        }
    }
}

#[derive(Serialize, Deserialize)]
pub struct Row {
    i: i64,
    #[serde(deserialize_with = "loose")]
    b: String,
    t: i64,
    #[serde(default)]
    o: bool,
    #[serde(default)]
    s: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    n: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    m: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    k: Option<i64>,
}

impl From<Row> for shelf::Row {
    fn from(it: Row) -> Self {
        let state = ChatState::named(&it.s).unwrap_or(ChatState::Received);
        Self { id: it.i, body: it.b, at: shelf::on_a_calendar(it.t), out: it.o, state, notice: it.n, mid: it.m, kept: it.k }
    }
}

impl From<&shelf::Row> for Row {
    fn from(it: &shelf::Row) -> Self {
        let state = format!("{:?}", it.state).to_lowercase();
        Self { i: it.id, b: it.body.clone(), t: it.at, o: it.out, s: state, n: it.notice.clone(), m: it.mid.clone(), k: it.kept }
    }
}

/// A text that may hold half an emoji, as one cut in two by an old version does. The half becomes the sign for a letter
/// that can't be read, which is how it was drawn.
fn loose<'de, D: Deserializer<'de>>(from: D) -> Result<String, D::Error> {
    struct Text;
    impl Visitor<'_> for Text {
        type Value = String;
        fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
            f.write_str("a text")
        }
        fn visit_bytes<E: Error>(self, bytes: &[u8]) -> Result<String, E> {
            if let Ok(text) = str::from_utf8(bytes) {
                return Ok(text.into());
            }
            // The halves are the one thing serde_json passes on here that is no UTF-8: three bytes each.
            let mut whole = bytes.to_vec();
            for at in 0..whole.len().saturating_sub(2) {
                if whole[at] == 0xed && whole[at + 1] >= 0xa0 {
                    whole[at..at + 3].copy_from_slice("\u{fffd}".as_bytes());
                }
            }
            String::from_utf8(whole).map_err(E::custom)
        }
    }
    from.deserialize_bytes(Text)
}

fn maybe_loose<'de, D: Deserializer<'de>>(from: D) -> Result<Option<String>, D::Error> {
    #[derive(Deserialize)]
    struct Loose(#[serde(deserialize_with = "loose")] String);
    Ok(Option::<Loose>::deserialize(from)?.map(|it| it.0))
}
