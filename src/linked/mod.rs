//! The chats of other apps' accounts: Messenger, Instagram, X, Slack and Discord, each through a helper program that talks
//! to the service. Here is what an account's chats hold and how that changes ([`account`]), and where it is kept
//! ([`shelf`]), with the rules for what the screens show of it.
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
mod shelf;
mod shown;
#[cfg(test)]
mod tests;
mod threads;
mod workspaces;

use crate::json::{Json, Map};
#[cfg(not(target_family = "wasm"))]
pub use database::TABLES;
pub use shown::*;

/// Anything as text: a text as it is, and the rest as it is written.
fn said(one: &Json) -> String {
    one.text().map_or_else(|| one.to_string(), Into::into)
}

/// The same for what may not be there, which is empty.
fn word(one: Option<&Json>) -> String {
    one.filter(|it| !it.is_null()).map(said).unwrap_or_default()
}

fn flag(one: Option<&Json>) -> bool {
    one == Some(&Json::Bool(true))
}

/// Any number, without what comes after its point.
fn whole(one: Option<&Json>) -> Option<i64> {
    one?.real().filter(|it| it.is_finite()).and_then(|real| one?.int().or(Some(real as i64)))
}

/// Puts what there is under `key`.
fn put(out: &mut Map, key: &str, one: Option<impl Into<Json>>) {
    if let Some(one) = one {
        out.set(key, one);
    }
}
