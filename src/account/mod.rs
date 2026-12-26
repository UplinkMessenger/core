//! A person's account: the [`words`] all its keys are made of and the [`backup`] those open, how a device comes into it
//! ([`entry`], or by a code, [`handover`]) and which [`devices`] are in it, how its person is shown ([`profile`]), and starting
//! over with new keys ([`afresh`], with [`moves`] for who did). Then what its devices keep the same: rows each of them may write
//! ([`rows`]), the records those rows are in ([`record`], with what sets one part of them apart from the rest in [`parts`]), and
//! how the relay keeps them without being able to read them ([`kept`], and [`edge`] for a copy it lost). What a line of a part
//! means is its owner's to say.
#![allow(dead_code)] // until the app asks it
mod afresh;
#[cfg(test)]
mod afresh_tests;
mod backup;
mod devices;
#[cfg(test)]
mod devices_tests;
mod edge;
mod entry;
#[cfg(test)]
mod entry_tests;
mod handover;
#[cfg(test)]
mod handover_tests;
mod invites;
#[cfg(test)]
mod invites_tests;
mod kept;
#[cfg(test)]
mod kept_tests;
mod moves;
mod my_files;
mod parts;
pub mod profile;
mod record;
pub mod rows;
mod standings;
mod strangers;
#[cfg(test)]
mod testing;
#[cfg(test)]
mod tests;
mod things;
mod words;
#[cfg(test)]
mod words_tests;
