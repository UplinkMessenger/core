//! Who goes on under new keys, as this device was told: of each identity the first statement both of its keys signed, and
//! whoever else said they are the same person. The first stays, whatever the old key signs later, since a thief has it too;
//! where two claim to be somebody they are nobody, until the person here picks one.
use crate::crypto::{name_of, verify};
use crate::files::{hex, unhex};
use crate::json;
use crate::json::{Json, Map};
use crate::signed::Move;
use std::collections::HashSet;

/// How often one may move, one after the other, and how many are kept who claim one name.
const MOST_MOVES: usize = 8;
const MOST_CLAIMS: usize = 64;

/// What became of a statement.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Taken {
    First,
    Again,
    /// Another was there first.
    Contested,
    /// It leads to an identity that has moved itself.
    Refused,
}

/// Everything said of one identity.
struct Claims {
    /// The first is the one that was heard first.
    all: Vec<Move>,
    heard: i64,
    contested: Option<i64>,
    chosen: Option<String>,
}

impl Claims {
    fn is_contested(&self) -> bool {
        self.all.len() > 1 && self.chosen.is_none()
    }
    /// The one that counts.
    fn next(&self) -> Option<&Move> {
        match &self.chosen {
            Some(new) => self.all.iter().find(|it| it.new == *new),
            None => self.all.first().filter(|_| !self.is_contested()),
        }
    }
}

#[derive(Default)]
pub struct Moves(Vec<Claims>);

impl Moves {
    pub fn read(kept: &str) -> Self {
        let kept = Json::read(kept).unwrap_or(Json::Null);
        let each = |name: &str| {
            let all = kept.get(name).and_then(Json::list).unwrap_or_default().iter();
            // One that was signed ahead of a clock then is fine now.
            all.filter_map(|it| Some((Move::check(it.get("m")?, i64::MAX, None)?, it.get("at").and_then(Json::int)))).collect::<Vec<_>>()
        };
        let mut it = Self::default();
        for (one, at) in each("first") {
            if it.of(&one.old).is_none() {
                it.0.push(Claims { all: vec![one], heard: at.unwrap_or(0), contested: None, chosen: None });
            }
        }
        for (one, at) in each("others") {
            let Some(claims) = it.0.iter_mut().find(|it| it.all[0].old == one.old) else { continue };
            if claims.all.iter().all(|it| it.new != one.new) {
                claims.all.push(one);
                claims.contested = at.or(claims.contested);
            }
        }
        for (old, new) in kept.get("chosen").map(Json::members).unwrap_or_default() {
            it.choose(old, new.str().unwrap_or_default());
        }
        it
    }

    pub fn to_keep(&self) -> String {
        let one = |it: &Move, at: i64| json!({"m": it.to_json(), "at": at});
        let first: Vec<_> = self.0.iter().map(|it| one(&it.all[0], it.heard)).collect();
        let others: Vec<_> = self.0.iter().flat_map(|it| it.all[1..].iter().map(|other| one(other, it.contested.unwrap_or(0)))).collect();
        let mut chosen = Map::default();
        for it in &self.0 {
            if let Some(new) = &it.chosen {
                chosen.set(&it.all[0].old, new.as_str());
            }
        }
        json!({"first": first, "others": others, "chosen": chosen}).to_string()
    }

    /// Takes a statement that was checked. Only one of an identity that means something here is to be given to this: a friend,
    /// someone in a circle, or this device's own; so a stranger can't fill what is kept.
    pub fn take(&mut self, said: Move, now: i64) -> Taken {
        if self.has_moved(&said.new) {
            return Taken::Refused;
        }
        let Some(claims) = self.0.iter_mut().find(|it| it.all[0].old == said.old) else {
            self.0.push(Claims { all: vec![said], heard: now, contested: None, chosen: None });
            return Taken::First;
        };
        if claims.all[0].new == said.new {
            return Taken::Again;
        }
        if claims.all.len() < MOST_CLAIMS && claims.all.iter().all(|it| it.new != said.new) {
            claims.all.push(said);
            claims.contested = Some(now);
        }
        Taken::Contested
    }

