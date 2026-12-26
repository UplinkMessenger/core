//! Spaces: rooms people talk in. Here is what a device keeps of each: its messages ([`history`]) and what was said of them
//! and of the room itself ([`books`]).
#![allow(dead_code)] // until the app asks it
mod books;
mod carry;
#[cfg(not(target_family = "wasm"))]
mod database;
mod history;
mod shelf;
#[cfg(test)]
mod tests;

#[cfg(not(target_family = "wasm"))]
pub use database::TABLES;
