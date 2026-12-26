//! The chats of other apps' accounts, each through a helper program that talks to the service ([`crate::helpers`]). Here is
//! what an account's chats hold and how that changes ([`account`]), and where it is kept ([`shelf`]), with the rules for
//! what the screens show of it.
#![allow(dead_code)] // until the app asks it
mod account;
mod alerts;
mod carry;
mod chat;
mod check;
mod cookies;
#[cfg(not(target_family = "wasm"))]
mod database;
mod doing;
mod heard;
mod layout;
mod links;
mod lists;
mod message;
#[cfg(test)]
mod rules;
#[cfg(test)]
mod runs;
pub mod shelf;
mod shown;
#[cfg(test)]
mod tests;
mod threads;
mod workspaces;

use crate::json::{Json, Map};
pub use account::{Account, Ask};
#[cfg(not(target_family = "wasm"))]
pub use database::TABLES;
pub use message::Message;
pub(crate) use message::{bare, file_number};
pub use shelf::Shelf;
pub use shown::*;

/// Anything as text: a text as it is, and the rest as it is written.
pub(crate) fn said(one: &Json) -> String {
    one.text().map_or_else(|| one.to_string(), Into::into)
}

/// The same for what may not be there, which is empty.
pub(crate) fn word(one: Option<&Json>) -> String {
    one.filter(|it| !it.is_null()).map(said).unwrap_or_default()
}

pub(crate) fn flag(one: Option<&Json>) -> bool {
    one == Some(&Json::Bool(true))
}

/// Any number, without what comes after its point.
pub(crate) fn whole(one: Option<&Json>) -> Option<i64> {
    one?.real().filter(|it| it.is_finite()).and_then(|real| one?.int().or(Some(real as i64)))
}

/// Puts what there is under `key`.
pub(crate) fn put(out: &mut Map, key: &str, one: Option<impl Into<Json>>) {
    if let Some(one) = one {
        out.set(key, one);
    }
}
