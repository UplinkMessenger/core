//! Circles: a group of people with spaces of its own, held together by one signed record that every member keeps the
//! newest of. These are the rules: what a record says, who may change it and how, what goes round beside it, and the keys
//! its members share.
#![allow(dead_code)] // until the app asks it
mod blend;
mod change;
mod inboxes;
mod invites;
pub mod keys;
pub(crate) mod links;
mod pay;
pub(crate) mod record;
#[cfg(test)]
mod record_tests;
mod relays;
mod rights;
#[cfg(test)]
mod tests;
pub(crate) mod welcome;

pub use blend::Tag;
pub use record::{HUES, Kind, Record, Space, Writers, owner_move_words};
pub use rights::Right;
