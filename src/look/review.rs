//! The one-shot Review cache reset. Plan and validate everything before the
//! host moves files. Existing records keep unknown fields and their original types.
use crate::json::Json;
use crate::settings::record::settings_place;
use crate::{calls, wire};

wire! {
    pub struct DeskReviewInput {
        pub overlays: bool,
        pub legacy: bool,
    }
    pub struct DeskReviewOutput {
        pub text: String,
        pub services: Vec<String>,
        pub move_chats: bool,
    }
    pub struct DeskReviewDirectory {
        pub path: String,
        pub modified: i64,
    }
}

fn room_key(key: &str) -> bool {
    matches!(key, "circles_seen" | "circles_last_join" | "circles_joins" | "circles_system" | "voice_seen")
        || key.starts_with("hub_room_at|")
        || key.strip_prefix("hangout_").and_then(|s| s.rsplit_once('_')).is_some_and(|(name, part)| {
            !name.is_empty() && !name.contains(['\r', '\n', '\u{2028}', '\u{2029}']) && matches!(part, "m" | "r" | "v" | "about" | "pin")
        })
}

fn account_key(key: &str) -> bool {
    matches!(
        key,
        "acct_taken"
            | "desktop_initial_sync"
            | "circles"
            | "circles_was"
            | "circles_joined_at"
            | "circles_joined"
            | "circle_invites"
            | "voice_read"
            | "voice_channels"
            | "history_n"
            | "history_done"
            | "history_tries"
            | "history_last"
            | "history_note"
            | "history_empty"
            | "history_partial"
            | "since_last"
            | "since_by"
            | "since_asks"
            | "since_done"
    )
}

fn keep_pending(raw: &[u8]) -> Option<(Json, Vec<Json>)> {
    let mut old = Json::read(std::str::from_utf8(raw).ok()?)?.into_map();
    let next = old.remove("next").unwrap_or_default();
    let Json::List(threads) = old.remove("threads")? else { return None };
    let mut kept = vec![];
    for thread in threads {
        let mut thread = thread.into_map();
        let draft = match thread.get("d") {
            None | Some(Json::Null) => false,
            Some(d) => !d.str()?.is_empty(),
        };
        let Json::List(mut rows) = thread.remove("rows")? else { return None };
        if rows.iter().any(|row| row.map().is_none()) {
            return None;
        }
        rows.retain(|row| matches!(row.get_str("s"), Some("sending" | "failed")));
        if !rows.is_empty() || draft {
            thread.set("rows", rows);
            kept.push(Json::Map(thread));
        }
    }
    Some((next, kept))
}

