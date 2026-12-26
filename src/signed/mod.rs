//! What an account signs for others to believe, and the small rules about people: where an account lives and that it
//! moved, whom it vouches for, which wallet is its own; usernames, links that add someone, safety numbers and
//! cards of files.
//!
//! These are rules: nothing here holds a key, knows the time or keeps anything. What an account signs is made here with no
//! signature on it, `words_to_sign` gives the bytes, and whoever holds the key puts the signature in. What others signed
//! is believed only after it is read and checked here, and none of its letters are ever mended.
#![allow(dead_code)] // until the app asks it
mod add_link;
mod file_card;
mod home;
mod moves;
mod names;
mod safety;
#[cfg(test)]
mod tests;
mod vouches;
mod wallet;

pub use moves::Move;

use crate::crypto::name_of;
use crate::files::{is_hex, unhex};
use crate::json::Json;
use crate::text::base64;
use crate::time::{DAY, MINUTE};
pub use file_card::{FileCard, size};
pub use wallet::read_wallet;

/// A key, as an account is known by, and what it signs with.
type Key = [u8; 33];
type Signature = [u8; 64];

/// The hex digits in the name of an account.
const NAME: usize = 32;

fn name(key: &Key) -> String {
    name_of(key).expect("a key of its length")
}

/// The sixteen bytes a name stands for.
fn name_bytes(name: &str) -> Vec<u8> {
    unhex(name).unwrap_or_default()
}

/// Whether the account `name`, whose key is `key` in base64, signed `words`.
fn signed_by(name: &str, key: &str, words: &[u8], signature: &Signature) -> bool {
    base64::decode(key).is_some_and(|key| crate::crypto::signed_by(name, &key, words, signature))
}

/// A field that is `N` bytes in base64.
fn bytes<const N: usize>(json: &Json, field: &str) -> Option<[u8; N]> {
    base64::exactly(json.get_str(field)?)
}

/// A time that is signed: no later than any number every reader of it holds exactly.
fn time(json: &Json, field: &str) -> Option<i64> {
    json.get(field)?.int().filter(|at| (0..1 << 53).contains(at))
}
