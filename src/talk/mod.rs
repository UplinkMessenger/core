//! Calls: a space's or a friend's, from the names it goes by to the last connection mended. Nothing here has a clock, a
//! socket or a microphone: each is told what happened, and says what is to be done.
//!
//! [`names`] is what a call's rooms, keys and links are. [`session`] is the call this device is in, with its [`whispers`],
//! how it asks for [`sound`] and the [`music`] played to it; [`ringing`] what there is to answer; and [`elsewhere`] a call
//! on another of the account's devices.
#![allow(dead_code)] // until the app asks it
mod captions;
mod elsewhere;
mod mix;
mod music;
mod names;
#[cfg(test)]
mod ring_tests;
mod ringing;
mod session;
#[cfg(test)]
mod session_tests;
mod sound;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod whisper_tests;
mod whispers;