calls! {
    now {
        pub fn desk_review_request(rooms:bool) -> String {
            (if rooms {"rooms"} else {"1"}).to_owned()
        }
        pub fn desk_review_mode(request:&str) -> Option<bool> {
            match request {"1"=>Some(false),"rooms"=>Some(true),_=>None}
        }
        pub fn desk_review_watching(age:i64) -> bool {
            (0..120_000_000).contains(&age)
        }
        pub fn desk_review_paths(profile:&str, spaces:&str) -> bool {
            profile.ends_with("/Uplink Review") && spaces.strip_suffix("/spaces").and_then(|p|p.rsplit_once('/'))
                .and_then(|(_,bundle)|bundle.strip_prefix("im.satellite.uplink.review.")).is_some_and(|id|!id.is_empty())
        }
        pub fn desk_review_backup(profile:&str,account:&str,device:&str) -> Option<String> {
            (!account.is_empty() && !device.is_empty() && profile.ends_with("/Uplink Review")).then(||format!("{profile}/before-resync-"))
        }
        /// Keep the first directory on a tie, as the file listing did.
        pub fn desk_review_latest(entries:Vec<DeskReviewDirectory>) -> Option<String> {
            entries.into_iter().rev().max_by_key(|d|d.modified).map(|d|d.path)
        }
    }
    aside {
        pub fn desk_review_memberships(text:&str,account:&str,device:&str) -> Option<String> {
            let state=Json::read(text)?;
            let prefs=state.get("prefs")?;
            if prefs.get_str("acct_address")!=Some(account) || prefs.get_str("acct_device")!=Some(device) {return Some("[]".into())}
            let circles=prefs.maybe_str("circles")?.unwrap_or_else(||"[]".into());
            Json::read(&circles)?.list()?;
            Some(circles)
        }
        pub fn desk_review_input(text:&str) -> Option<DeskReviewInput> {
            let state=Json::read(text)?;
            if state.get("prefs")?.get_str("acct_address")?.is_empty(){return None}
            Some(DeskReviewInput {overlays:state.get_str("rev").is_some(),legacy:state.get("threads").is_some()})
        }
        /// Without a chat export this is a rooms-only reset. Reject a missing full export.
        pub fn desk_review_output(text:&str,rooms:bool,marks:Option<&str>,activity:Option<&str>,chats:Option<&[u8]>) -> Option<DeskReviewOutput> {
            let mut state=Json::read(text)?.into_map();
            let Json::Map(mut prefs)=state.remove("prefs")? else {return None};
            if prefs.get("acct_address")?.str()?.is_empty(){return None}
            if let Some(Json::Text(revision))=state.remove("rev") {
                for (name,patch) in [("marks",marks),("activity",activity)] {
                    let Some(patch)=patch.and_then(Json::read) else {continue};
                    if patch.get_str("base")!=Some(revision.as_str()) {continue}
                    for (key,value) in patch.get("changes").map(Json::members).unwrap_or_default() {
                        if value.text().is_some() && settings_place(key)==name {prefs.set(key,value.clone())}
                    }
                }
            }
            let services=if rooms {vec![]} else {
                let (next,threads)=keep_pending(chats?)?;
                state.remove("history");
                state.set("next",next);
                state.set("threads",threads);
                state.set("buddies","[]");
                ["discord","slack","messenger","instagram","twitter","matrix"].into_iter().map(String::from).collect()
            };
            prefs.0.retain(|(key,_)|!room_key(key) && (rooms || !account_key(key)));
            state.set("prefs",Json::Map(prefs));
            Some(DeskReviewOutput{text:Json::Map(state).to_string(),services,move_chats:!rooms})
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reset_keeps_drafts_and_unsent_rows_and_checks_both_paths() {
        assert!(desk_review_paths("/tmp/Uplink Review", "/tmp/im.satellite.uplink.review.matt/spaces"));
        assert!(!desk_review_paths("/tmp/Uplink Review", "/tmp/im.satellite.uplink.matt/spaces"));
        assert!(!desk_review_paths("/tmp/Uplink", "/tmp/im.satellite.uplink.review.matt/spaces"));
        assert!(desk_review_watching(119_999_999));
        assert!(!desk_review_watching(120_000_000));
        let state = r#"{"prefs":{"acct_address":"a","acct_device":"d","voice_seen":"1","hangout_chat_about":"x","circles":"[1]","unchanged":"yes"},"history":1}"#;
        let chats =
            br#"{"next":8,"threads":[{"rows":[{"s":"sent"}]},{"rows":[],"d":"draft"},{"rows":[{"s":"sent"},{"s":"failed"},{"s":"sending"}]}]}"#;
        let full = desk_review_output(state, false, None, None, Some(chats)).unwrap();
        let after = Json::read(&full.text).unwrap();
        assert!(after.get("history").is_none());
        assert_eq!(after.get("threads").unwrap().list().unwrap().len(), 2);
        assert_eq!(after.get("prefs").unwrap().get_str("unchanged"), Some("yes"));
        assert!(!full.text.contains("hangout_chat_about") && !full.text.contains("circles") && !full.text.contains("sent"));
        let rooms = desk_review_output(state, true, None, None, None).unwrap();
        assert!(rooms.text.contains("circles") && rooms.text.contains("history") && !rooms.text.contains("voice_seen"));
        assert_eq!(desk_review_memberships(state, "a", "d").as_deref(), Some("[1]"));
        assert_eq!(desk_review_memberships(state, "a", "other").as_deref(), Some("[]"));
    }
}
