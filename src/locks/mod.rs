//! What a person shuts on their own device: the app itself, behind a PIN and a second step ([`lock`]), and the vault of
//! logins and notes they keep in it and share with friends ([`vault`]).
//!
//! A PIN, a password and a key are in memory only while they are used, are overwritten there after, and stand in no
//! error. So nothing here that holds one can be printed.
#![allow(dead_code)] // until the app asks it
mod code;
mod items;
mod key;
mod lock;
mod record;
#[cfg(test)]
pub mod tests;
mod vault;
#[cfg(test)]
mod vault_tests;
