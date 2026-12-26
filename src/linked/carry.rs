//! The form a linked account was kept in before it had rows of its own: `chats.json`, one text with all of it. It is read
//! once, and still written now and then, so that the version before this one finds it where it looks.
//!
//! On Signal and WhatsApp it has people by their numbers, and says which chats are groups in a list of its own.
use super::account::Account;
use super::chat::{Chat, Person};
use super::message::Message;
use super::shown::{LinkedService, LinkedWorkspace};
use super::{flag, put, whole, word};
use crate::helpers::{phone, signal};
use crate::json;
use crate::json::{Json, Map};
use crate::text::units;

/// The note that it was read.
pub(super) const READ: &str = "old form read";
/// How it begins where nobody has written over it since the core did.
const OURS: &str = "{\"core\":1,";

/// A workspace, as a helper gives it and as it is kept. None for one with no id.
pub fn workspace(from: &Json) -> Option<LinkedWorkspace> {
    let text = |key: &str| word(from.get(key));
    let id = Some(text("id")).filter(|it| !it.is_empty())?;
    let name = Some(units::trim(&text("name")).to_owned()).filter(|it| !it.is_empty());
    Some(LinkedWorkspace {
        id,
        name: name.unwrap_or_else(|| text("domain")),
        domain: text("domain"),
        url: text("url"),
        icon: from.get("icon").and_then(Json::str).filter(|it| !it.is_empty()).map(Into::into),
        me: text("me"),
        my_name: text("my_name"),
        connected: from.get("connected") != Some(&Json::Bool(false)),
        muted: flag(from.get("muted")),
        muted_until: whole(from.get("muted_until")).filter(|until| *until > 0),
    })
}

pub fn workspace_json(it: &LinkedWorkspace) -> Json {
    let mut out = Map::default();
    for (key, one) in [("id", &it.id), ("name", &it.name), ("domain", &it.domain), ("url", &it.url), ("me", &it.me), ("my_name", &it.my_name)] {
        out.set(key, one.as_str());
    }
    out.set("icon", it.icon.clone().map_or(Json::Null, Json::Text));
    out.set("connected", it.connected);
    put(&mut out, "muted", Some(true).filter(|_| it.muted));
    put(&mut out, "muted_until", it.muted_until);
    out.into()
}

impl Account {
    /// Takes in what was kept in the form before, in place of what is held: the first time, and where another version
    /// wrote it since. What makes no sense in it is left out alone, as other people wrote some of it. False where nothing
    /// was taken: the core wrote it, or it is no such text at all.
    pub fn read_old(&mut self, text: &str) -> bool {
        if text.starts_with(OURS) && self.shelf.note(READ).is_some() {
            return false;
        }
        let Some(all) = Json::read(text).filter(|it| it.map().is_some()) else { return false };
        self.forget();
        self.shelf.set_note(READ, Some(""));
        let pairs = |key: &str| all.get(key).and_then(Json::map).map(|it| it.0.as_slice()).unwrap_or_default();
        for (id, body) in pairs("chats") {
            if let Some(body) = body.map() {
                self.chats.insert(id.clone(), Chat { is: body.clone(), ..Chat::fresh() });
            }
        }
        for id in all.get("groups").and_then(Json::list).unwrap_or_default() {
            if let Some(it) = self.chats.get_mut(&super::said(id)) {
                it.is.set("group", true);
            }
        }
        for key in ["names", "handles", "numbers", "avatars"] {
            for (who, said) in pairs(key) {
                let said = units::trim(said.str().unwrap_or_default());
                let of = |it: &str| if it == key { said } else { "" };
                self.people.learn(who, of("names"), of("handles"), of("avatars"));
                self.people.learn(who, "", &phone::plus(of("numbers")), "");
            }
        }
        all.get("workspaces").and_then(Json::list).unwrap_or_default().iter().for_each(|it| self.take_workspace(it));
        for (chat, messages) in pairs("messages") {
            for m in messages.list().unwrap_or_default().iter().filter_map(Json::map) {
                self.places += 1;
                let mut is = m.clone();
                let mut id = is.remove("id").map(|it| super::said(&it)).unwrap_or_default();
                let at = whole(is.remove("ts").as_ref()).unwrap_or(0);
                let place = self.places;
                match self.service {
                    LinkedService::Signal => {
                        if id.is_empty() {
                            id = at.to_string();
                            if self.held(chat, &id).is_some() {
                                id = format!("{id}-{}", word(is.get("from")));
                            }
                        }
                        read_signal(&mut is, &id);
                    }
                    LinkedService::WhatsApp => put(&mut is, "media", phone::with_stickers(m.get("media"))),
                    _ => {}
                }
                let mut it = Message { id, at, is, place, changed: true };
                it.give_up();
                self.made(chat).place(it);
            }
            self.settle(chat);
        }
        self.shelf.set_note("sources", all.get("localSources").map(Json::to_string).as_deref());
        self.chats.values_mut().for_each(|it| it.is_new = false);
        true
    }

