//! Uplink's core: what the app does that is not drawing, on its way into one library (README.md).
//! There is one way in ([`door`], a few C functions that carry bytes), one form for what goes through it ([`wire`]) and
//! one list of what can be asked ([`calls`]), from which `make` writes the Dart side. Everything else here is plain
//! Rust that knows of none of the three but the `calls!` it is listed in.
#![deny(unsafe_code)]

pub mod bindings;
pub mod calls;
#[allow(unsafe_code)]
mod door;
pub mod wire;

mod account;
mod agents;
mod api;
mod assistant;
mod automod;
mod blocks;
mod chats;
mod circles;
mod crypto;
#[cfg(not(target_family = "wasm"))]
mod database;
mod files;
mod friends;
mod helpers;
mod json;
mod linked;
mod list;
mod locks;
mod money;
mod net;
mod open_chat;
mod packets;
mod packs;
mod people;
mod pictures;
mod rail;
mod recaps;
mod recording;
mod relays;
mod running;
pub mod search;
mod shared_files;
mod sign_ins;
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
    search::PEOPLE,
    search::SETTINGS,
    search::WRITING,
    search::EMOJI,
    search::CALLS,
    search::linked::CALLS,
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
    crypto::TUNNEL,
    update::CALLS,
    running::CALLS,
    rail::CALLS,
    api::CALLS,
    api::link::CALLS,
    api::export::CALLS,
    api::settings::CALLS,
    agents::reports::CALLS,
    chats::CALLS,
    list::CALLS,
    open_chat::CALLS,
    open_chat::words::CALLS,
    open_chat::going::CALLS,
    open_chat::later::CALLS,
    open_chat::given::CALLS,
    spaces::list::CALLS,
    spaces::live::CALLS,
    spaces::pages::CALLS,
    spaces::texts::CALLS,
    spaces::room::CALLS,
    talk::CALLS,
    talk::devices::CALLS,
    talk::phones::CALLS,
    talk::songs::CALLS,
    talk::sound::CALLS,
    friends::CALLS,
    helpers::CALLS,
    helpers::store::CALLS,
    linked::lists::CALLS,
    linked::shared::CALLS,
    linked::start::CALLS,
    sign_ins::checks::CALLS,
    linked::CALLS,
    linked::CHECK,
    linked::COOKIES,
    linked::LAYOUT,
    linked::LINKS,
    friends::groups::CALLS,
    circles::CALLS,
    circles::pages::CALLS,
    circles::sharing::CALLS,
    account::CALLS,
    account::access::CALLS,
    account::roster::CALLS,
    account::my_files::CALLS,
    account::invites::CALLS,
    sign_ins::CALLS,
    assistant::CALLS,
    assistant::jobs::CALLS,
    assistant::painting::CALLS,
    locks::CALLS,
    locks::outside::CALLS,
    agents::CALLS,
    money::holders::CALLS,
    money::passes::CALLS,
    money::spending::CALLS,
    money::wallet::CALLS,
    net::CALLS,
    net::board::CALLS,
    net::direct::CALLS,
    net::ledger::CALLS,
    net::start::CALLS,
    net::fallback::CALLS,
    net::homes::CALLS,
    net::lan::CALLS,
    net::links::CALLS,
    net::lora::CALLS,
    net::moves::CALLS,
    net::own::CALLS,
    net::using::CALLS,
    net::visits::CALLS,
    net::ways::CALLS,
    money::vpn::CALLS,
    relays::address::CALLS,
    relays::choice::CALLS,
    relays::here::CALLS,
    people::CALLS,
    signed::CALLS,
    shared_files::engine::CALLS,
    shared_files::book::CALLS,
    shared_files::send::CALLS,
    shared_files::receive::CALLS,
    shared_files::folder::CALLS,
    shared_files::deals::CALLS,
    packs::turns::CALLS,
    packs::messages::CALLS,
    packs::shop::CALLS,
    recaps::requests::CALLS,
    recaps::engine::CALLS,
    recaps::pages::CALLS,
    recaps::launcher::CALLS,
    recaps::day::CALLS,
];
