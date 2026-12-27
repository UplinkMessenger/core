//! What a palette panel asks for and the actions that may be shown with it.
use super::query::{Field, Filter, SearchField, SearchFilter, SearchKind, folded};
use super::{SavedSearch, SearchTrigger};
use crate::{calls, text::units, wire};
use std::collections::HashSet;

wire! {
    pub struct PaletteQuestion {
        pub ask: bool,
        pub rows: bool,
        pub trying: bool,
        pub picking: bool,
    }
    pub struct PaletteControls {
        pub fields: Vec<SearchField>,
        pub save: bool,
        pub counts: bool,
        pub library: bool,
        pub searches: u32,
    }
    pub struct PalettePicker {
        pub selected: Vec<bool>,
        pub empty_tags: bool,
        pub check_in: SearchKind,
    }
    pub struct PaletteTag {
        pub label: String,
        pub selected: bool,
        pub create: bool,
    }
    pub struct PaletteRule {
        pub manual_only: bool,
        pub preview: bool,
        pub switchable: bool,
    }
    pub struct PaletteTrial {
        pub loading: bool,
        pub apply: bool,
        pub disabled: bool,
        pub enable: bool,
    }
}

pub(super) fn manual_only(scoped: bool, deep: bool) -> bool {
    scoped || deep
}

fn question(panel: &str, scoped: bool, local: bool, filters: bool, collection: bool, advanced: bool, all: bool, typed: bool) -> PaletteQuestion {
    let trying = matches!(panel, "preview" | "enable");
    let picking = panel == "picker";
    let narrowed = !panel.is_empty() || scoped || filters || collection;
    let ask = if panel.is_empty() { advanced && (narrowed || !all || typed) } else { !local && (trying || picking) };
    PaletteQuestion { ask, rows: ask && !narrowed && all, trying, picking }
}

fn tags(labels: Vec<String>, selected: Vec<String>, typed: &str) -> Vec<PaletteTag> {
    let name = units::trim(typed);
    let mut seen = HashSet::new();
    let chosen = selected.iter().map(|label| folded(label)).collect::<HashSet<_>>();
    let mut rows = vec![];
    for label in std::iter::once("Review".to_owned()).chain(labels) {
        if seen.insert(label.clone()) {
            rows.push(PaletteTag { selected: chosen.contains(&folded(&label)), label, create: false });
        }
    }
    if !name.is_empty() && units::length(name) <= 48 && !seen.iter().any(|label| folded(label) == folded(name)) {
        rows.insert(0, PaletteTag { label: name.to_owned(), selected: false, create: true });
    }
    rows
}

fn needle<'a>(original: Option<&'a str>, typed: &'a str) -> &'a str {
    match original {
        Some(text) => text.rsplit(':').next().unwrap_or_default(),
        None => units::trim(typed),
    }
}