    /// Picks, of those who say they are somebody, the one who is. False where nobody of that name said so.
    pub fn choose(&mut self, old: &str, new: &str) -> bool {
        let claims = self.0.iter_mut().find(|it| it.all[0].old == old && it.all.iter().any(|it| it.new == new));
        claims.map(|it| it.chosen = Some(new.into())).is_some()
    }

    fn of(&self, old: &str) -> Option<&Claims> {
        self.0.iter().find(|it| it.all[0].old == old)
    }
    /// Everyone who said they are the one who had that identity, the first heard first.
    pub fn claims(&self, old: &str) -> &[Move] {
        self.of(old).map_or(&[], |it| &it.all)
    }
    /// When that was first heard, and when somebody else last said so.
    pub fn heard(&self, old: &str) -> Option<(i64, Option<i64>)> {
        self.of(old).map(|it| (it.heard, it.contested))
    }
    /// Whether an identity is nobody any more.
    pub fn has_moved(&self, id: &str) -> bool {
        self.of(id).is_some()
    }
    pub fn is_contested(&self, id: &str) -> bool {
        self.of(id).is_some_and(Claims::is_contested)
    }
    /// The statement by which someone goes on, where there is one that counts.
    pub fn next(&self, id: &str) -> Option<&Move> {
        self.of(id)?.next()
    }

    /// Whom an identity goes on as in the end: itself where it never moved, and nobody where that is contested.
    pub fn current(&self, id: &str) -> Option<String> {
        let (mut at, mut seen) = (id, HashSet::from([id]));
        for _ in 0..=MOST_MOVES {
            let Some(claims) = self.of(at) else { return Some(at.into()) };
            at = &claims.next()?.new;
            if !seen.insert(at) {
                return None;
            }
        }
        None
    }
    /// The key of that one, where it isn't the one asked for.
    pub fn current_key(&self, id: &str) -> Option<[u8; 33]> {
        let current = self.current(id).filter(|it| it != id)?;
        self.0.iter().flat_map(|it| &it.all).find(|it| it.new == current).map(|it| it.new_key)
    }
    /// The identities that someone had before.
    pub fn before(&self, id: &str) -> Vec<&str> {
        let old = self.0.iter().map(|it| it.all[0].old.as_str());
        old.filter(|old| *old != id && self.current(old).as_deref() == Some(id)).collect()
    }
}

// --- as it is said

/// What a friend is told of it.
pub(super) fn say_to_friend(it: &Move) -> Json {
    json!({"m": it.to_json()})
}
/// Reads that. It may come through anybody, as the signatures are what counts.
pub fn told(said: &Json, now: i64) -> Option<Move> {
    Move::check(said.get("m")?, now, None)
}

/// What the old key signs in a circle, for versions that know no more than that.
pub(super) fn words_in_circle(circle: &str, new: &str) -> String {
    format!("ghost-circle was|{circle}|{new}")
}

/// Who someone in a circle was before.
#[derive(Clone, Debug, PartialEq)]
pub enum Was {
    /// By a whole statement, for [`Moves`].
    Moved(Box<Move>),
    /// The identity a device had until its person signed in to an account on it. It counts only in the circles, and never for one
    /// that moved, which is nobody's any more.
    Joined(String),
}

/// Reads what the identity `from` says of itself in a circle, by the circle's seed. The relay says who it is from.
pub fn was(said: &Json, circle: &str, from: &str, now: i64) -> Option<Was> {
    if let Some(it) = said.get("mv").and_then(|it| Move::check(it, now, None)).filter(|it| it.new == from) {
        return Some(Was::Moved(it.into()));
    }
    let bytes = |key: &str| said.get_str(key).and_then(unhex);
    let key = bytes("k")?;
    let old = name_of(&key).filter(|old| old != from)?;
    verify(&key, words_in_circle(circle, from).as_bytes(), &bytes("sig")?).then_some(Was::Joined(old))
}

/// Says that in a circle: with the old key's own signature beside the statement, for versions that only know that.
pub(super) fn say_in_circle(it: &Move, signature: &[u8]) -> Json {
    json!({"t": "was", "mv": it.to_json(), "k": hex(&it.old_key), "sig": hex(signature)})
}