    /// All of it in that form. Without `is_ours` it is as another version writes it, and is taken in the next time.
    pub fn old_form(&self, is_ours: bool) -> String {
        let chats = self.chats.iter().map(|(id, it)| (id.clone(), it.is.clone().into())).collect();
        let is_signal = self.service == LinkedService::Signal;
        let message = |it: &Message| {
            let mut out = Map(vec![("id".into(), it.id.as_str().into()), ("ts".into(), it.at.into())]);
            out.0.extend(it.is.0.iter().cloned());
            if is_signal {
                write_signal(&mut out);
            }
            Json::Map(out)
        };
        let messages = self.chats.keys().map(|id| {
            let all = self.messages_of(id);
            let newest = &all[all.len().saturating_sub(self.service.keeps())..];
            (id.clone(), Json::List(newest.iter().map(message).collect()))
        });
        let messages = messages.filter(|it| it.1 != Json::List(Vec::new())).collect();
        let mut people: Vec<_> = self.people.all.iter().collect();
        people.sort_by_key(|it| it.0);
        let said = |of: fn(&Person) -> &String| {
            let all = people.iter().filter(|it| !of(it.1).is_empty());
            Map(all.map(|it| (it.0.clone(), of(it.1).as_str().into())).collect())
        };
        let mut all = Map::default();
        put(&mut all, "core", Some(1).filter(|_| is_ours));
        all.set("chats", Map(chats));
        put(&mut all, "localSources", self.shelf.note("sources").and_then(|it| Json::read(&it)));
        if !self.workspaces.is_empty() {
            all.set("workspaces", Json::List(self.workspaces.iter().map(workspace_json).collect()));
        }
        all.set("messages", Map(messages));
        for (key, of) in [("names", (|it| &it.name) as fn(&Person) -> &String), ("avatars", |it| &it.face), ("handles", |it| &it.handle)] {
            let said = said(of);
            // This one came later than the others.
            if key != "handles" || !said.0.is_empty() {
                all.set(key, said);
            }
        }
        if matches!(self.service, LinkedService::Signal | LinkedService::WhatsApp) {
            all.set("numbers", said(|it| &it.handle));
            let groups = self.chats.iter().filter(|it| it.1.flag("group")).map(|it| Json::from(it.0.as_str()));
            all.set("groups", groups.collect::<Vec<_>>());
        }
        Json::Map(all).to_string()
    }
}

/// A message of Signal's as it was kept: it knew no id but its time, and had the places of names in its words.
fn read_signal(it: &mut Map, id: &str) {
    if let Some(Json::Map(mut quote)) = it.remove("quote") {
        let of = whole(quote.get("ts")).map(|at| at.to_string()).unwrap_or_default();
        if quote.get("id").is_none() {
            quote.set("id", of);
        }
        it.set("quote", quote);
    }
    let names = it.remove("mentions");
    put(it, "entities", names.as_ref().map(|it| signal::names(Some(it))).filter(|it| !it.is_empty()));
    if flag(it.get("mine")) && word(it.get("from")).is_empty() {
        it.set("local_id", id);
    }
}
fn write_signal(it: &mut Map) {
    let name = |it: &Json| json!({"aci": word(it.get("user")), "start": it.get("start").cloned(), "length": it.get("length").cloned()});
    let names = it.get("entities").and_then(Json::list).map(|all| all.iter().map(name).collect::<Vec<_>>());
    put(it, "mentions", names);
    if it.get("local_id").is_some() {
        it.set("from", "");
    }
}