calls! {
    now {
        pub fn palette_prefixes() -> Vec<String> {
            Field::TYPED.iter().map(|(_, name)| (*name).into()).collect()
        }
        pub fn palette_back(panel: &str) -> String {
            match panel {
                "rule" => "saved",
                "trigger" | "effect" | "preview" | "enable" | "delete" => "rule",
                _ => "",
            }
            .into()
        }
        pub fn palette_question(
            panel: &str,
            scoped: bool,
            local: bool,
            filters: bool,
            collection: bool,
            advanced: bool,
            all: bool,
            typed: bool,
        ) -> PaletteQuestion {
            question(panel, scoped, local, filters, collection, advanced, all, typed)
        }
        pub fn palette_controls(
            kind: SearchKind,
            scoped: bool,
            filters: Vec<SearchField>,
            collection: bool,
            home: bool,
            typed: bool,
            saved: u32,
        ) -> PaletteControls {
            use SearchField::*;
            let fields = [From, Place, Tag, Has, When].into_iter().filter(|&field| !(scoped && field == Place) && !filters.contains(&field)).collect();
            let counts = !home && !collection;
            let show = matches!(kind, SearchKind::All | SearchKind::Actions) && !scoped && filters.is_empty() && !collection;
            PaletteControls {
                fields,
                counts,
                save: counts && (typed || !filters.is_empty() || scoped || kind != SearchKind::All),
                library: show && kind == SearchKind::Actions,
                searches: if !show {
                    0
                } else if home {
                    saved.min(4)
                } else {
                    saved
                },
            }
        }
        pub fn palette_picker(
            field: SearchField, kind: SearchKind, original: Option<&str>, typed: &str,
            chosen: Vec<SearchFilter>, values: Vec<SearchFilter>,
        ) -> PalettePicker {
            PalettePicker {
                selected: values.iter().map(|v| chosen.iter().any(|it| it.is(v))).collect(),
                empty_tags: field == SearchField::Tag && values.is_empty() && needle(original, typed).is_empty(),
                check_in: if kind == SearchKind::Files { kind } else { SearchKind::Messages },
            }
        }
        /// A missing scope must never silently broaden a saved search.
        pub fn palette_restore(scoped: bool, available: bool, manage: bool, panel: bool) -> String {
            match (scoped && !available, manage, panel) {
                (false, _, _) => "open",
                (true, true, _) => "delete",
                (true, false, false) => "saved",
                (true, false, true) => "unavailable",
            }.into()
        }
        pub fn palette_toggle(chosen: Vec<SearchFilter>, filter: SearchFilter) -> Vec<SearchFilter> {
            let mut next = chosen;
            let before = next.len();
            next.retain(|it| !it.is(&filter));
            if before == next.len() {
                next.push(filter);
            }
            next
        }
        pub fn palette_tags(labels: Vec<String>, selected: Vec<String>, typed: &str) -> Vec<PaletteTag> {
            tags(labels, selected, typed)
        }
        pub fn palette_tag_filter(label: &str) -> SearchFilter {
            Filter::own_tag(label)
        }
        pub fn palette_rule(rule: SavedSearch) -> PaletteRule {
            let preview = rule.effect.is_some();
            PaletteRule {
                manual_only: manual_only(rule.spec.scope.is_some(), rule.spec.deep),
                preview,
                switchable: preview && rule.trigger != SearchTrigger::Manual,
            }
        }
        pub fn palette_trial(panel: &str, whole: bool, typed: &str, total: u32) -> PaletteTrial {
            let enable = panel == "enable";
            PaletteTrial { loading: !whole, apply: whole && units::trim(typed).is_empty(), disabled: !enable && total == 0, enable }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::json::Json;
    #[test]
    fn saved_scopes_and_picker_text_replay() {
        let data = Json::read(include_str!("../../vectors/plugin_ui_v1.json")).unwrap();
        let cases = ["", "tag:", "tag: ", "tag:review", "from:m tag:", "tag:🪴:"];
        for (i, expected) in data.get("typed").unwrap().list().unwrap().iter().enumerate() {
            let typed = cases[i / 2];
            let original = (i % 2 == 0).then_some(typed);
            assert_eq!(Some(needle(original, typed)), expected.str());
            let picker = palette_picker(SearchField::Tag, SearchKind::All, original, typed, vec![], vec![]);
            assert_eq!(picker.empty_tags, expected.str().unwrap().is_empty());
            assert_eq!(picker.check_in, SearchKind::Messages);
        }
        for (i, expected) in data.get("restore").unwrap().list().unwrap().iter().enumerate() {
            assert_eq!(palette_restore(i & 1 != 0, i & 2 != 0, i & 4 != 0, i & 8 != 0), expected.str().unwrap());
        }
    }
    #[test]
    fn panel_questions_match_the_palette() {
        let data = Json::read(include_str!("../../vectors/plugin_device_v1.json")).unwrap();
        for row in data.get("questions").unwrap().list().unwrap() {
            let [name, recorded] = row.list().unwrap() else { panic!() };
            for (i, expected) in recorded.str().unwrap().chars().enumerate() {
                let panel = name.str().unwrap();
                let plan = question(panel, i & 1 != 0, i & 3 == 3, i & 4 != 0, i & 8 != 0, i & 16 != 0, i & 32 == 0, i & 64 != 0);
                let actual = if !plan.ask {
                    '-'
                } else if plan.rows {
                    'a'
                } else if plan.trying {
                    't'
                } else if plan.picking {
                    'p'
                } else {
                    'f'
                };
                assert_eq!(actual, expected, "{panel} {i}");
            }
        }
    }

    #[test]
    fn a_tag_is_unique_by_what_it_reads_as_and_a_filter_by_id() {
        let t = tags(vec!["Review".into(), "Mine".into()], vec!["mine".into()], " REVIEW ");
        assert_eq!(t.len(), 2);
        assert!(t[1].selected);
        assert!(!tags(vec![], vec![], &"🙂".repeat(25))[0].create);
        let picked = palette_toggle(vec![Filter::own_tag("Review")], Filter::own_tag("review"));
        assert!(picked.is_empty());
        let c = palette_controls(SearchKind::All, true, vec![Field::Tag], false, false, false, 12);
        assert_eq!(c.fields, [Field::From, Field::Has, Field::When]);
        assert!(c.save && !c.library);
        assert_eq!(c.searches, 0);
    }
}
