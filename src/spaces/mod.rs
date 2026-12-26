//! What is said in a space and who may say it: messages, the packets they go in, rosters, and what each author signs.
//! And what a device keeps of it ([`kept`]).
#![allow(dead_code)] // until the app asks it
mod cards;
mod file;
mod kept;
mod message;
mod packets;
mod polls;
mod roster;
mod seals;
#[cfg(test)]
mod tests;
mod web_roster;

use crate::crypto::{name_of, verify};
use crate::json::{Json, Map};
use crate::text::units;
#[cfg(not(target_family = "wasm"))]
pub use kept::TABLES;

/// The first `most` units of a text, with � for half a letter at its end: what a text cut there is hashed as everywhere.
fn start(text: &str, most: usize) -> String {
    let start = units::cut(text, most);
    let half = if start.len() < text.len() && units::length(start) < most { "\u{fffd}" } else { "" };
    format!("{start}{half}")
}

/// Whether a text is made of `letters` alone, one to `most` of them.
fn is_word(text: &str, most: usize, letters: impl Fn(u8) -> bool) -> bool {
    (1..=most).contains(&text.len()) && text.bytes().all(letters)
}

/// Whether a text is `digits` hex digits in small letters.
fn is_hex(text: &str, digits: usize) -> bool {
    text.len() == digits && text.bytes().all(|c| matches!(c, b'0'..=b'9' | b'a'..=b'f'))
}

/// The text of a field; none where there is none.
fn text(of: &Json, key: &str) -> Option<String> {
    Some(of.get(key)?.text()?.into_owned())
}

/// A name as it is shown: without the `@` some write before it.
fn bare_name(name: &str) -> String {
    units::trim(units::trim(name).trim_start_matches('@')).into()
}

/// Puts what there is under `key`.
fn put(out: &mut Map, key: &str, one: Option<impl Into<Json>>) {
    if let Some(one) = one {
        out.set(key, one);
    }
}

/// What a list or a text holds, where it holds anything.
fn filled<T: ?Sized + AsRef<[U]>, U>(all: &T) -> Option<&T> {
    (!all.as_ref().is_empty()).then_some(all)
}

/// Any number, without what comes after its point.
fn whole(number: &Json) -> Option<i64> {
    number.int().or_else(|| number.real().filter(|it| it.is_finite()).map(|it| it as i64))
}

fn is_one(of: &Json, key: &str) -> bool {
    of.get(key).and_then(Json::real) == Some(1.0)
}

/// What stands in a list, as text: a text as it is, and anything else as it is written.
fn said(one: &Json) -> String {
    one.text().map_or_else(|| one.to_string(), Into::into)
}

/// The bytes of a hex text. An odd digit at its end counts for nothing, as in every app there is.
fn unhex(text: &str) -> Option<Vec<u8>> {
    let (pairs, odd) = text.split_at_checked(text.len() & !1)?;
    if odd.bytes().all(|c| c.is_ascii_hexdigit()) { crate::files::unhex(pairs) } else { None }
}

/// Whether `signature` is over `words` by the holder of `key`, both in hex, and `by` is the name that key goes by.
fn holds(by: &str, key: &str, signature: &str, words: &[u8]) -> bool {
    unhex(key).zip(unhex(signature)).is_some_and(|(key, signature)| name_of(&key).as_deref() == Some(by) && verify(&key, words, &signature))
}
