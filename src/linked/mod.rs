//! The chats of other apps' accounts, each through a helper program that talks to the service ([`crate::helpers`]). Here is
//! what an account's chats hold and how that changes ([`account`]), and where it is kept ([`shelf`]), with the rules for
//! what the screens show of it.
mod account;
mod accounts;
pub(crate) mod alerts;
mod carry;
mod chat;
pub(crate) mod check;
mod cookies;
#[cfg(not(target_family = "wasm"))]
mod database;
pub(crate) mod directory;
pub(crate) mod workspace_rules;
mod doing;
mod heard;
#[cfg(test)]
mod joined;
mod layout;
mod links;
pub mod lists;
pub(crate) mod merged;
mod message;
#[cfg(test)]
mod rules;
#[cfg(test)]
pub(crate) mod runs;
pub mod shared;
pub mod shelf;
mod shown;
mod snapshot;
pub mod start;
#[cfg(test)]
mod tests;
pub(crate) mod threads;
mod workspaces;
pub(crate) mod workspace;

use crate::json::{Json, Map};
pub use account::{Account, Ask};
pub use accounts::{CALLS, Linked, asks, linked_closed, linked_keep_old_form, linked_messages, with_helper};
pub use check::CALLS as CHECK;
pub use cookies::{CALLS as COOKIES, Cookie};
pub(crate) use cookies::cookies_in;
#[cfg(not(target_family = "wasm"))]
pub use database::TABLES;

/// The same device database identity used in the linked-account history.
#[cfg(not(target_family = "wasm"))]
pub(crate) fn database_id(database: &crate::database::Database) -> Option<String> {
    database::Shelved(database.clone(), "").database_id()
}
pub use layout::CALLS as LAYOUT;
pub use links::CALLS as LINKS;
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
