//! The Google helper's view of people and messages as the desktop presents it alongside the phone's.
use super::business::gm_business;
use super::messages::gm_content;
use super::threads::{GmNumber, gm_number, gm_people_key, gm_placeholder, normalized};
use crate::json::Json;
use crate::linked::{flag, whole, word};
use crate::{calls, json};
use std::cmp::Reverse;
use std::collections::{HashMap, HashSet};

fn objects<'a>(value: &'a Json, key: &str) -> &'a [Json] {
    value.get(key).and_then(Json::list).unwrap_or_default()
}

fn others(c: &Json) -> Vec<&Json> {
    let outgoing = word(c.get("outgoing"));
    let mut used = HashSet::new();
    objects(c, "people")
        .iter()
        .filter(|p| !flag(p.get("me")) && (outgoing.is_empty() || outgoing != word(p.get("id"))) && used.insert(normalized(&word(p.get("number")))))
        .collect()
}

fn key(c: &Json) -> String {
    gm_people_key(others(c).into_iter().map(|p| p.get_str("number").unwrap_or_default()).collect())
}

fn row(c: &Json) -> Json {
    let group = flag(c.get("group"));
    let id = word(c.get("id"));
    let binding = format!("desktop:{id}");
    let title = c.get_str("name").filter(|s| !s.is_empty());
    let mut people: Vec<_> = others(c)
        .into_iter()
        .map(|p| {
            let address = word(p.get("number"));
            let name = p.get_str("name").filter(|s| !s.is_empty());
            if group {
                json!({"address":address,"name":p.get_str("name"),"gmGroup":binding.as_str()})
            } else if gm_business(&address).key.is_some() {
                json!({"address":address,"name":Json::Null,"business":name.or(title)})
            } else {
                json!({"address":address,"name":name})
            }
        })
        .collect();
    if group && people.is_empty() {
        people.push(json!({"address":"","gmGroup":binding}));
    }
    json!({
        "id":gm_number(GmNumber::Desktop,&id,None),
        "date":whole(c.get("time")).unwrap_or_default(),
        "count":1i64,
        "people":people,
        "snippet":word(c.get("snippet")),
        "unread":flag(c.get("unread")),
        "archived":flag(c.get("archived")),
        "pinned":flag(c.get("pinned")),
        "muted":false,
        "name":title.filter(|_|group),
        "draft":Json::Null,
        "blocked":false,
        "group":Json::Null,
        "encrypted":false,
        "error":false,
        "heard":Json::Null,
        "gm":true,
        "rcs":flag(c.get("rcs"))
    })
}

fn newest(rows: &mut [Json]) {
    rows.sort_by_key(|it| Reverse(whole(it.get("date")).unwrap_or_default()))
}

calls! {
    now {
        /// The key for comparing a conversation to a phone thread. Own addresses are left out.
        pub fn gm_conversation_key(conversation: &str) -> Option<String> {
            Some(key(&Json::read(conversation)?))
        }
        /// The conversation as one of the phone's text chats.
        pub fn gm_row(conversation: &str) -> Option<String> {
            let c = Json::read(conversation)?;
            c.get("id")?;
            Some(row(&c).to_string())
        }
        /// Direct chats may be found by address, only where there is a single match.
        pub fn gm_direct(addresses: Vec<&str>, conversations: &str) -> Option<String> {
            let [one] = addresses.as_slice() else { return None };
            if gm_placeholder(one) {
                return None;
            }
            let wanted = normalized(one);
            let chats = Json::read(conversations)?;
            let mut matches = chats.list()?.iter().filter(|c| !flag(c.get("group")) && key(c) == wanted);
            let id = matches.next()?.get_text("id")?;
            (matches.next().is_none() && !id.is_empty()).then_some(id)
        }
        /// Fold only direct chats. Two groups may have exactly the same people.
        pub fn gm_fold(phone: &str, conversations: &str, archived: bool) -> Option<String> {
            let Json::List(mut rows) = Json::read(phone)? else { return None };
            let chats = Json::read(conversations)?;
            let mine: Vec<_> = chats.list()?.iter().filter(|c| c.get("id").is_some() && (!archived || flag(c.get("archived")))).collect();
            let keys: HashSet<_> = mine.iter().filter(|c| !flag(c.get("group"))).map(|c| key(c)).collect();
            rows.retain(|one| {
                let [person] = objects(one, "people") else { return true };
                let address = word(person.get("address"));
                one.get("group").is_some_and(|s| !s.is_null())
                    || person.get("gmGroup").is_some_and(|s| !s.is_null())
                    || gm_placeholder(&address)
                    || !keys.contains(&normalized(&address))
            });
            rows.extend(mine.into_iter().map(row));
            newest(&mut rows);
            Some(Json::List(rows).to_string())
        }
        /// The rows, newest first, each with its original index under source. The host uses it for media keys and message handles.
        pub fn gm_messages(conversation: &str, items: &str) -> Option<String> {
            let c = Json::read(conversation)?;
            let people: HashMap<_, _> = objects(&c, "people").iter().map(|p| (word(p.get("id")), word(p.get("number")))).collect();
            let items = Json::read(items)?;
            let mut rows = Vec::new();
            for (i, m) in items.list()?.iter().enumerate() {
                let outgoing = flag(m.get("me"));
                let media = objects(m, "media");
                let Some(show) = gm_content(&word(m.get("status")), &word(m.get("text")), !media.is_empty(), outgoing, None, None) else { continue };
                let parts:Vec<_>=media.iter().map(|part|{
                    json!({"id":gm_number(GmNumber::Picture,&word(part.get("id")),None),"type":word(part.get("mime")),"name":part.get_str("name")})
                }).collect();
                let reactions: Vec<_> = objects(m, "reactions").iter().filter_map(|r| r.get_str("emoji").filter(|s| !s.is_empty())).collect();
                rows.push(json!({
                    "source":i as i64,
                    "id":gm_number(GmNumber::Message,&word(m.get("id")),None),
                    "kind":"gm",
                    "address":people.get(&word(m.get("from"))).map(String::as_str).unwrap_or_default(),
                    "body":show.text,
                    "reactions":reactions,
                    "date":whole(m.get("time")).unwrap_or_default(),
                    "outgoing":outgoing,
                    "state":show.state,
                    "read":true,
                    "via":"gm",
                    "parts":parts
                }));
            }
            newest(&mut rows);
            Some(Json::List(rows).to_string())
        }
    }
}
