//! What goes into a draft before a receipt is spent, and where to draw each message.
use super::{file, message, polls, room::say};
use crate::json::{Json, Map};
use crate::text::units;
use crate::{calls, wire};
use std::collections::HashMap;

wire! {
    pub struct SpaceDraftRequest<'a> {
        pub text: &'a str, pub files: u32, pub sticker: bool, pub voice: bool, pub cards: bool,
        pub poll: bool, pub shown: bool, pub writable: bool, pub agent: bool,
    }
    pub struct SpaceActionInput {
        pub react: bool, pub own: bool, pub out: bool, pub here: bool, pub editable: bool,
        pub writable: bool, pub local: bool, pub delegated: bool, pub manages: bool,
    }
    pub struct SpaceDraftInput<'a> {
        pub id: &'a str, pub at: Option<i64>, pub name: Option<&'a str>, pub files: Vec<&'a str>,
        pub sticker: Option<&'a str>, pub shape: Option<&'a str>, pub mentions: Option<&'a str>,
        pub poll: Option<&'a str>, pub note: Option<&'a str>, pub reply: Option<&'a str>, pub thread: Option<&'a str>,
        pub cards: Option<&'a str>, pub agent: Option<&'a str>, pub proof: Option<&'a str>,
    }
    pub struct SpaceAttachment { pub name: String, pub mime: String }
    pub struct SpaceOutgoing { pub id: String, pub voice: bool, pub text: String }
    pub struct SpaceUploads { pub pending: Vec<u32>, pub thumbnail: u32, pub send: bool }
    pub struct SpaceDraftParts {
        pub words: String, pub more: bool, pub files: u32, pub voice: bool, pub cards: bool, pub shown: bool,
    }
    pub struct SpacePosition {
        pub at: i64, pub thread: Option<String>, pub gathering: bool,
    }
    pub struct SpaceReplies { pub root: String, pub rows: Vec<u32> }
    pub struct SpacePollWindow { pub count: u32, pub since: Option<i64>, pub until: Option<i64> }
    pub struct SpaceLayout {
        pub main: Vec<u32>, pub threads: Vec<SpaceReplies>, pub gatherings: Vec<u32>, pub newest: Option<i64>,
    }
    pub struct SpaceActions { pub tip: bool, pub edit: bool, pub delete: bool }
}

fn field(draft: &mut Map, key: &str, raw: Option<&str>) -> Option<()> {
    if let Some(raw) = raw { draft.set(key, Json::read(raw)?); }
    Some(())
}

