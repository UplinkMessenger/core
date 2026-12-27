//! One press on Send. A page holds the draft while the transport works. Each step is tied to the same destination,
//! and only an untouched composer takes a draft back.
use super::going::{self, Asks, Chat, GiveBack, Going, NoWay, Sender, What};
use super::rows::ChatKind;
use super::screen::{ChatFact, ChatFacts, view};
use super::words::{BubbleEffect, answer_text, sent_with};
use crate::text::format::Named;
use crate::text::units;
use crate::{calls, names, wire};

names! {
    pub enum ClearDraft { Now, OnAcceptance, Never }
}

wire! {
    /// Everything that identifies the place where the draft was begun. An epoch changes on signing out and back in.
    pub struct DraftPlace {
        pub network: String,
        pub account: String,
        pub epoch: i64,
        pub chat: String,
        pub target: Option<String>,
        pub destination: Option<String>,
    }
    pub struct DraftPlan {
        pub going: Going,
        pub clear: ClearDraft,
        pub pending: bool,
        pub track_files: bool,
        pub body: String,
        /// Names that need confirmation before sending.
        pub groups: Vec<String>,
    }
    /// The batch and composer at the end of the attempt.
    pub struct DraftOutcome {
        pub clear: ClearDraft,
        pub why: Option<NoWay>,
        pub files: u32,
        pub accepted: u32,
        pub same_place: bool,
        pub untouched: bool,
        pub linked: bool,
    }
    pub struct DraftReturn {
        pub back: GiveBack,
        /// Drop these many files from the front of the original batch.
        pub drop_files: u32,
        pub clear: bool,
    }
}

calls! {
    now {
        /// Check again before each file, and after a wait for confirmation.
        pub fn draft_same(bound: DraftPlace, current: DraftPlace) -> bool {
            bound == current
        }
        /// Which way the words and files go, and when the box is ready for the next message.
        pub fn draft_send(
            chat: ChatFacts,
            from: Sender,
            text: &str,
            quote: Option<&str>,
            effect: Option<BubbleEffect>,
            named: Vec<Named>,
        ) -> DraftPlan {
            prepare(chat, from, text, quote, effect, named)
        }
        /// A failed send gives back just what did not go, and never writes over a new draft.
        pub fn draft_return(outcome: DraftOutcome, written: &str, left: &str) -> DraftReturn {
            let DraftOutcome { clear, why, files, accepted, same_place, untouched, linked } = outcome;
            let delivered = why.is_none() || why == Some(NoWay::CaptionLeft);
            let drop_files = if delivered || !same_place { files } else { accepted.min(files) };
            let clear_after = clear == ClearDraft::OnAcceptance && why.is_none() && same_place && untouched;
            let back = match why {
                Some(_) if clear == ClearDraft::Now && linked => {
                    if same_place && untouched && left.is_empty() {
                        if delivered { GiveBack::Words } else { GiveBack::All }
                    } else if written.is_empty() {
                        GiveBack::Nothing
                    } else {
                        GiveBack::Offer
                    }
                }
                Some(reason) if clear == ClearDraft::Now => going::give_back(written, reason, left, same_place, !untouched),
                Some(_)
                    if clear == ClearDraft::OnAcceptance
                        && !same_place
                        && !units::trim(written).is_empty()
                        && units::trim(left) != units::trim(written) =>
                {
                    GiveBack::Offer
                }
                _ => GiveBack::Nothing,
            };
            DraftReturn { back, drop_files, clear: clear_after }
        }

        /// A local draft stays separate from edits. A copy from another device needs an explicit press.
        pub fn draft_can_load(enabled: bool, same: bool, editing: bool, empty: bool, still_there: bool) -> bool {
            enabled && same && !editing && empty && still_there
        }
    }
}

pub(crate) fn with_effect(mut body: String, effect: Option<BubbleEffect>) -> String {
    match effect {
        Some(BubbleEffect::Loud) => body.push_str(" (sent with Loud effect)"),
        Some(BubbleEffect::Slam) => body.push_str(" (sent with Slam effect)"),
        _ => {}
    }
    body
}

fn prepare(chat: ChatFacts, from: Sender, text: &str, quote: Option<&str>, effect: Option<BubbleEffect>, named: Vec<Named>) -> DraftPlan {
    use ChatFact::*;
    let has = |fact| chat.facts.contains(&fact);
    let view = view(&chat);
    let files = chat.files > 0;
    let words = units::trim(text);
    let linked = matches!(view.kind, ChatKind::Network | ChatKind::Thread);
    let space = view.kind == ChatKind::Space;
    let google = has(Google);
    let mut groups = Vec::new();
    let body = if linked {
        let units: Vec<_> = if named.is_empty() { Vec::new() } else { text.encode_utf16().collect() };
        for name in named.iter().filter(|it| it.id.starts_with("role:")) {
            let Some(part) = units.get(name.start as usize..).and_then(|s| s.get(..name.length as usize)) else { continue };
            let group = String::from_utf16_lossy(part);
            if !group.is_empty() && !groups.contains(&group) {
                groups.push(group);
            }
        }
        if has(Workspace) && files { words.into() } else { text.into() }
    } else if space || words.is_empty() {
        if space { text.into() } else { String::new() }
    } else {
        let body = quote.map_or_else(|| words.to_owned(), |reply| answer_text(sent_with(reply).text, words));
        with_effect(body, effect)
    };
    let target = has(Replying) || view.kind == ChatKind::Thread || has(InThread);
    let track_files = linked && (has(AccountHelper) || has(Workspace) || target);
    let addresses: Vec<_> = chat.to.iter().map(String::as_str).collect();
    let writable = view.closed.is_none();
    let route = if linked {
        let thread = view.kind == ChatKind::Thread || has(InThread);
        let allowed = has(Files) && (!thread || has(ThreadFiles)) && (!has(Replying) || has(Workspace));
        Chat::Network { blocked: has(Blocked), writable, files: allowed }
    } else if space {
        Chat::Space { blocked: has(Blocked), writable, files: has(Files), waiting: view.waiting }
    } else if google {
        Chat::GoogleGroup { known: writable }
    } else if has(Group) {
        Chat::FriendGroup { closed: !writable }
    } else {
        Chat::People { to: &addresses, friend: has(Friend) }
    };
    let refused = |why| Going { step: None, why: Some(why), or_text: false, caption: false, old: false };
    let going = if chat.files > view.most_files {
        refused(NoWay::TooManyFiles)
    } else if !linked && !space && !writable {
        refused(if has(Blocked) { NoWay::Blocked } else { NoWay::Closed })
    } else {
        going::way(Asks::Written, route, What { words: !words.is_empty(), files }, from)
    };
    let clear = if going.why.is_some() {
        ClearDraft::Never
    } else if google || space && files {
        ClearDraft::OnAcceptance
    } else {
        ClearDraft::Now
    };
    let pending = !linked && !space && clear == ClearDraft::Now;
    DraftPlan { going, clear, pending, track_files, body, groups }
}

