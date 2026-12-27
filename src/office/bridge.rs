//! The app still speaks v1 to installed helpers. New helpers send commands back over the same
//! private pipes to run here and carry out the resulting socket, timer and file operations.
use super::*;

crate::wire! {
    pub struct OfficeLetter{
        pub text:String,
        pub ms:u32,
    }
    pub struct OfficePlan {
        pub key:String,
        pub version:u32,
        pub available:bool,
        pub folder:Option<String>,
        pub reactions:Vec<String>,
        pub hang_ms:u32,
        pub google:bool,
        pub directory:bool,
    }
}
crate::names! {
    pub enum OfficeTarget {Existing,Directory,Refused}
}

impl Office {
    pub(super) fn incoming(&mut self, now: i64, packet: Value) -> Vec<String> {
        let mut events = if packet["office"].is_object() {
            self.turn(now, packet["office"].clone())
        } else if packet.get("reply").is_some() || packet.get("session").is_some() || packet.get("state").is_some() {
            vec![packet]
        } else {
            return vec![json!({"malformed":true}).to_string()];
        };
        for v in &mut events {
            if let Some(state) = v["state"].as_str() {
                let forget = state != READY;
                if forget {
                    self.shown.clear();
                }
                if let Some(list) = v["chats"].as_array() {
                    let live: HashSet<String> = list.iter().map(|c| field(c, "id").to_owned()).collect();
                    let mut gone = vec![];
                    self.shown.retain(|id| {
                        if live.contains(id) {
                            true
                        } else {
                            gone.push(id.clone());
                            false
                        }
                    });
                    v["gone"] = json!(gone);
                }
                if let Some(changes) = v["messages"].as_object() {
                    self.shown.extend(changes.keys().cloned());
                }
                v["forget"] = json!(forget);
            }
        }
        events.into_iter().map(|x| x.to_string()).collect()
    }
}

pub(super) fn plan(id: &str, client: &str, temp: &str) -> OfficePlan {
    let ms = id == "teams";
    OfficePlan {
        key: if id == "bluesky" { "bsky_session".into() } else { format!("{id}_session") },
        version: VERSION as u32,
        available: !client.is_empty(),
        folder: ms.then(|| format!("{temp}/ghost-teams")),
        reactions: if ms {
            ["👍", "❤️", "😂", "😮", "😢", "😡", "🙏", "🔥", "🎉"].into_iter().map(Into::into).collect()
        } else {
            vec![]
        },
        hang_ms: 20_000,
        google: id == "googlechat",
        directory: ms,
    }
}

pub(super) fn letter(seq: u32, op: &str, args: &str) -> OfficeLetter {
    let mut body = read(args);
    if !body.is_object() {
        body = json!({});
    }
    body["id"] = json!(seq);
    body["op"] = json!(op);
    OfficeLetter { text: body.to_string(), ms: if op == "start" && body["provider"] != "bluesky" { 10000 } else { 120000 } }
}
