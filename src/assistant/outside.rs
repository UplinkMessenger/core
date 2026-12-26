//! What the other devices of this account are told.
use super::Assistant;
use super::dm::Send;
use super::engine::room;
use crate::running::{Core, assistant_send};

pub(super) fn send(core: &mut Core, who: Assistant, generation: u32, sends: Vec<Send>) {
    for Send { ticket, kind, body, way } in sends {
        assistant_send(core, who, &kind, &body.to_string(), way, move |core, went| {
            if ticket != 0
                && let Some(it) = room(core, who)
                && it.generation == generation
            {
                it.chat.sent(ticket, went.unwrap_or(false));
                let more = std::mem::take(&mut it.chat.sends);
                send(core, who, generation, more);
            }
        });
    }
}
