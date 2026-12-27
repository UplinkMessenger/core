//! A single history over several services. Its ids keep the original network and chat
//! so replies and edits still go there after the writer switches to another service.
use crate::list::people::{Way, way};
use crate::{calls, names, wire};

const SEP: char = '\u{1e}';

names! {
    pub enum MergedCaption { None, Send, Refuse }
    pub enum MergedAction { Load, Older, Read, Archive, Unarchive, Pin, Unpin, Delete }
}

wire! {
    pub struct MergedAddress {
        pub network: Option<String>,
        pub chat: String,
        pub via: String,
        pub card: bool,
    }
    pub struct MergedKey {
        pub address: String,
        pub id: String,
    }
    pub struct MergedSource {
        pub address: String,
        pub friend: bool,
        pub messages: Vec<MergedLine>,
    }
    pub struct MergedLine {
        pub at: i64,
        pub id: String,
        pub local: Option<String>,
        pub reply: Option<String>,
        pub via: Option<String>,
    }
    pub struct MergedEntry {
        pub source: u32,
        pub index: u32,
        pub id: String,
        pub local: Option<String>,
        pub reply: Option<String>,
        pub via: String,
    }
    pub struct MergedText {
        pub id: String,
        pub via: Option<String>,
        pub state: String,
    }
    pub struct MergedMember {
        pub phone: bool,
        pub unread: bool,
        pub pinned: bool,
        pub archived: bool,
    }
    /// Differences against the phone conversation held by the list. No message contents cross the boundary.
    pub struct MergedPhone {
        pub people: u32,
        pub group: bool,
        pub linked: bool,
        pub previous: bool,
        pub date_changed: bool,
        pub words_changed: bool,
        pub unread_changed: bool,
        pub archive_changed: bool,
    }
    pub struct MergedPhones {
        pub keep: Vec<u32>,
        pub changed: bool,
    }
    pub struct MergedPresence {
        pub online: bool,
        pub seen: Option<i64>,
    }
}

