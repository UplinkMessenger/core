//! The registry asks about a slice of conversations together. The choices and texts belong to that one call.
use super::format::{self, Pack};
use super::run::{self, Chosen, Facts, Offer, Strain, Tags};
use super::tool::{Open, Playing, Pressed};
use crate::{calls, wire};
use std::cell::RefCell;
use std::collections::VecDeque;
use std::rc::Rc;

crate::names! {
    pub enum PackVerb { Say, Copy, Write, Read, Move, Link }
}

wire! {
    pub struct PackPress {
        pub verb: PackVerb,
        pub value: String,
        pub say: Option<String>,
    }
    pub struct PackRecent {
        pub said: Option<i64>,
        pub copied: Vec<i64>,
    }

    pub struct PackField {
        pub name: String,
        pub value: String,
    }
    pub struct PackPlayer {
        pub title: String,
        pub artist: String,
        pub playing: bool,
        pub live: bool,
        pub waiting: i64,
    }
    pub struct PackPage {
        pub kept: Vec<PackField>,
        pub lines: Vec<PackField>,
        pub previews: Vec<String>,
        pub copy: Option<String>,
    }
    pub struct PackText {
        pub thread: i64,
        pub senders: Vec<String>,
        pub text: String,
        pub contact: bool,
        pub contacts: bool,
        pub own: Option<bool>,
        pub group: bool,
        pub encrypted: bool,
        pub network: Option<String>,
        pub waiting: bool,
    }
    pub struct PackTag {
        pub name: String,
        pub detail: Option<String>,
    }
    pub struct PackOffer {
        pub action: String,
        pub copies: Option<String>,
    }
    pub struct PackLook {
        pub section: String,
        pub value: Option<String>,
        pub caption: Option<String>,
        pub face: Option<String>,
        pub color: Option<u32>,
        pub end: Option<PackOffer>,
        pub word: Option<PackOffer>,
        pub tap: Option<PackOffer>,
    }
    /// An already classified text, for a particular menu or row.
    pub struct PackPlace {
        pub tags: Vec<PackTag>,
        pub menu: Option<String>,
        pub place: Option<String>,
    }
    pub struct PackResult {
        pub seen: bool,
        pub tags: Vec<PackTag>,
        pub sections: Vec<String>,
        pub card: Option<String>,
        pub offers: Vec<PackOffer>,
        pub rows: Vec<PackLook>,
        pub read: bool,
        pub mute: bool,
    }
    /// A pack's recent cost, in microseconds.
    pub struct PackCost {
        pub second: Option<i64>,
        pub spent: i64,
        pub texts: i64,
        pub struck: bool,
        pub strikes: Vec<i64>,
        pub again: bool,
        pub pause: bool,
    }
}

impl From<PackText> for Facts {
    fn from(it: PackText) -> Self {
        Self {
            thread: it.thread,
            senders: it.senders,
            text: it.text,
            is_contact: it.contact,
            knows_contacts: it.contacts,
            is_own: it.own,
            is_group: it.group,
            is_encrypted: it.encrypted,
            network: it.network,
            has_code_waiting: it.waiting,
        }
    }
}

impl From<Offer> for PackOffer {
    fn from(it: Offer) -> Self {
        Self { action: it.action, copies: it.copies }
    }
}

/// Only the checked program is reused, never a text, tag, decision or choice. A miss asks for the package again.
fn program(digest: &str, bytes: Option<&[u8]>) -> Option<Rc<Pack>> {
    thread_local! {
        static PROGRAMS: RefCell<VecDeque<(String, Rc<Pack>)>> = const { RefCell::new(VecDeque::new()) };
    }
    PROGRAMS.with_borrow_mut(|all| {
        if let Some((_, program)) = all.iter().find(|(key, _)| key == digest) {
            return Some(program.clone());
        }
        let checked = format::read(bytes?, format::Asked::default());
        let (_, key) = checked.canonical?;
        if key != digest {
            return None;
        }
        let pack = Rc::new(checked.pack?);
        if all.len() >= 16 {
            all.pop_front();
        }
        all.push_back((key, pack.clone()));
        Some(pack)
    })
}

fn evaluate(pack: &Pack, prefs: &Chosen, facts: Facts, given: Option<&Tags>, menu: Option<&str>, place: Option<&str>) -> PackResult {
    let found;
    let tags = match given {
        Some(tags) => tags,
        None => {
            found = run::tags(pack, &facts, prefs);
            &found
        }
    };
    let can = facts.may_be_moved();
    let sections = pack
        .rules()
        .into_iter()
        .flat_map(|r| &r.sections)
        .filter(|s| can && run::holds(pack, Some(&s.takes), &facts, tags, prefs, None))
        .map(|s| s.key.clone())
        .collect();
    let offers = menu.into_iter().flat_map(|slot| run::buttons(pack, slot, &facts, tags, prefs, place)).map(Into::into).collect();
    let rows = pack
        .rules()
        .into_iter()
        .flat_map(|r| &r.sections)
        .filter(|s| can && s.row.is_some())
        .filter_map(|s| {
            let it = run::look(pack, &s.key, &facts, tags, prefs)?;
            let (face, color) = it.face.unzip();
            Some(PackLook {
                section: s.key.clone(),
                value: it.value,
                caption: it.caption,
                face,
                color,
                end: it.end.map(Into::into),
                word: it.word.map(Into::into),
                tap: it.tap.map(Into::into),
            })
        })
        .collect();
    let coming = place.map(|section| run::coming(pack, &facts, tags, section, prefs)).unwrap_or_default();
    PackResult {
        seen: facts.is_for_packs(),
        tags: tags.listed(pack).into_iter().map(|(name, detail)| PackTag { name, detail }).collect(),
        sections,
        card: run::card(pack, &facts, tags).map(Into::into),
        offers,
        rows,
        read: coming.marks_read,
        mute: coming.mutes,
    }
}

