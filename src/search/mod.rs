//! Finds what someone types: among rows handed over with the question, or among messages kept from one letter to the
//! next, or among all that the device holds.
#![allow(dead_code)] // until the app asks it
#[cfg(not(target_family = "wasm"))]
mod database;
mod emoji;
mod index;
mod kept;
mod people;
mod query;
mod rows;
mod saved;
mod settings;
mod shelf;
#[cfg(test)]
mod tests;
mod writing;

#[cfg(not(target_family = "wasm"))]
pub(crate) use database::TABLES;
pub use kept::CALLS as KEPT;
pub use rows::CALLS as ROWS;

pub use kept::{SearchMessage, search_add, search_close, search_find, search_open};
pub use rows::SearchFound;
