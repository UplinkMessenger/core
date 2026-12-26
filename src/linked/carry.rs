//! The form a linked account was kept in before it had rows of its own: `chats.json`, one text with all of it. It is read
//! once, and still written now and then, so that the version before this one finds it where it looks.
use super::account::Account;
use super::chat::{Chat, Person};
use super::message::Message;
use super::shown::LinkedWorkspace;
use super::{flag, whole, word};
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
    super::put(&mut out, "muted", Some(true).filter(|_| it.muted));
    super::put(&mut out, "muted_until", it.muted_until);
    out.into()
}

impl Account {
    /// Takes in what was kept in the form before, in place of what is held: the first time, and where another version
    /// wrote it since. What makes no sense in it is left out alone, as other people wrote some of it. False where it is no
    /// such text at all.
    pub fn read_old(&mut self, text: &str) -> bool {
        if text.starts_with(OURS) && self.shelf.note(READ).is_some() {
            return true;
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
        for key in ["names", "handles", "avatars"] {
            for (who, said) in pairs(key) {
                let said = said.str().unwrap_or_default();
                let of = |it: &str| if it == key { said } else { "" };
                self.people.learn(who, of("names"), of("handles"), of("avatars"));
            }
        }
        all.get("workspaces").and_then(Json::list).unwrap_or_default().iter().for_each(|it| self.take_workspace(it));
        for (chat, messages) in pairs("messages") {
            for m in messages.list().unwrap_or_default().iter().filter_map(Json::map) {
                self.places += 1;
                let mut is = m.clone();
                let id = is.remove("id").map(|it| super::said(&it)).unwrap_or_default();
                let at = whole(is.remove("ts").as_ref()).unwrap_or(0);
                let place = self.places;
                let mut it = Message { id, at, is, place, changed: true };
                it.give_up();
                self.made(chat).place(it);
            }
            self.settle(chat);
        }
        self.shelf.set_note("sources", all.get("localSources").map(Json::to_string).as_deref());
        true
    }

    /// All of it in that form.
    pub fn old_form(&self) -> String {
        let chats = self.chats.iter().map(|(id, it)| (id.clone(), it.is.clone().into())).collect();
        let message = |it: &Message| {
            let mut out = Map(vec![("id".into(), it.id.as_str().into()), ("ts".into(), it.at.into())]);
            out.0.extend(it.is.0.iter().cloned());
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
        let mut all = Map(vec![("core".into(), Json::Int(1)), ("chats".into(), Json::Map(Map(chats)))]);
        super::put(&mut all, "localSources", self.shelf.note("sources").and_then(|it| Json::read(&it)));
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
        Json::Map(all).to_string()
    }
}
