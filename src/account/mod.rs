//! What the devices of one account keep the same: rows each of them may write ([`rows`]), the records those rows are in
//! ([`record`], with what sets one part of them apart from the rest in [`parts`]), and how the relay keeps them without
//! being able to read them ([`kept`], and [`edge`] for a copy it lost). What a line of a part means is its owner's to say.
#![allow(dead_code)] // until the app asks it
mod edge;
mod kept;
#[cfg(test)]
mod kept_tests;
mod parts;
mod record;
pub mod rows;
mod standings;
#[cfg(test)]
mod tests;
mod things;