calls! {
    now {
        pub fn space_message_time(now: i64, last: i64) -> i64 { say::next_time(now, last) }
        pub fn space_message_id() -> String { say::message_id() }

        pub fn space_file_picks(writable: bool, paths: Vec<&str>, separator: &str) -> Vec<SpaceAttachment> {
            if !writable { return vec![]; }
            paths.into_iter().take(message::FILES_MOST).map(|path| {
                let part = path.rsplit(separator).next().unwrap_or_default();
                let mut name = file::clean_name(part.rsplit('/').next().unwrap_or_default());
                if name.is_empty() { name = "File".into(); }
                SpaceAttachment { mime: file::mime_of(&name).into(), name }
            }).collect()
        }
        pub fn space_outgoing(count: u32, voice: bool, text: &str) -> Option<SpaceOutgoing> {
            (count > 0).then(|| SpaceOutgoing { id: say::message_id(), voice: voice && count == 1, text: units::trim(text).into() })
        }
        pub fn space_uploads(active: bool, uploaded: Vec<bool>) -> SpaceUploads {
            let thumbnail = file::THUMB_MOST.min(24 * 1024 / uploaded.len().max(1)) as u32;
            let pending: Vec<_> = uploaded.iter().enumerate().filter(|(_, up)| !**up).map(|(i, _)| i as u32).collect();
            let send = active && !uploaded.is_empty() && pending.is_empty();
            SpaceUploads { pending, thumbnail, send }
        }

        /// Decide before asking for the proof or encoding anything a sticker or an attachment displaces.
        pub fn space_draft_parts(request: SpaceDraftRequest) -> Option<SpaceDraftParts> {
            let SpaceDraftRequest { text, files, sticker, voice, cards, poll, shown, writable, agent } = request;
            let words = units::trim(text);
            let alone = files == 0 && !sticker;
            let more = !alone || poll || cards;
            if words.is_empty() && !more || !writable && !agent { return None; }
            Some(SpaceDraftParts {
                words: words.into(), more, files: if sticker { 0 } else { files.min(message::FILES_MOST as u32) },
                voice: voice && !sticker && files == 1, cards: alone && cards, shown: poll && shown,
            })
        }

        /// The draft is also what room_may_say checks when the circle charges per post.
        pub fn space_draft(parts: SpaceDraftParts, input: SpaceDraftInput) -> Option<String> {
            let mut draft = Map::default();
            draft.set("id", input.id);
            draft.set("x", parts.words.as_str());
            if let Some(at) = input.at { draft.set("at", at); }
            field(&mut draft, "n", input.name)?;
            if parts.more { draft.set("w", parts.words); }
            let mut files = Vec::new();
            for raw in input.files.into_iter().take(parts.files as usize) {
                let mut file = Json::read(raw)?.into_map();
                file.remove("u");
                file.remove("at");
                files.push(Json::Map(file));
            }
            if !files.is_empty() { draft.set("a", files); }
            if let Some(sticker) = input.sticker { draft.set("st", sticker); }
            if parts.voice {
                draft.set("vo", 1);
                field(&mut draft, "wf", input.shape)?;
            }
            field(&mut draft, "mn", input.mentions)?;
            field(&mut draft, "pl", input.poll)?;
            if parts.shown { draft.set("pw", 1); }
            if !parts.more { field(&mut draft, "pn", input.note)?; }
            field(&mut draft, "rp", input.reply)?;
            if let Some(thread) = input.thread { draft.set("th", thread); }
            if parts.cards { field(&mut draft, "em", input.cards)?; }
            field(&mut draft, "ag", input.agent)?;
            if let Some(proof) = input.proof { draft.set("im", proof); }
            Some(Json::Map(draft).to_string())
        }

        pub fn space_paid_draft(draft: &str, paid: &str) -> Option<String> {
            let mut draft = Json::read(draft)?;
            let Json::Map(receipt) = Json::read(paid)? else { return None };
            if !receipt.0.is_empty() { draft = draft.and("pr", Some(Json::Map(receipt))); }
            Some(draft.to_string())
        }

        pub fn space_poll_question(question: &str, answers: u32, attending: bool, comment: bool, gathering: bool) -> Option<String> {
            let text = units::trim(question);
            if text.is_empty() || (answers as usize) < polls::LEAST || attending && (!comment || !gathering) { return None; }
            Some(units::start(text, polls::QUESTION_MOST))
        }

        /// Keep even replies to roots outside the window. Newest includes all replies, main excludes them.
        pub fn space_layout(lines: Vec<SpacePosition>) -> SpaceLayout {
            let mut seen: HashMap<String, usize> = HashMap::new();
            let mut view = SpaceLayout { main: vec![], threads: vec![], gatherings: vec![], newest: None };
            for (i, it) in lines.into_iter().enumerate() {
                view.newest = Some(it.at.max(view.newest.unwrap_or(it.at)));
                let i = i as u32;
                if let Some(root) = it.thread {
                    let index = *seen.entry(root.clone()).or_insert_with(|| {
                        view.threads.push(SpaceReplies { root, rows: vec![] });
                        view.threads.len() - 1
                    });
                    view.threads[index].rows.push(i);
                } else {
                    view.main.push(i);
                    if it.gathering { view.gatherings.push(i); }
                }
            }
            view.gatherings.reverse();
            view
        }

        /// The oldest included poll expires first. A backwards clock can restore the first excluded one.
        pub fn space_recent_polls(now: i64, newest_first: Vec<i64>) -> SpacePollWindow {
            let count = newest_first.iter().take_while(|at| **at > now.saturating_sub(polls::WAIT_MOST)).count();
            let expires = |at: &i64| at.checked_add(polls::WAIT_MOST);
            let until = newest_first[..count].last().and_then(expires);
            let since = newest_first.get(count).and_then(expires);
            SpacePollWindow { count:count as u32, since, until }
        }
        pub fn space_actions(input: SpaceActionInput) -> SpaceActions {
            let SpaceActionInput { react, own, out, here, editable, writable, local, delegated, manages } = input;
            SpaceActions { tip: react && !own && !out && here, edit: editable && own && writable, delete: local || delegated || manages }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gatherings_age_out_even_without_a_new_message() {
        let tape = Json::read(include_str!("../../vectors/space_windows_v1.json")).unwrap();
        let times = || tape.get("gatherings").unwrap().list().unwrap().iter().map(|v| v.int().unwrap()).collect();
        let age = tape.get("age_ms").unwrap().int().unwrap();
        let all = space_recent_polls(age+19,times());
        assert_eq!(all.count,3);
        assert_eq!(all.until,Some(age+20));
        let next = space_recent_polls(age+20,times());
        assert_eq!(next,SpacePollWindow{count:2,since:Some(age+20),until:Some(age+30)});
        assert_eq!(space_recent_polls(age+42,times()).count,0);
    }

    fn request(text: &str) -> SpaceDraftRequest<'_> {
        SpaceDraftRequest { text, files:0, sticker:false, voice:false, cards:false, poll:false, shown:false, writable:true, agent:false }
    }

    #[test]
    fn questions_and_replies_from_the_previous_host() {
        let tape = Json::read(include_str!("../../vectors/space_room_policy_v1.json")).unwrap();
        let sent = tape.get("sent").unwrap().list().unwrap();
        assert_eq!(space_draft_parts(request("  ")).is_some(), sent[0].bool().unwrap());
        for (i, (q, answers, attending)) in [("  ", 2, false), ("Drink?", 1, false), ("Drink?", 2, true), ("  Drink?  ", 2, false)].into_iter().enumerate() {
            assert_eq!(space_poll_question(q, answers, attending, true, false).is_some(), sent[i + 5].bool().unwrap());
        }
        for entry in tape.get("uploads").unwrap().list().unwrap() {
            let row = entry.list().unwrap();
            let count = row[0].int().unwrap() as usize;
            let picks = space_file_picks(true, vec!["a/file"; count], "/");
            let item = space_outgoing(picks.len() as u32, true, "  Photo  ").unwrap();
            assert_eq!(row[1].str(), Some(item.text.as_str()));
            assert_eq!(row[2].bool(), Some(item.voice));
            let plan = space_uploads(true, vec![false; picks.len()]);
            assert!(!plan.send);
            let attempts = vec![i64::from(plan.thumbnail); 2 * plan.pending.len()];
            assert_eq!(row[4], Json::from(attempts));
            assert_eq!(row[5].int(), Some(plan.pending.len() as i64));
            assert!(!space_uploads(false, vec![true; picks.len()]).send);
            assert!(space_uploads(true, vec![true; picks.len()]).send);
        }
        let lines = tape.get("lines").unwrap().list().unwrap();
        let view = space_layout(lines.iter().enumerate().map(|(i, line)| SpacePosition {
            at: i as i64, thread: line.list().unwrap()[1].str().map(str::to_owned), gathering: false,
        }).collect());
        let texts = |rows: &[u32]| rows.iter().map(|i| lines[*i as usize].list().unwrap()[0].clone()).collect::<Vec<_>>();
        assert_eq!(texts(&view.main), tape.get("timeline").unwrap().list().unwrap());
        assert_eq!(texts(&view.threads[0].rows), tape.get("replies").unwrap().list().unwrap());
    }

    #[test]
    fn drafts_and_postage() {
        let input = SpaceDraftInput {
            id:"m", files:vec![r#"{"u":"one","at":42,"name":"hello"}"#], shape:Some(r#""loud""#), cards:Some("[1]"),
            note:Some(r#"{"p":"a"}"#), at:None,name:None,sticker:None,mentions:None,poll:None,reply:None,thread:None,agent:None,proof:None,
        };
        let parts = space_draft_parts(SpaceDraftRequest { files:1,voice:true,cards:true,..request("  hi ") }).unwrap();
        let draft = space_draft(parts, input).unwrap();
        assert_eq!(draft, r#"{"id":"m","x":"hi","w":"hi","a":[{"name":"hello"}],"vo":1,"wf":"loud"}"#);
        assert_eq!(space_paid_draft(&draft, "{}"), Some(draft.clone()));
        assert!(space_paid_draft(&draft, r#"{"paid":1}"#).unwrap().ends_with(r#","pr":{"paid":1}}"#));
        assert!(space_draft_parts(SpaceDraftRequest { files:1,voice:true,cards:true,writable:false,..request("hi") }).is_none());
        assert_eq!(space_message_time(400, 1399), 1400);
        assert_eq!(space_message_time(400, 1400), 400);
        assert_eq!(space_poll_question("  Cafe  ", 2, true, true, true).as_deref(), Some("Cafe"));
        assert_eq!(space_poll_question("  Cafe  ", 2, true, false, true), None);
    }

    #[test]
    fn excluded_parts_are_known_before_encoding() {
        let sticker = space_draft_parts(SpaceDraftRequest { files:1,sticker:true,voice:true,cards:true,..request("") }).unwrap();
        assert!(sticker.more && !sticker.cards && !sticker.voice);
        assert_eq!(sticker.files, 0);
        let files = space_draft_parts(SpaceDraftRequest { files:12,voice:true,cards:true,..request("") }).unwrap();
        assert_eq!(files.files, 10);
        assert!(!files.cards && !files.voice);
        let cards = SpaceDraftRequest { cards:true,writable:false,..request("") };
        assert!(space_draft_parts(cards.clone()).is_none());
        assert!(space_draft_parts(SpaceDraftRequest { agent:true,..cards }).unwrap().cards);
    }
}
