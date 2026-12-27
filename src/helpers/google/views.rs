//! The Google helper's view of people and messages as the desktop presents it alongside the phone's.
use super::business::gm_business;
use super::messages::gm_content;
use super::threads::{GmNumber, gm_number, gm_people_key, gm_placeholder, normalized};
use crate::json::Json;
use crate::linked::{flag, whole, word};
use crate::{calls, json, names, wire};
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

wire! {
    pub struct GmMediaHandle {
        pub id:i64,
        pub media:String,
        pub key:String,
    }
    pub struct GmDesktopRows {
        pub rows:String,
        pub handles:Vec<GmMediaHandle>,
    }
    pub struct GmDesktopStatus {
        pub paired:bool,
        pub connected:bool,
        pub phone:String,
    }
    pub struct GmRouteFacts {
        pub paired:bool,
        pub inactive:bool,
        pub owns:bool,
        pub part:bool,
        pub direct:bool,
        pub group:bool,
        pub cached:Option<String>,
        pub files:bool,
        pub selected:Option<String>,
        pub offset:i64,
        pub local:bool,
    }
}

names! {
    pub enum GmRoute {
        Phone, PhoneGroup, DesktopGroup, Unverified, GroupFiles, DirectFiles, Direct, ListAll, Page, PageEnd, Row,
        Messages, Empty, People, Read, Part, Ignore
    }
}

fn messages(conversation: &str, items: &str, source: bool) -> Option<GmDesktopRows> {
    let c = Json::read(conversation)?;
    let mut handles = Vec::new();
    let people: HashMap<_, _> = objects(&c, "people").iter().map(|p| (word(p.get("id")), word(p.get("number")))).collect();
    let items = Json::read(items)?;
    let mut rows = Vec::new();
    for (i, m) in items.list()?.iter().enumerate() {
        let outgoing = flag(m.get("me"));
        let media = objects(m, "media");
        let Some(show) = gm_content(&word(m.get("status")), &word(m.get("text")), !media.is_empty(), outgoing, None, None) else { continue };
        let parts: Vec<_> = media
            .iter()
            .map(|part| {
                let media = word(part.get("id"));
                let id = gm_number(GmNumber::Picture, &media, None);
                if !source {
                    handles.push(GmMediaHandle { id, media, key: word(part.get("key")) })
                }
                json!({"id":id,"type":word(part.get("mime")),"name":part.get_str("name")})
            })
            .collect();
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
    if !source {
        for row in &mut rows {
            if let Json::Map(map) = row {
                map.remove("source");
            }
        }
    }
    Some(GmDesktopRows { rows: Json::List(rows).to_string(), handles })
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
            Some(messages(conversation,items,true)?.rows)
        }
        /// The desktop keeps only media handles. Exclude helper bookkeeping from the visible rows.
        pub fn gm_desktop_rows(conversation:&str, items:&str) -> Option<GmDesktopRows> {
            messages(conversation,items,false)
        }
        pub fn gm_desktop_owns(thread:i64,known:bool) -> bool {
            known || thread <= super::threads::DESKTOP
        }
        pub fn gm_desktop_status(answer:&str) -> Option<GmDesktopStatus> {
            let status=Json::read(answer)?;
            Some(GmDesktopStatus {paired:flag(status.get("paired")),connected:flag(status.get("connected")),phone:word(status.get("phone"))})
        }
        pub fn gm_read_to(answer:&str) -> Option<String> {
            let reply=Json::read(answer)?;
            let newest = objects(&reply,"items").first()?;
            Some(word(newest.get("id")))
        }
        /// A direct send cannot fall through to SMS for a group or unresolved notification reply.
        pub fn gm_route(method:&str, request:GmRouteFacts) -> GmRoute {
            use GmRoute::*;
            if method=="sendGmGroup" {
                if request.files {return GroupFiles}
                return if request.selected.as_deref().is_some_and(|s|s.starts_with("desktop:")) {DesktopGroup} else {PhoneGroup}
            }
            if method=="send" && (request.group || request.cached.as_deref().and_then(Json::read).is_some_and(|row|
                objects(&row,"people").iter().any(|p|p.get("gmGroup").is_some_and(|v|!v.is_null())))) {
                return Unverified
            }
            if !request.paired || request.inactive {return Phone}
            match method {
                "conversations"=>ListAll,
                "conversationsPage" if request.offset>0=>PageEnd,
                "conversationsPage"=>Page,
                "conversation" if request.owns=>Row,
                "messages" if request.owns && request.local=>Empty,
                "messages" if request.owns=>Messages,
                "people" if request.owns=>People,
                "markRead" if request.owns=>Read,
                "part" if request.part=>Part,
                "send" if request.direct && request.files=>DirectFiles,
                "send" if request.direct=>Direct,
                "threadFlag"|"threadName"|"archive"|"draft"|"setDraft"|"deleteThread" if request.owns=>Ignore,
                _=>Phone,
            }
        }
        /// The RCS state returned to a linked desktop. Only a paired web session carries the phone's RCS here.
        pub fn gm_rcs_state(web:&str, setup:bool, chosen:bool) -> String {
            let status=Json::read(web).unwrap_or_default();
            json!({"webPaired":flag(status.get("paired")),"webConnected":flag(status.get("connected")),
                "setUp":setup,"rcsOn":chosen,"phone":status.get_str("phone").unwrap_or_default()}).to_string()
        }
    }
}
