//! Money: what a wallet holds and pays, and the cards that say so in a chat. A person sees what a payment costs before
//! anything is signed, and what is signed is what they saw. A card, a relay, a chain's server and a connected wallet are
//! all outside: an amount, a coin or an address of theirs counts only once it was held to what the app knows itself.
//!
//! No key of a wallet comes in here. What is to be signed is asked for by its hash.
#![allow(dead_code)] // until the app asks it
pub mod amount;
pub mod book;
pub mod cards;
pub mod chain;
pub mod connect;
pub mod names;
pub mod payments;
pub mod stardust;
pub mod told;
pub mod tx;

#[cfg(test)]
mod tests;
