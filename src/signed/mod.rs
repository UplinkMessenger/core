//! What an account signs for others to believe, and the small rules about people: where an account lives and that it
//! moved, whom it vouches for, which wallet is its own; usernames, links that add someone, safety numbers and
//! cards of files.
//!
//! These are rules: nothing here knows the time or keeps anything. What an account signs is made here with no
//! signature on it, `words_to_sign` gives the bytes, and whoever holds the key puts the signature in. What others signed
//! is believed only after it is read and checked here, and none of its letters are ever mended.
mod add_link;
mod file_card;
#[allow(dead_code)] // until the relay's part makes them
mod home;
#[allow(dead_code)] // the same
mod moves;
mod names;
mod safety;
#[cfg(test)]
mod tests;
mod vouches;
mod wallet;

pub use file_card::{FileCard, size};
pub use home::HomeRecord;
pub use moves::Move;
pub use names::{is_username, split_username, tidy_username};
pub use vouches::{Vouch, Vouches};
pub use wallet::{WalletWord, newer_wallet, read_wallet};

use crate::crypto::name_of;
use crate::files::{is_hex, unhex};
use crate::json::Json;
use crate::relays::address;
use crate::text::base64;
use crate::time::{DAY, MINUTE};
use crate::{calls, wire};
use add_link::AddLink;
use file_card::Card;
use safety::Scanned;

/// A key, as an account is known by, and what it signs with.
type Key = [u8; 33];
type Signature = [u8; 64];

wire! {
    /// Files on the card a friend sent.
    pub struct FilesSent {
        /// What the space they are kept in is made of: 64 hex digits.
        pub seed: String,
        /// Each of them as the files' own rules read it, a JSON list.
        pub files: String,
    }
    /// A username as it is typed, and the relay it is on, where one is typed after it.
    pub struct Username {
        pub name: String,
        pub relay: Option<String>,
    }
}

calls! {
    now {
        /// What a link says that adds someone. None for any other text.
        pub fn add_link_read(text: &str) -> Option<AddLink> {
            AddLink::read(text)
        }
        /// The link that adds the account `id` by its `username`. The relay it is on is said only with the account, which holds
        /// what that relay answers to it.
        pub fn add_link(username: &str, id: Option<&str>, relay: Option<&str>, referral: Option<&str>) -> String {
            add_link::add_link(username, id, relay, referral)
        }
        /// Whether it can be a username.
        pub fn username_fits(typed: &str) -> bool {
            is_username(typed)
        }
        pub fn username_split(typed: &str) -> Username {
            let (name, relay) = split_username(typed);
            Username { name, relay }
        }
        /// The sixty digits two accounts share, by their names and keys. None where one is no key.
        pub fn safety_number(my_id: &str, my_key: &str, their_id: &str, their_key: &str) -> Option<String> {
            safety::safety_number(my_id, my_key, their_id, their_key)
        }
        /// What the code on the other's screen carries.
        pub fn safety_code(digits: &str) -> String {
            safety::safety_code(digits)
        }
        pub fn safety_compare(scanned: &str, digits: &str) -> Scanned {
            safety::compare_safety(scanned, digits)
        }
        /// Whether a friend was compared under the key held for them now. `kept` is every friend who was.
        pub fn safety_was_compared(kept: &str, id: &str, key: &str) -> bool {
            safety::was_compared(kept, id, key)
        }
        /// The friends who were compared, with this one under `key`, or without them.
        pub fn safety_mark(kept: &str, id: &str, key: Option<&str>) -> String {
            safety::mark_compared(kept, id, key)
        }
        /// The 33 bytes of an account's key, in base64 or in hex.
        pub fn account_key(key: &str) -> Option<Vec<u8>> {
            safety::read_key(key).map(Vec::from)
        }
        /// The files that some words from a friend are the card of. None for any other words.
        pub fn files_sent_read(words: &str) -> Option<FilesSent> {
            FileCard::read(words).map(FilesSent::from)
        }
        /// The files of a card that came without its words, as JSON.
        pub fn files_sent_of(card: &str) -> Option<FilesSent> {
            FileCard::from_json(&Json::read(card)?).map(FilesSent::from)
        }
        /// The card of some files, the JSON of `s`, their seed, and `a`, a list of them. None where they are too many.
        pub fn files_sent_card(card: &str) -> Option<Card> {
            FileCard::from_json(&Json::read(card)?).map(|card| card.said())
        }
        /// What a list shows of a message: a card's line, or the message as it is.
        pub fn files_sent_preview(words: &str) -> &str {
            file_card::preview(words)
        }
        /// How many bytes the small picture of each may have where so many files go together.
        pub fn files_sent_picture_room(files: u32) -> u32 {
            file_card::picture_room(files as usize) as u32
        }
        /// The seed of the space an account keeps the files it sends friends in, from the key its devices share.
        pub fn files_sent_seed(shared_key: &[u8]) -> String {
            file_card::seed_of_sent(shared_key)
        }
        /// Whether it can be the relay in `maya@relay.example.com`.
        pub fn relay_host_fits(host: &str) -> bool {
            address::is_relay_host(host)
        }
        /// Whether a relay someone else named may be asked: one on the public internet, at the usual port.
        pub fn relay_host_may_be_asked(host: &str) -> bool {
            address::may_ask(host)
        }
        /// The address of the hub at a relay's host.
        pub fn relay_hub_of_host(host: &str) -> Option<String> {
            address::hub_of_host(host)
        }
        /// A hub's address in the one way it is kept and compared. None for what is none.
        pub fn relay_hub(address: &str) -> Option<String> {
            address::canonical(address)
        }
        /// The host an account is shown at, of one of its homes, with its port where that is not the usual one.
        pub fn relay_host_of_home(address: &str) -> Option<String> {
            address::host_of_home(address)
        }
    }
}

impl From<FileCard> for FilesSent {
    fn from(card: FileCard) -> Self {
        Self { seed: card.seed, files: Json::List(card.files).to_string() }
    }
}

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
