//! Each open list has its own tab, search and holds. Its screen keeps the objects it draws, by key. Only a changed
//! row goes back through the door, with its new place. A chat made of several gets its line here too.
use super::pages::{Pages, PhoneLine, PhonePage, PhoneReading};
use super::{List, Row, Section, Tab, people};
use crate::linked::{Linked, LinkedService};
use crate::running::{Core, Engine};
use crate::{calls, names, wire};
use std::collections::{BTreeMap, HashMap, HashSet};

wire! {
    /// A chat or space supplied by the device, with the sections the plugins allow it to appear in.
    /// For a linked account only its key and the device's own choices and labels need be supplied.
    pub struct ListItem {
        pub key: String,
        pub service: Option<LinkedService>,
        pub address: String,
        pub title: String,
        pub names: Vec<String>,
        pub numbers: Vec<String>,
        pub said: String,
        pub mine: bool,
        pub draft: String,
        pub at: i64,
        pub active: i64,
        pub live: bool,
        pub unread: u32,
        pub picture: Option<String>,
        pub pinned: bool,
        pub muted: bool,
        pub archived: bool,
        pub snoozed: Option<i64>,
        pub held: bool,
        pub workspace: bool,
        pub tags: Vec<String>,
    }
    pub struct ListKind {
        pub id: String,
        pub filter: bool,
        pub shown: bool,
        pub foreign: bool,
    }
    /// What the first page gives in full, then only for a row that came, changed, or moved.
    pub struct ListPlace {
        pub key: String,
        pub index: u32,
        pub section: Option<String>,
        pub person: Option<PersonLine>,
    }
    pub struct PersonLine {
        pub id: String,
        pub title: String,
        pub said: String,
        pub mine: bool,
        pub at: i64,
        pub unread: u32,
        pub picture: Option<String>,
        pub pinned: bool,
        pub muted: bool,
    }
    pub struct ListNews {
        pub whole: bool,
        pub total: u32,
        pub pinned_start: u32,
        pub pinned_end: u32,
        pub put: Vec<ListPlace>,
        pub gone: Vec<String>,
    }
    pub struct ListBadge {
        pub tab: String,
        pub chats: u32,
        pub unread: u32,
    }
    /// Result of one batch of writes to the phone, including what an Undo would do.
    pub struct ListMoves {
        pub moved: Vec<i64>,
        pub failed: u32,
        pub undo: Option<bool>,
    }
    /// One reading of the archive while its page is closed.
    pub struct ListMark {
        pub key: String,
        pub unread: bool,
    }
    pub struct ListTotal {
        pub read: u32,
        pub failed: u32,
    }
}

names! {
    /// Gestures that affect how long read chats stay among the unread ones.
    pub enum ListMotion { Touch, Down, Up, Settle }
}

impl ListItem {
    fn into_row(self, linked: &Linked) -> Option<Row> {
        let mut row = Row {
            phone: self.key.starts_with("t:"),
            key: self.key,
            address: self.address,
            title: self.title,
            names: self.names,
            numbers: self.numbers,
            said: self.said,
            mine: self.mine,
            draft: self.draft,
            at: self.at.max(self.active),
            live: self.live,
            unread: self.unread,
            picture: self.picture,
            pinned: self.pinned,
            muted: self.muted,
            archived: self.archived,
            snoozed: self.snoozed,
            held: self.held,
            workspace: self.workspace,
            packs: self.tags.len() > 1,
            tags: self.tags,
            ..Row::default()
        };
        if let Some(service) = self.service {
            let (_, id) = row.key.strip_prefix("n:")?.split_once(':')?;
            let chat = linked.listed(service, id)?;
            if row.title.is_empty() {
                row.title.clone_from(&chat.title);
            }
            if row.said.is_empty() {
                row.said.clone_from(&chat.said);
            }
            row.picture.clone_from(&chat.picture);
            row.mine = chat.from_me;
            row.at = chat.at;
            row.unread = chat.unread;
            row.muted = chat.muted;
        }
        Some(row)
    }
}

