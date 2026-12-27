//! What writes in a space for a person: an agent, such as a coding assistant, with a key of its own and the paper by which
//! the person lets it speak in their name ([`papers`]), and the agents that were made on this device ([`book`]). And what a
//! person tells those who look after the app: whom they report, and what they think of it ([`reports`]).
#![allow(dead_code)] // until the app asks it
mod book;
mod papers;
mod reports;
#[cfg(test)]
mod tests;

pub use papers::{Proof, Said};