#[cfg(test)]
mod tests {
    use super::super::going::SendStep;
    use super::*;

    #[test]
    fn a_batch_only_gives_back_what_is_left() {
        let finish = |same, untouched, why| {
            draft_return(
                DraftOutcome { clear: ClearDraft::Now, why: Some(why), files: 5, accepted: 2, same_place: same, untouched, linked: true },
                "draft",
                "",
            )
        };
        assert_eq!(finish(true, true, NoWay::Refused), DraftReturn { back: GiveBack::All, drop_files: 2, clear: false });
        assert_eq!(finish(false, true, NoWay::Refused), DraftReturn { back: GiveBack::Offer, drop_files: 5, clear: false });
        assert_eq!(finish(true, false, NoWay::Refused).back, GiveBack::Offer);
        assert_eq!(finish(true, true, NoWay::CaptionLeft), DraftReturn { back: GiveBack::Words, drop_files: 5, clear: false });
    }

    #[test]
    fn words_and_files_of_each_kind() {
        use ChatFact::*;
        let plan = |kind, facts, files| {
            draft_send(
                ChatFacts { kind, to: vec!["@ann".into()], facts, files },
                Sender::Own,
                " hello ",
                Some("Hi"),
                Some(BubbleEffect::Slam),
                vec![],
            )
        };
        let first = plan(ChatKind::Friend, vec![Friend], 1);
        assert_eq!(first.body, "> Hi\nhello (sent with Slam effect)");
        assert_eq!(first.going.step, Some(SendStep::Files));
        assert!(first.pending);
        assert_eq!(plan(ChatKind::Texts, vec![Google], 1).clear, ClearDraft::OnAcceptance);
        assert_eq!(plan(ChatKind::Space, vec![Waiting], 0).going.why, Some(NoWay::SlowMode));
        assert_eq!(plan(ChatKind::Space, vec![Files], 1).clear, ClearDraft::OnAcceptance);
        assert_eq!(plan(ChatKind::Network, vec![Blocked], 0).going.why, Some(NoWay::Blocked));
        assert_eq!(plan(ChatKind::Network, vec![Replying, Files], 1).going.why, Some(NoWay::NoFiles));
        let network = plan(ChatKind::Network, vec![Replying, Files, Workspace], 2);
        assert!(network.track_files);
        assert_eq!(network.going.step, Some(SendStep::NetworkFiles));
        assert_eq!(network.body, "hello");
        assert_eq!(plan(ChatKind::Thread, vec![Files, ThreadFiles], 11).going.why, Some(NoWay::TooManyFiles));
        assert_eq!(plan(ChatKind::Friend, vec![Files], 6).going.why, Some(NoWay::TooManyFiles));
    }

    #[test]
    fn a_reply_is_bound_to_the_message_and_its_account() {
        let original = DraftPlace {
            network: "team".into(),
            account: "ann".into(),
            epoch: 3,
            chat: "room".into(),
            target: Some("source".into()),
            destination: Some("remote".into()),
        };
        assert!(draft_same(original.clone(), original.clone()));
        for current in [
            DraftPlace { account: "bob".into(), ..original.clone() },
            DraftPlace { epoch: 4, ..original.clone() },
            DraftPlace { chat: "other".into(), ..original.clone() },
            DraftPlace { target: None, ..original.clone() },
            DraftPlace { destination: Some("different".into()), ..original.clone() },
        ] {
            assert!(!draft_same(original.clone(), current));
        }
    }

    #[test]
    fn repeated_group_names_need_one_confirmation() {
        let role = |start| Named { start, length: 4, id: "role:42".into() };
        let chat = ChatFacts { kind: ChatKind::Network, to: vec![], facts: vec![ChatFact::Workspace], files: 0 };
        let plan = draft_send(chat, Sender::Own, "😀 @all @all", None, None, vec![role(3), role(8)]);
        assert_eq!(plan.groups, ["@all"]);
    }

    #[test]
    fn an_accepted_send_clears_only_the_original_draft() {
        let finished = |why, same_place, untouched| {
            draft_return(
                DraftOutcome { clear: ClearDraft::OnAcceptance, why, files: 1, accepted: 0, same_place, untouched, linked: false },
                "words",
                "words",
            )
        };
        assert!(finished(None, true, true).clear);
        assert!(!finished(None, true, false).clear);
        assert!(!finished(None, false, true).clear);
        assert!(!finished(Some(NoWay::Refused), true, true).clear);
    }
}
