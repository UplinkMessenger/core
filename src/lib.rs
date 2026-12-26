//! Uplink's core: what the app does that is not drawing, on its way into one library (README.md).
//! There is one way in ([`door`], a few C functions that carry bytes), one form for what goes through it ([`wire`]) and
//! one list of what can be asked ([`calls`]), from which `make` writes the Dart side. Everything else here is plain
//! Rust that knows of none of the three but the `calls!` it is listed in.
#![deny(unsafe_code)]

mod account;
pub mod bindings;
pub mod calls;
mod chats;
mod circles;
mod crypto;
#[allow(unsafe_code)]
mod door;
pub mod wire;

mod automod;
mod blocks;
#[cfg(not(target_family = "wasm"))]
mod database;
mod files;
mod json;
mod linked;
mod list;
mod open_chat;
mod packets;
mod pictures;
mod rail;
mod recording;
mod relays;
mod running;
pub mod search;
mod shared_files;
mod signed;
mod spaces;
mod strangers;
mod talk;
mod text;
mod time;
pub mod update;

/// Every part's calls. A new part is added here, and nowhere else.
static PARTS: &[&[&[calls::Call]]] = &[
    search::ROWS,
    search::KEPT,
    text::TOPICS,
    text::RECAP,
    strangers::CALLS,
    pictures::THUMBNAIL,
    pictures::ENCODED,
    pictures::STICKER,
    pictures::ASSISTANT,
    recording::CALLS,
    files::CALLS,
    crypto::P256,
    packets::SEALED,
    crypto::SEALS,
    crypto::STRETCH,
    crypto::CHAIN,
    crypto::KEM,
    crypto::BOXES,
    update::CALLS,
    running::CALLS,
    rail::CALLS,
    chats::CALLS,
];
