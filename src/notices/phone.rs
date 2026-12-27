//! Decisions a phone also needs when no page of the app is running.
use super::NoticeLine;
use crate::json::Json;
use crate::strangers::{hushes_text, sign_in_code};
use crate::time::MINUTE;
use crate::{calls, names, wire};

names! {
    pub enum NoticeTone { Message, Activity, Problem }
    pub enum TextNotice { Ignore, Open, Clear, Held, Bubble, Show }
    pub enum PeekAction { Reset, Wait, Settle, Fetch }
}

wire! {
    pub struct TextAlert<'a> {
        pub thread: i64,
        pub open: bool,
        pub muted: bool,
        pub bubble: bool,
        pub latest: Option<&'a str>,
        pub hush: &'a str,
        pub senders: Vec<&'a str>,
        pub stranger: bool,
    }
    pub struct RecentCode {
        pub code: String,
        pub at: i64,
    }
}

calls! {
    now {
        pub fn inbox_tone(key: &str) -> NoticeTone {
            match key.split(':').next() {
                Some("space" | "circle" | "snooze") => NoticeTone::Activity,
                Some("account") => NoticeTone::Problem,
                _ => NoticeTone::Message,
            }
        }

        /// The preview setting and state of this process. A widget may outlive the process.
        pub fn notice_preview(enabled: bool, lock: &str, unlocked: bool, widget: bool, now: i64) -> bool {
            enabled && match lock {
                "" => true,
                "open" => unlocked,
                _ => !widget && lock.parse::<i64>().is_ok_and(|until|now<until),
            }
        }

        /// An open bubble needs an updated notification even when there is nothing for the shade.
        pub fn text_notice(alert: TextAlert) -> TextNotice {
            let TextAlert { thread, open, muted, bubble, latest, hush, senders, stranger } = alert;
            if thread == -1 { return TextNotice::Ignore; }
            if muted { return TextNotice::Held; }
            if open { return TextNotice::Open; }
            let Some(text) = latest else {return TextNotice::Clear};
            if bubble {return TextNotice::Bubble;}
            let group = senders.len()>1;
            if hushes_text(hush,thread,senders,group,stranger,text) { TextNotice::Held } else { TextNotice::Show }
        }

        pub fn quiet_text(plugin: bool, hours: bool, everyone: bool, stranger: bool, hour: u32, words: &str) -> bool {
            plugin && hours && !(7..=21).contains(&hour) && (stranger || (everyone && !urgent(words)))
        }

        /// Newest first, once each. Only the digits and time leave this call.
        pub fn recent_codes(texts: Vec<NoticeLine>, now: i64) -> Vec<RecentCode> {
            let mut texts = texts;
            texts.sort_by_key(|it|std::cmp::Reverse(it.at));
            let mut out: Vec<RecentCode> = Vec::new();
            for it in texts {
                if now.saturating_sub(it.at) >= 10*MINUTE || it.at > now.saturating_add(MINUTE) {continue;}
                if let Some(code) = sign_in_code(&it.body) && !out.iter().any(|seen|seen.code==code) {
                    out.push(RecentCode {code,at:it.at});
                    if out.len()==3 {break;}
                }
            }
            out
        }

        /// A hidden preview still has the date of the newest message.
        pub fn phone_lines(body: &str, lines: Vec<NoticeLine>, previews: bool, now: i64) -> Vec<NoticeLine> {
            if !previews {return vec![NoticeLine {body:String::new(),at:lines.last().map_or(now,|it|it.at)}];}
            if lines.is_empty() {return vec![NoticeLine {body:body.into(),at:now}];}
            lines[lines.len().saturating_sub(8)..].to_vec()
        }

        pub fn peek_friends(buddies: &str) -> bool {
            let Some(Json::List(all)) = Json::read(buddies) else {return false};
            all.iter().any(|it|matches!(it.get("s").and_then(Json::str),Some("yes"|"asked"|"invited")))
        }

        pub fn peek_action(held: i32, told: i32, here: bool, running: bool) -> PeekAction {
            if held==0 {PeekAction::Reset}
            else if here && running { PeekAction::Settle }
            else if held<=told || here {PeekAction::Wait}
            else {PeekAction::Fetch}
        }
        pub fn peek_done(elapsed: i64, since: i64, least: i64, most: i64, quiet: i64) -> bool {
            elapsed>=most || (elapsed>=least && since>=quiet)
        }
    }
}

fn urgent(words: &str) -> bool {
    let words = words.to_ascii_lowercase();
    ["urgent", "emergency", "asap", "911", "call me", "hospital", "help"].iter().any(|word| {
        words.match_indices(word).any(|(at, what)| {
            let letters = |at| words.as_bytes().get(at).is_some_and(u8::is_ascii_alphabetic);
            !letters(at.wrapping_sub(1)) && !letters(at + what.len())
        })
    })
}
