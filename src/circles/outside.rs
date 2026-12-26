//! What the circles ask of the rest of the app: a signature, their rooms on the relay, the key store, the paired device,
//! and what is known elsewhere of people. All of it is in this one place.
use super::engine::finish;
use crate::json::Json;
use crate::running::{Core, ask_invite_word, sign, take_move, tell_pair};
pub(super) use crate::running::{
    choose_move, circle_done, circle_joined, circle_key, circle_put_out, circle_room_again, circle_room_close, circle_room_open, circle_room_send,
    keep_circle_keys, read_access,
};

/// What is done once an answer has come.
pub(super) type Then<T> = Box<dyn FnOnce(&mut Core, T) + Send>;

/// Has the account `by` sign.
pub(super) fn signed(core: &mut Core, by: &str, words: &[u8], then: Then<Option<Vec<u8>>>) {
    sign(core, by, words, |core, signature| {
        then(core, signature.filter(|it| it.len() == 64));
        finish(core);
    });
}

/// Tells the computer or phone this one is paired with, where it is.
pub(super) fn to_pair(core: &mut Core, what: &Json) {
    tell_pair(core, &what.to_string());
}

/// Asks any relay about an invite word.
pub(super) fn ask_word(core: &mut Core, ask: &Json, then: Then<Option<Json>>) {
    ask_invite_word(core, &ask.to_string(), |core, said| {
        then(core, said.and_then(|said| Json::read(&said)));
        finish(core);
    });
}

/// Takes in that an account goes on under another key. `then` has the other keys that are claimed for the same account,
/// as long as nobody has said which it is.
pub(super) fn heard_move(core: &mut Core, statement: &Json, then: Then<Vec<String>>) {
    take_move(core, &statement.to_string(), |core, others| {
        then(core, others.unwrap_or_default());
        finish(core);
    });
}