fn person_line(row: &Row) -> Option<PersonLine> {
    let id = row.key.strip_prefix("n:linked:")?;
    Some(PersonLine {
        id: id.into(),
        title: row.title.clone(),
        said: row.said.clone(),
        mine: row.mine,
        at: row.at,
        unread: row.unread,
        picture: row.picture.clone(),
        pinned: row.pinned,
        muted: row.muted,
    })
}

fn tab(name: &str) -> Tab {
    match name {
        "" => Tab::Messages,
        "*archive" => Tab::Archive,
        "*hidden" => Tab::Hidden,
        "*other" => Tab::Others,
        _ => name.strip_prefix("*inbox-").map_or_else(|| Tab::Section(name.into()), |it| Tab::Network(it.into())),
    }
}
fn name(tab: &Tab) -> String {
    match tab {
        Tab::Messages => String::new(),
        Tab::Archive => "*archive".into(),
        Tab::Hidden => "*hidden".into(),
        Tab::Others => "*other".into(),
        Tab::Network(id) => format!("*inbox-{id}"),
        Tab::Section(id) => id.clone(),
    }
}

#[derive(Default)]
pub struct Lists {
    views: BTreeMap<u32, View>,
    phones: HashMap<u32, Pages>,
}

#[derive(Default)]
struct View {
    list: List,
    typed: String,
    /// Where the screen has each row and the revision it has.
    sent: HashMap<String, (usize, u32)>,
    news: Option<ListNews>,
    dirty: bool,
    pinned: (usize, usize),
}

impl Engine for Lists {
    fn commit(&mut self) -> Vec<crate::blocks::Block> {
        for view in self.views.values_mut() {
            if std::mem::take(&mut view.dirty) {
                view.changed();
            }
        }
        Vec::new()
    }
    fn settle(&mut self) {
        for view in self.views.values_mut() {
            view.news = None;
        }
    }
}

impl View {
    fn changes(&self, window: &super::Window<'_>, first: bool) -> Option<ListNews> {
        let mut put = vec![];
        let mut gone: HashSet<_> = if first { HashSet::new() } else { self.sent.keys().collect() };
        let mut next = 0;
        for (index, shown) in window.rows.iter().enumerate() {
            let key = &shown.row.key;
            gone.remove(key);
            if !first
                && let Some(&(old, rev)) = self.sent.get(key)
                && old >= next
                && rev == shown.rev
            {
                // Unchanged rows left on the screen are already in this order.
                next = old + 1;
                continue;
            }
            put.push(ListPlace { key: key.clone(), index: index as u32, section: shown.section.map(Into::into), person: person_line(shown.row) });
        }
        let mut gone: Vec<_> = gone.into_iter().cloned().collect();
        gone.sort_unstable();
        let (start, end) = window.pinned;
        (first || !put.is_empty() || !gone.is_empty() || self.pinned != window.pinned).then_some(ListNews {
            whole: first,
            total: window.total as u32,
            pinned_start: start as u32,
            pinned_end: end as u32,
            put,
            gone,
        })
    }

    fn changed(&mut self) {
        // Keep the last places in the same pass. A search and a sort can be costly on a long list.
        let window = self.list.window(&self.list.look.0, &self.typed, 0, usize::MAX);
        self.news = self.changes(&window, false);
        if let Some(news) = &self.news {
            self.pinned = window.pinned;
            for key in &news.gone {
                self.sent.remove(key);
            }
            for (index, shown) in window.rows.into_iter().enumerate() {
                let key = &shown.row.key;
                if let Some(place) = self.sent.get_mut(key) {
                    *place = (index, shown.rev);
                } else {
                    self.sent.insert(key.clone(), (index, shown.rev));
                }
            }
        }
    }
}

/// One timer for every list, including an archive open over Messages.
const TIMER: &str = "chat lists";