calls! {
    now {
        /// Groups sometimes have only one writer. They never replace that writer's private conversation.
        pub fn merged_private(people: u32, group: bool) -> bool {
            people == 1 && !group
        }
        pub fn merged_phones(rows: Vec<MergedPhone>) -> MergedPhones {
            let mut keep = Vec::new();
            let mut changed = false;
            for (i, row) in rows.into_iter().enumerate() {
                if !merged_private(row.people, row.group) { continue; }
                keep.push(i as u32);
                changed |= row.linked && (!row.previous || row.date_changed || row.words_changed || row.unread_changed || row.archive_changed);
            }
            MergedPhones { keep, changed }
        }
        /// A file card has already been delivered. A failure here must never trigger another upload.
        pub fn merged_caption(caption: &str, sender: Option<&str>, recipient: Option<&str>, now_sender: Option<&str>, now_recipient: Option<&str>) -> MergedCaption {
            if crate::text::units::trim(caption).is_empty() {
                MergedCaption::None
            } else if crate::shared_files::screen::files_same_target(sender, recipient, now_sender, now_recipient) {
                MergedCaption::Send
            } else {
                MergedCaption::Refuse
            }
        }
        pub fn merged_address(address: &str, friend: bool) -> Option<MergedAddress> {
            let (network, chat, via, card) = match way(address, friend)? {
                Way::Uplink { to, or_text } => (None, to, "uplink", !or_text),
                Way::Text(to) => (None, to, "sms", false),
                Way::App("" | "linked", _) => return None,
                Way::App(network, to) => (Some(network.to_owned()), to, network, false),
            };
            Some(MergedAddress { network, chat: chat.into(), via: via.into(), card })
        }
        pub fn merged_key(id: &str) -> Option<MergedKey> {
            let (address, id) = id.split_once(SEP)?;
            Some(MergedKey { address: address.into(), id: id.into() })
        }
        /// Stable among messages with identical timestamps, including multiple chats of one service.
        pub fn merged_history(sources: Vec<MergedSource>) -> Vec<MergedEntry> {
            let mut all = vec![];
            for (source, s) in sources.into_iter().enumerate() {
                let Some(place) = merged_address(&s.address, s.friend) else { continue };
                let key = |id: String| format!("{}{SEP}{id}", s.address);
                for (index, m) in s.messages.into_iter().enumerate() {
                    let via = m.via.filter(|_| place.network.is_none()).unwrap_or_else(|| place.via.clone());
                    let entry = MergedEntry {
                        source: source as u32,
                        index: index as u32,
                        id: key(m.id),
                        local: m.local.map(key),
                        reply: m.reply.map(key),
                        via,
                    };
                    all.push((m.at, entry));
                }
            }
            all.sort_by_key(|it| it.0);
            all.into_iter().map(|it| it.1).collect()
        }
        pub fn merged_text(address: &str, kind: &str, id: i64, via: Option<&str>, state: &str) -> MergedText {
            let via = if kind == "net" || via == Some("net") || address.starts_with("text:@") {
                Some("uplink".into())
            } else {
                matches!(kind, "sms" | "mms" | "rcs").then(|| "sms".into())
            };
            let state = match state {
                "failed" => "failed",
                "sending" | "pending" | "queued" | "waiting" => "sending",
                _ => "sent",
            };
            MergedText { id: format!("{kind}{id}"), via, state: state.into() }
        }
        /// A phone conversation has no earlier page and needs no writes for flags it already has.
        pub fn merged_apply(action: MergedAction, members: Vec<MergedMember>) -> Vec<u32> {
            use MergedAction::*;
            members
                .into_iter()
                .enumerate()
                .filter(|(_, m)| match action {
                    Load | Delete => true,
                    Older => !m.phone,
                    Read => m.unread,
                    Archive | Unarchive => !m.phone || m.archived != (action == Archive),
                    Pin | Unpin => !m.phone || m.pinned != (action == Pin),
                })
                .map(|(i, _)| i as u32)
                .collect()
        }
        pub fn merged_active(all: Vec<MergedPresence>) -> Option<u32> {
            let mut best = None;
            for (i, p) in all.iter().enumerate() {
                if p.online {
                    return Some(i as u32);
                }
                if best.is_none_or(|n: usize| p.seen > all[n].seen) {
                    best = Some(i);
                }
            }
            best.map(|i| i as u32)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn source_and_order_do_not_depend_on_the_current_writer() {
        let line = |id: &str, at| MergedLine { at, id: id.into(), local: Some("a".into()), reply: Some("r".into()), via: None };
        let all = merged_history(vec![
            MergedSource { address: "discord:guild:1".into(), friend: false, messages: vec![line("a\u{1e}b", 5), line("b", 5)] },
            MergedSource { address: "text:@amy".into(), friend: false, messages: vec![line("sms7", 1), line("sms9", 5)] },
        ]);
        assert_eq!(all.iter().map(|e| (e.source, e.index)).collect::<Vec<_>>(), [(1, 0), (0, 0), (0, 1), (1, 1)]);
        assert_eq!(all[0].via, "uplink");
        assert_eq!(merged_key(&all[1].id), Some(MergedKey { address: "discord:guild:1".into(), id: "a\u{1e}b".into() }));
        assert_eq!(all[1].reply.as_deref(), Some("discord:guild:1\u{1e}r"));
        assert!(merged_address("linked:id", false).is_none());
    }
    #[test]
    fn phone_delivery_states_keep_their_original_source() {
        for (to, kind, state, via, shown) in [
            ("text:@amy", "sms", "waiting", "uplink", "sending"),
            ("text:123", "rcs", "failed", "sms", "failed"),
            ("text:456", "net", "read", "uplink", "sent"),
        ] {
            assert_eq!(merged_text(to, kind, 7, None, state), MergedText { id: format!("{kind}7"), via: Some(via.into()), state: shown.into() });
        }
    }

    #[test]
    fn phone_and_caption_decisions_from_the_dart_list() {
        // noteTexts, in bit order below. An accepted row either redraws (r) or is just kept (k).
        let actual: String = (0..256)
            .map(|i| {
                let bit = |n: u32| i & (1_i32 << n) != 0;
                let decision = merged_phones(vec![MergedPhone {
                    people: if bit(0) { 1 } else { 2 },
                    group: bit(1),
                    linked: bit(2),
                    previous: bit(3),
                    date_changed: bit(4),
                    words_changed: bit(5),
                    unread_changed: bit(6),
                    archive_changed: bit(7),
                }]);
                if decision.changed {
                    'r'
                } else if decision.keep.is_empty() {
                    '-'
                } else {
                    'k'
                }
            })
            .collect();
        assert_eq!(
            actual,
            concat!(
                "-k---r---k---k---k---r---k---r---k---r---k---r---k---r---k---r--",
                "-k---r---k---r---k---r---k---r---k---r---k---r---k---r---k---r--",
                "-k---r---k---r---k---r---k---r---k---r---k---r---k---r---k---r--",
                "-k---r---k---r---k---r---k---r---k---r---k---r---k---r---k---r--",
            )
        );
        // sendFiles after the card. A nonempty caption is sent (s) or refused (r).
        let mut actual = String::new();
        for text in ["", " ", "\u{feff}", " hi "] {
            let (s, r, b) = (Some("s"), Some("r"), Some("b"));
            for (sender, recipient) in [(None, None), (s, r), (s, None), (None, r), (s, b), (b, r)] {
                actual.push(match merged_caption(text, s, r, sender, recipient) {
                    MergedCaption::None => '-',
                    MergedCaption::Send => 's',
                    MergedCaption::Refuse => 'r',
                });
            }
        }
        assert_eq!(actual, "------------------rsrrrr");
    }
}
