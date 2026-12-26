//! One chat as it is read and written in: the rows its page shows ([`rows`]), where a message goes and what a failure does
//! ([`going`]), and what waits for later or is remembered of the writing ([`later`]). A chat of texts, of a linked network
//! and of a space are all put into the one form.
#![allow(dead_code)] // until the app asks it
pub mod going;
pub mod later;
pub mod rows;
pub mod words;

#[cfg(test)]
mod rule_tests;
#[cfg(test)]
mod tests;
