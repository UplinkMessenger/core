//! What an account signs for others to believe, and the small rules about people: where an account lives and that it
//! moved, whom it vouches for, which wallet is its own; usernames, links that add someone, safety numbers, cards of files
//! and the addresses of relays.
//!
//! These are rules: nothing here holds a key, knows the time or keeps anything. What an account signs is made here with no
//! signature on it, `words_to_sign` gives the bytes, and whoever holds the key puts the signature in. What others signed
//! is believed only after it is read and checked here, and none of its letters are ever mended.
#![allow(dead_code)] // until the app asks it
mod add_link;
mod address;
mod file_card;
mod home;
mod moves;
mod names;
mod safety;
#[cfg(test)]
mod tests;
mod vouches;
mod wallet;

use crate::crypto::{name_of, verify};
use crate::files::unhex;
use crate::json::Json;
use crate::text::base64;
use std::ops::RangeInclusive;

const MINUTE: i64 = 60 * 1000;
const DAY: i64 = 24 * 60 * MINUTE;

/// A key, as an account is known by, and what it signs with.
type Key = [u8; 33];
type Signature = [u8; 64];

/// The hex digits in the name of an account.
const NAME: RangeInclusive<usize> = 32..=32;

/// Whether a text is hex digits in lower case and nothing else, as many as `digits` allows.
fn is_hex(text: &str, digits: RangeInclusive<usize>) -> bool {
    digits.contains(&text.len()) && text.bytes().all(|c| matches!(c, b'0'..=b'9' | b'a'..=b'f'))
}

fn name(key: &Key) -> String {
    name_of(key).expect("a key of its length")
}

/// The sixteen bytes a name stands for.
fn name_bytes(name: &str) -> Vec<u8> {
    unhex(name).unwrap_or_default()
}

/// Whether the account `name`, whose key is `key` in base64, signed `words`.
fn signed_by(name: &str, key: &str, words: &[u8], signature: &Signature) -> bool {
    base64::exactly::<33>(key).is_some_and(|key| name_of(&key).as_deref() == Some(name) && verify(&key, words, signature))
}

fn text<'a>(json: &'a Json, field: &str) -> Option<&'a str> {
    json.get(field)?.str()
}

/// A field that is `N` bytes in base64.
fn bytes<const N: usize>(json: &Json, field: &str) -> Option<[u8; N]> {
    base64::exactly(text(json, field)?)
}

/// Whether a field is the number one, as what is signed says its version and what is so.
fn is_one(json: &Json, field: &str) -> bool {
    json.get(field).and_then(Json::real) == Some(1.0)
}

/// A time that is signed: no later than any number every reader of it holds exactly.
fn time(json: &Json, field: &str) -> Option<i64> {
    json.get(field)?.int().filter(|at| (0..1 << 53).contains(at))
}