calls! {
    now {
        /// What this copy can do here, in the order to show it before consent.
        pub fn pack_lines(digest: &str, package: Option<&[u8]>, phone: bool) -> Option<Vec<String>> {
            let pack = program(digest, package)?;
            Some(super::reach::lines(&pack, phone))
        }
        /// The command for an offered button. Check the text again at the moment of the press.
        pub fn pack_button(digest: &str, package: Option<&[u8]>, offer: PackOffer, text: PackText) -> Option<PackPress> {
            use run::Press;
            let pack = program(digest, package)?;
            let offer = Offer { action: offer.action, copies: offer.copies };
            let (verb, value, say) = match run::button(&pack, &offer, &text.into())? {
                Press::Say(it) => (PackVerb::Say, it, None),
                Press::Copy(it, say) => (PackVerb::Copy, it, say),
                Press::Write(it) => (PackVerb::Write, it, None),
                Press::MarkRead => (PackVerb::Read, String::new(), None),
                Press::Move(it) => (PackVerb::Move, it, None),
                Press::Open(it) => (PackVerb::Link, it, None),
            };
            Some(PackPress { verb, value, say })
        }
        /// Copy and toast limits are shared across a pack's buttons and its open pages.
        pub fn pack_spoke(had: Option<PackRecent>, copy: bool, now: i64) -> Option<PackRecent> {
            let mut seen = had.map(|it| run::Lately { said: it.said, copied: it.copied }).unwrap_or_default();
            seen.allow(now, copy).then_some(PackRecent { said: seen.said, copied: seen.copied })
        }

        /// A tool's values live only as long as its page. Its named fields and what a press may do are checked here.
        pub fn pack_page(
            digest: &str,
            package: Option<&[u8]>,
            kept: Vec<PackField>,
            edit: Option<PackField>,
            press: Option<u32>,
            player: Option<PackPlayer>,
        ) -> Option<PackPage> {
            let pack = program(digest, package)?;
            let format::Does::Tool(tool) = &pack.does else {
                return None;
            };
            let mut page = Open::new(tool);
            page.restore(kept.into_iter().map(|it| (it.name, it.value)));
            if let Some(it) = edit {
                page.edit(&it.name, &it.value);
            }
            if let Some(it) = player {
                page.hear(Playing {
                    title: it.title,
                    artist: it.artist,
                    is_playing: it.playing,
                    is_live: it.live,
                    waiting: it.waiting,
                });
            }
            let copy = match press.and_then(|button| page.press(button as usize)) {
                Some(Pressed::Copy(text)) => Some(text),
                _ => None,
            };
            let kept = page.kept().map(|(name, value)| PackField { name, value }).collect();
            let lines = page.lines().into_iter().map(|(name, value)| PackField { name: name.into(), value }).collect();
            Some(PackPage { kept, lines, previews: page.previews(), copy })
        }
        /// Whether packs may see this text and, if asked, act on it.
        pub fn pack_allows(text: PackText, act: bool) -> bool {
            let facts = Facts::from(text);
            if act { facts.may_be_moved() } else { facts.is_for_packs() }
        }
        /// A batch for one checked program. A menu or row uses tags already held by the list.
        pub fn pack_run(
            digest: &str,
            package: Option<&[u8]>,
            choices: Vec<PackTag>,
            texts: Vec<PackText>,
            at: Option<PackPlace>,
        ) -> Option<Vec<PackResult>> {
            let pack = program(digest, package)?;
            let prefs = Chosen::of(&pack, |key| choices.iter().find(|it| it.name == key)?.detail.clone());
            let (tags, menu, place) = match at {
                Some(at) => (Some(at.tags), at.menu, at.place),
                None => (None, None, None),
            };
            let tags = tags.map(|all| Tags(all.into_iter().map(|it| (it.name, it.detail)).collect()));
            Some(
                texts
                    .into_iter()
                    .map(|text| {
                        evaluate(&pack, &prefs, text.into(), tags.as_ref(), menu.as_deref(), place.as_deref())
                    })
                    .collect(),
            )
        }
        /// Accounts for time spent on a pack after its first run. A slow text is tried twice before it counts.
        pub fn pack_cost(had: Option<PackCost>, at: i64, took: i64, count: u32, again: Option<i64>) -> PackCost {
            let mut strain = had
                .map(|it| Strain {
                    second: it.second,
                    spent: it.spent,
                    texts: it.texts,
                    is_struck: it.struck,
                    strikes: it.strikes,
                })
                .unwrap_or_default();
            let again = if let Some(again) = again {
                strain.took_many_again(at, again, took, i64::from(count.max(1)));
                false
            } else if count <= 1 {
                strain.took(at, took)
            } else {
                strain.took_many(at, took, i64::from(count))
            };
            PackCost {
                second: strain.second,
                spent: strain.spent,
                texts: strain.texts,
                struck: strain.is_struck,
                pause: strain.is_too_much(),
                strikes: strain.strikes,
                again,
            }
        }
    }
}
