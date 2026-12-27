//! A notification reply is a one-time send request. A later successful
//! database open may restore its words, never the request to send them.
use super::Notices;
use crate::{chats, running::Core, text::units};
use zeroize::Zeroizing;

pub(super) struct Unsent {
    store: String,
    thread: i64,
    words: Zeroizing<String>,
}

impl Notices {
    pub(crate) fn forget_replies(&mut self) {
        self.replies.clear();
    }
}

pub(super) fn hold(core: &mut Core, store: &str, thread: i64, words: &str) {
    let words = units::trim(words);
    if thread < 1 << 40 || words.is_empty() || store.is_empty() {
        return;
    }
    // Never create a chat for a stale notification. The only time a
    // previously unknown thread can be recovered is while the store is shut.
    if core.chats.are_open() && core.chats.address_of(thread).is_none() {
        return;
    }
    let waiting = &mut core.notices.replies;
    // Same bound as the phone's pending notification buttons.
    if waiting.len() >= 50 {
        waiting.pop_front();
    }
    waiting.push_back(Unsent { store: store.into(), thread, words: Zeroizing::new(words.into()) });
    recover(core, store);
}

pub(super) fn recover(core: &mut Core, store: &str) {
    if !core.chats.are_open() {
        return;
    }
    for reply in std::mem::take(&mut core.notices.replies) {
        if reply.store != store {
            continue;
        }
        let thread = reply.thread;
        let Some(address) = core.chats.address_of(thread).filter(|it| it.starts_with('@')).map(str::to_owned) else {
            continue;
        };
        let busy = core.chats.list_texts().any(|(id, _, _, draft)| id == thread && draft.is_some());
        if busy {
            // Keep the existing draft intact. As with a failed send from the
            // composer, only an explicit user action can retry this row.
            if let Some(offer) = chats::chat_offer(core, &address, false, None, None)
                && offer.thread == thread
            {
                chats::chat_not_sent(core, offer, &reply.words);
            }
        } else {
            chats::chat_draft(core, thread, &reply.words);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{hold, recover};
    use crate::notices::menu::{ButtonAction, ChatButtonStep, chat_button_step};
    use crate::running::tests::Device;
    use crate::{chats, running::Core};

    #[test]
    fn a_button_can_retry_only_an_open_and_only_once() {
        use ChatButtonStep::*;
        let thread = (1 << 40) + 1;
        for (button, applied) in [(ButtonAction::Reply, Reply), (ButtonAction::MarkRead, Read), (ButtonAction::Mute, Mute)] {
            assert_eq!(chat_button_step(button, 7, false, false, false), Ignore);
            assert_eq!(chat_button_step(button, thread, false, true, false), Reopen);
            assert_eq!(chat_button_step(button, thread, true, true, true), applied);
            let missed = if button == ButtonAction::Reply { Unsent } else { Ignore };
            assert_eq!(chat_button_step(button, thread, false, true, true), missed);
            assert_eq!(chat_button_step(button, thread, true, false, true), missed);
        }
        assert_eq!(chat_button_step(ButtonAction::Nothing, thread, false, false, false), Ignore);
    }

    #[test]
    fn no_recovery_into_another_account_store_or_a_missing_thread() {
        let mut device = Device::new([]);
        device.turn(|core| {
            chats::chats_end(core);
            hold(core, "phone", (1 << 40) + 17, "private");
            assert_eq!(core.notices.replies.len(), 1);
            crate::running::signed_in(core, "another");
            assert!(core.notices.replies.is_empty());
            hold(core, "phone", (1 << 40) + 17, "private");
            hold(core, "elsewhere", (1 << 40) + 19, "private");
            let old = br#"{"threads":[{"id":1099511627795,"a":"@river","rows":[]}]}"#;
            chats::chats_begin(core, None, None, 1 << 40, Some(old), None, false).unwrap();
            assert_eq!(core.notices.replies.len(), 2);
            recover(core, "phone");
            assert!(core.notices.replies.is_empty());
            assert_eq!(core.chats.list_texts().count(), 1);
            assert!(core.chats.list_texts().next().unwrap().3.is_none());
        });
    }

    #[test]
    fn one_local_draft_without_delivery_or_replacing_other_words() {
        let mut device = Device::new([]);
        device.turn(|core| {
            chats::chats_begin(core, None, None, 1 << 40, None, None, false).unwrap();
            let thread = chats::chat_with(core, "@river");
            hold(core, "phone", thread, "  first  ");
            let draft = |core: &Core| core.chats.list_texts().next().unwrap().3.unwrap().to_owned();
            assert_eq!(draft(core), "first");
            assert!(chats::chat_rows(core, thread, 0).is_empty());
            hold(core, "phone", thread, "second");
            recover(core, "phone");
            assert_eq!(draft(core), "first");
            let rows = chats::chat_rows(core, thread, 0);
            assert_eq!(rows.len(), 1);
            assert_eq!(rows[0].body, "second");
            assert_eq!(rows[0].state, chats::ChatState::Failed);
            assert!(core.notices.replies.is_empty());
        });
    }
}