fn arm(core: &mut Core) {
    match core.lists.views.values().filter_map(|it| it.list.wake()).min() {
        Some(at) => core.later(TIMER, at.saturating_sub(core.now).max(0), wake),
        None => core.not_later(TIMER),
    }
}

fn wake(core: &mut Core) {
    for view in core.lists.views.values_mut() {
        let before = view.list.rev();
        view.list.tick(core.now);
        if view.list.rev() != before {
            view.dirty = true;
        }
    }
    arm(core);
}

calls! {
    now {
        /// How the device reads the phone: lot sizes and delays, in milliseconds.
        pub fn list_reading() -> PhoneReading {
            PhoneReading { first: 40, lot: 250, most_alone: 12, soon: 250, after_read: 60, latest: 1000, slow: 350 }
        }
        /// The line for a person, including outside the list, from their chats in linking order.
        pub fn list_person(id: &str, members: Vec<PersonLine>, archived: Vec<bool>, page: Option<bool>) -> Option<PersonLine> {
            let rows: Vec<_> = members.into_iter().zip(archived).map(|(it, away)| {
                let phone = it.id.starts_with("text:");
                Row {
                    phone, mine: if phone { it.said.starts_with("You: ") } else { it.mine },
                    title: it.title, said: it.said, at: it.at, unread: it.unread, picture: it.picture,
                    pinned: it.pinned, muted: it.muted, archived: page.is_some() && away, ..Row::default()
                }
            }).collect();
            let line = people::row_of(id, &rows.iter().collect::<Vec<_>>())?;
            if page.is_some_and(|away| away != line.archived) { return None; }
            person_line(&line)
        }
        /// Which chat of a person an answer goes to: the newest, unless a choice was made since.
        pub fn list_target(addresses: Vec<String>, times: Vec<i64>, chosen: Option<&str>, at: i64) -> Option<String> {
            let rows: Vec<_> = addresses.into_iter().zip(times).map(|(address, at)| Row { key:address.clone(), address, at, ..Row::default() }).collect();
            people::target(chosen.map(|it|(it, at)), &rows.iter().collect::<Vec<_>>()).map(Into::into)
        }
        /// The chats to read in an archive that is not open. It has no spaces to read.
        pub fn list_archive_read(rows: Vec<ListMark>) -> Vec<String> {
            rows.into_iter().filter(|it| it.unread && !it.key.starts_with("s:")).map(|it| it.key).collect()
        }
        /// What was read, after the phone and the services have all answered.
        pub fn list_read_result(results: Vec<bool>) -> ListTotal {
            let read = results.iter().filter(|it| **it).count() as u32;
            ListTotal { read, failed: results.len() as u32 - read }
        }
        /// What the phone moved. Only successful writes may be undone, once.
        pub fn list_archive_result(ids: Vec<i64>, results: Vec<bool>, archived: bool, undo: bool) -> ListMoves {
            let moved: Vec<_> = ids.iter().zip(results).filter_map(|(id, ok)| ok.then_some(*id)).collect();
            ListMoves { failed: (ids.len() - moved.len()) as u32, undo: (!undo && !moved.is_empty()).then_some(!archived), moved }
        }
        /// The dock counts the badges actually on the navigation.
        pub fn list_dock(messages: u32, archive: Option<u32>, circles: Vec<u32>, requests: u32) -> u32 {
            circles.into_iter().chain(archive).chain([requests]).fold(messages, u32::saturating_add)
        }
    }
    turn {
        /// Each lot of the phone's list. A single updated row begins a reading that does not remove other rows.
        pub fn list_page(core: &mut Core, view: u32, lot: Vec<PhoneLine>, gone: Vec<i64>, start: bool, last: bool, floor: Option<i64>) -> PhonePage {
            core.lists.phones.entry(view).or_default().take(lot, gone, start, last, floor)
        }
        pub fn list_pages_end(core: &mut Core, view: u32) {
            core.lists.phones.remove(&view);
        }

        /// All the rows on the first turn and then those that changed. None for a choice or links that stayed as they were.
        pub fn list_show(core: &mut Core, view: u32, chosen: &str, typed: &str, watching: bool, open: Option<&str>, floor: Option<i64>,
            kinds: Option<Vec<ListKind>>, others: bool, links: Option<&str>, put: Vec<ListItem>, gone: Vec<String>) {
            let now = core.now;
            let v = core.lists.views.entry(view).or_default();
            let list = &mut v.list;
            let before = list.rev();
            let tab = tab(chosen);
            let look = list.look.0 != tab || typed != v.typed;
            if look {
                list.look(tab, !typed.trim().is_empty(), now);
                v.typed = typed.into();
            }
            if list.hold.watched != watching { list.watch(watching, now); }
            if list.open.as_deref() != open { list.open(open, now); }
            if let Some(kinds) = kinds {
                let sections = kinds.into_iter().map(|it| Section { id: it.id, filter: it.filter, shown: it.shown, foreign: it.foreign, ..Section::default() }).collect();
                list.set_sections(sections, others, "", now);
            }
            if let Some(links) = links { list.read_links(links, now); }
            for key in gone { list.remove(&key, now); }
            let own: HashMap<_, _> = put.iter().any(|it| it.address.starts_with("text:@")).then(|| {
                core.chats.list_texts().map(|(id, address, last, draft)| (id, (address, last, draft))).collect()
            }).unwrap_or_default();
            for mut item in put {
                let key = item.key.clone();
                if let Some(thread) = key.strip_prefix("t:").and_then(|it| it.parse::<i64>().ok())
                    && let Some(&(address, last, draft)) = own.get(&thread)
                    && item.address.strip_prefix("text:") == Some(address)
                {
                    item.draft = draft.unwrap_or_default().into();
                    if let Some(last) = last {
                        item.mine = last.out && address != crate::chats::NOTES;
                        let said = crate::open_chat::words::message_line(&last.body);
                        item.said = if item.mine { format!("You: {said}") } else { said.into() };
                    }
                }
                match item.into_row(&core.linked) {
                    Some(row) => { list.put(row, now); }
                    None => list.remove(&key, now),
                }
            }
            let moved = list.floor != floor;
            list.floor = floor;
            if look || moved || before != list.rev() { v.dirty = true; }
            arm(core);
        }
        /// The list is gone.
        pub fn list_end(core: &mut Core, view: u32) {
            core.lists.views.remove(&view);
            arm(core);
        }
        pub fn list_motion(core: &mut Core, view: u32, motion: ListMotion) {
            let Some(v) = core.lists.views.get_mut(&view) else { return };
            let before = v.list.rev();
            match motion {
                ListMotion::Touch => v.list.touch(core.now),
                ListMotion::Down => v.list.finger(true, core.now),
                ListMotion::Up => v.list.finger(false, core.now),
                ListMotion::Settle => v.list.settle(core.now),
            }
            if v.list.rev() != before { v.dirty = true; }
            arm(core);
        }
        /// A press that will read this row, including where the phone answers a little later.
        pub fn list_press(core: &mut Core, view: u32, key: &str) {
            if let Some(v) = core.lists.views.get_mut(&view) { v.list.press(key, core.now); }
            arm(core);
        }
        /// Every unread row of the tab, including what has not yet been drawn. The same rule as its badge.
        pub fn list_read_all(core: &mut Core, view: u32, chosen: &str) -> Vec<String> {
            let Some(v) = core.lists.views.get_mut(&view) else { return vec![] };
            let tab = tab(chosen);
            let rows: Vec<_> = v.list.lines.values().filter(|it| it.row.unread > 0 && v.list.counts_in(&tab, it)).map(|it| it.row.key.clone()).collect();
            v.list.hold.press_all(&rows, core.now);
            arm(core);
            rows
        }
        /// Conversations that can be selected as a group in this tab, regardless of its search.
        pub fn list_select(core: &mut Core, view: u32, chosen: &str) -> Vec<i64> {
            let Some(v) = core.lists.views.get(&view) else { return vec![] };
            v.list.keys(&tab(chosen), "").into_iter().filter_map(|key| key.strip_prefix("t:")?.parse().ok()).collect()
        }
        /// The new value of the pin, or none if the row has gone.
        pub fn list_pin(core: &mut Core, view: u32, key: &str) -> Option<bool> {
            Some(!core.lists.views.get(&view)?.list.line(key)?.row.pinned)
        }
        /// The new value of the mute, or none if the row has gone.
        pub fn list_mute(core: &mut Core, view: u32, key: &str) -> Option<bool> {
            Some(!core.lists.views.get(&view)?.list.line(key)?.row.muted)
        }
        /// The new archive state of the row.
        pub fn list_archive(core: &mut Core, view: u32, key: &str) -> Option<bool> {
            Some(!core.lists.views.get(&view)?.list.line(key)?.row.archived)
        }
    }
    watch {
        /// The sizes of the tabs and what Mark all read would read, in each.
        pub fn badges(core: &Core, view: u32) -> Vec<ListBadge> {
            let Some(v) = core.lists.views.get(&view) else { return vec![] };
            let mut badges: Vec<_> = v.list.counts.iter().filter(|(_, n)| n.chats > 0 || n.unread > 0).map(|(tab, n)| ListBadge {
                tab: name(tab), chats: n.chats, unread: n.unread,
            }).collect();
            badges.sort_unstable_by(|a,b| a.tab.cmp(&b.tab));
            badges
        }
    }
    feed {
        /// The chosen tab and search of one open list, in order. Remove the changed and gone keys, then insert in the places given.
        pub fn chat_list(core: &Core, first: bool, view: u32) -> Option<ListNews> {
            let v = core.lists.views.get(&view)?;
            if first { v.changes(&v.list.window(&v.list.look.0, &v.typed, 0, usize::MAX), true) } else { v.news.clone() }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::calls::Outcome;
    use crate::running::tests::Device;
    use crate::wire::{In, Put, Take};

    fn item(key: &str, at: i64, unread: u32) -> ListItem {
        ListItem {
            key: key.into(),
            service: None,
            address: String::new(),
            title: key.into(),
            names: vec![],
            numbers: vec![],
            said: String::new(),
            mine: false,
            draft: String::new(),
            at,
            active: 0,
            live: false,
            unread,
            picture: None,
            pinned: false,
            muted: false,
            archived: false,
            snoozed: None,
            held: false,
            workspace: false,
            tags: vec![],
        }
    }
    fn screen(d: &mut Device) {
        d.feed(9, |core, first, _, out| {
            if let Some(news) = chat_list(core, first, 1) {
                news.put(out);
            }
            Outcome::Done
        });
    }
    fn news(d: &mut Device) -> ListNews {
        assert_eq!(d.seen.len(), 1);
        ListNews::take(&mut In::new(&d.seen.pop().unwrap().what)).unwrap()
    }
    fn show(d: &mut Device, put: Vec<ListItem>) {
        d.turn(|core| list_show(core, 1, "", "", true, None, None, None, true, None, put, vec![]));
    }

    #[test]
    fn a_feed_moves_only_the_one_read_here_and_lets_go_in_its_own_time() {
        let mut d = Device::new([]);
        screen(&mut d);
        show(&mut d, vec![item("t:1", 10, 0), item("t:2", 2, 1)]);
        let first = news(&mut d);
        assert!(first.whole);
        assert_eq!(first.put[0].key, "t:2");
        assert_eq!(d.turn(|core| list_read_all(core, 1, "")), ["t:2"]);
        show(&mut d, vec![item("t:2", 2, 0)]);
        let read = news(&mut d);
        assert!(!read.whole);
        assert_eq!(read.put.len(), 1);
        assert_eq!(read.put[0].index, 0);
        assert_eq!(d.wake, Some(120_000));
        d.now = 120_000;
        show(&mut d, vec![item("s:a", 20, 1)]);
        let moved = news(&mut d);
        assert_eq!(moved.put.iter().map(|it| (it.key.as_str(), it.index)).collect::<Vec<_>>(), [("s:a", 0), ("t:2", 2)]);
        d.turn(|core| list_end(core, 1));
        assert!(badges(&d.core, 1).is_empty());
        assert!(d.wake.is_none());
    }

    #[test]
    fn the_badge_and_mark_all_agree_even_during_a_search_and_a_partial_phone_read() {
        let mut d = Device::new([]);
        let mut hidden = item("n:x:hi", 10, 1);
        hidden.tags.push("spam".into());
        let mut pending = item("n:x:pending", 20, 1);
        pending.held = true;
        let mut channel = item("n:x:channel", 15, 1);
        channel.workspace = true;
        let mut old = item("t:8", 1, 1);
        old.tags.push("spam".into());
        let kinds = vec![ListKind { id: "spam".into(), filter: true, shown: false, foreign: false }];
        d.turn(|core| {
            list_show(
                core,
                1,
                "",
                "nothing",
                true,
                None,
                Some(25),
                Some(kinds),
                true,
                None,
                vec![hidden, pending, channel, old, item("s:here", 5, 1)],
                vec![],
            )
        });
        assert_eq!(chat_list(&d.core, true, 1).unwrap().total, 0);
        for (tab, count) in [("", 2), ("*inbox-x", 2), ("*hidden", 2), ("spam", 2)] {
            let badge = badges(&d.core, 1).into_iter().find(|it| it.tab == tab).unwrap();
            let read = d.turn(|core| list_read_all(core, 1, tab));
            assert_eq!((badge.unread, read.len()), (count, count as usize));
            assert!(!read.contains(&"n:x:pending".into()));
        }
    }

    #[test]
    fn the_home_list_and_archive_share_links_but_keep_their_own_pages() {
        let mut d = Device::new([]);
        let links = "50\u{1e}m:text:12\u{1e}person\u{1f}51\u{1e}m:x:hi\u{1e}person";
        let mut text = item("t:8", 1, 0);
        text.address = "text:12".into();
        let mut chat = item("n:x:hi", 5, 1);
        chat.address = "x:hi".into();
        chat.archived = true;
        for (id, tab) in [(1, ""), (2, "*archive")] {
            d.turn(|core| list_show(core, id, tab, "", true, None, None, None, true, Some(links), vec![text.clone(), chat.clone()], vec![]));
        }
        let shown = chat_list(&d.core, true, 1).unwrap();
        let person = shown.put[0].person.as_ref().unwrap();
        assert_eq!((person.id.as_str(), person.title.as_str(), person.unread), ("person", "t:8", 0));
        assert_eq!(chat_list(&d.core, true, 2).unwrap().total, 0);
        text.archived = true;
        for (id, tab) in [(2, "*archive"), (1, "")] {
            d.turn(|core| list_show(core, id, tab, "", true, None, None, None, true, None, vec![text.clone()], vec![]));
        }
        assert_eq!(chat_list(&d.core, true, 1).unwrap().total, 0);
        assert_eq!(chat_list(&d.core, true, 2).unwrap().put[0].person.as_ref().unwrap().unread, 1);
        assert_eq!(d.turn(|core| list_read_all(core, 2, "*archive")), ["n:linked:person"]);
    }

    #[test]
    fn a_declined_write_is_never_undone() {
        let changed = list_archive_result(vec![1, 2, 3], vec![true, false, true], true, false);
        assert_eq!(changed, ListMoves { moved: vec![1, 3], failed: 1, undo: Some(false) });
        assert_eq!(list_archive_result(changed.moved, vec![true, true], false, true).undo, None);
        assert_eq!(list_read_result(vec![false, true]), ListTotal { read: 1, failed: 1 });
        assert_eq!(list_dock(3, None, vec![1, 2], 1), 7);
    }
}
