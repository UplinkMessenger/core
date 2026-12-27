//! What is said in a space and who may say it: messages, the packets they go in, rosters, and what each author signs.
//! And what a device keeps of it ([`kept`]).
mod cards;
pub mod composer;
pub mod feed;
pub mod follow;
pub mod gathering;
pub(crate) mod file;
mod kept;
pub mod list;
pub mod live;
pub(crate) mod message;
mod packets;
pub mod pairing;
pub mod pages;
mod polls;
pub mod room;
pub(crate) mod roster;
mod seals;
#[cfg(test)]
mod tests;
pub mod texts;
pub mod wave;
mod web_roster;

use crate::crypto::signed_by;
use crate::files::is_hex;
use crate::json::{Json, Map};
use crate::text::units;
use crate::text::units::start;
#[cfg(not(target_family = "wasm"))]
pub use kept::TABLES;
pub(crate) use message::Mention;

/// Whether a text is made of `letters` alone, one to `most` of them.
fn is_word(text: &str, most: usize, letters: impl Fn(u8) -> bool) -> bool {
    (1..=most).contains(&text.len()) && text.bytes().all(letters)
}

/// A name as it is shown: without the `@` some write before it.
pub(crate) fn bare_name(name: &str) -> String {
    units::trim(units::trim(name).trim_start_matches('@')).into()
}

/// Puts what there is under `key`.
pub(crate) fn put(out: &mut Map, key: &str, one: Option<impl Into<Json>>) {
    if let Some(one) = one {
        out.set(key, one);
    }
}

/// What a list or a text holds, where it holds anything.
fn filled<T: ?Sized + AsRef<[U]>, U>(all: &T) -> Option<&T> {
    (!all.as_ref().is_empty()).then_some(all)
}

/// What stands in a list, as text: a text as it is, and anything else as it is written.
pub(crate) fn said(one: &Json) -> String {
    one.text().map_or_else(|| one.to_string(), Into::into)
}

/// The bytes of a hex text. An odd digit at its end counts for nothing, as in every app there is.
pub(crate) fn unhex(text: &str) -> Option<Vec<u8>> {
    let (pairs, odd) = text.split_at_checked(text.len() & !1)?;
    if odd.bytes().all(|c| c.is_ascii_hexdigit()) { crate::files::unhex(pairs) } else { None }
}

/// Whether `signature` is over `words` by the holder of `key`, both in hex, and `by` is the name that key goes by.
pub(crate) fn holds(by: &str, key: &str, signature: &str, words: &[u8]) -> bool {
    unhex(key).zip(unhex(signature)).is_some_and(|(key, signature)| signed_by(by, &key, words, &signature))
}
