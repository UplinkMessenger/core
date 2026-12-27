//! A snapshot of the chat list after the host has asked the installed plugins for their sections.
//! Secondary tabs count the same thread without changing its primary section or unread count.
use super::messages::{PackText, pack_allows};
use super::words::may_hold_code;
use crate::linked::workspace::{WorkspaceMessageState, WorkspaceUpdate};
use crate::list::sections::chat_number;
use crate::strangers::sign_in_code;
use crate::{calls, names, wire};
use std::collections::{HashMap, HashSet};

names! {
    pub enum PluginDispatchMode { Codes, Kinds, Spam, Batch, Other }
}

wire! {
    pub struct PluginClassifier {
        pub codes: bool,
        pub kinds: bool,
        pub spam: bool,
        pub pack: bool,
        pub tuned: bool,
        pub plain: bool,
    }
    pub struct PluginDispatch {
        pub index: u32,
        pub mode: PluginDispatchMode,
    }
    pub struct PluginClassifiers {
        pub codes: bool,
        pub kinds: bool,
        pub spam: bool,
        pub builtin: bool,
        pub prefixes: Vec<String>,
        pub ask: Vec<PluginDispatch>,
    }
    pub struct PluginSortStamp {
        pub tags: i64,
        pub choices: i64,
        pub chats: i64,
        pub codes: i64,
    }
    pub struct PluginSortPlan {
        pub reuse: bool,
        pub classify: bool,
        pub tabs: Vec<u32>,
    }
    pub struct PluginGroupRow {
        pub thread: i64,
        pub section: Option<String>,
        pub archived: bool,
    }
    pub struct PluginWorkspaceMessage {
        pub id: String,
        pub parent: Option<String>,
        pub sending: bool,
        pub mine: bool,
        pub at: i64,
    }
    pub struct PluginWorkspaceEffect {
        pub replace: bool,
        pub notify: bool,
    }
    pub struct PluginRowState {
        pub archived: bool,
        pub unread: bool,
        pub waiting: bool,
        pub protected: bool,
    }
    pub struct PluginSortRow {
        pub index: u32,
        pub clear: bool,
        pub protect: bool,
    }
    pub struct PluginRequested {
        pub same: bool,
        pub action: String,
    }
    pub struct PluginTab {
        pub id: String,
        pub builtin: bool,
        pub filter: bool,
        pub leaves: bool,
    }
    pub struct PluginColumn {
        pub id: String,
        pub filter: bool,
        pub shown: bool,
        pub hidden: bool,
        pub always: bool,
    }
    pub struct PluginThread {
        pub thread: i64,
        pub section: Option<String>,
    }
    pub struct PluginCount {
        pub id: String,
        pub count: u32,
        pub unread: u32,
    }
    pub struct PluginCounts {
        pub sections: Vec<PluginCount>,
        pub others: u32,
        pub chats: Vec<String>,
    }
    pub struct PluginTally {
        pub section: Option<String>,
        pub unread: bool,
        pub flagged: Option<bool>,
        pub also: Vec<String>,
    }
    pub struct PluginThreads {
        pub id: String,
        pub threads: Vec<i64>,
    }
    pub struct PluginMute {
        pub thread: i64,
        pub plugin: String,
        pub section: String,
    }
    pub struct PluginUnread {
        pub outgoing: bool,
        pub read: bool,
        pub body: String,
    }
    pub struct PluginUnreadView {
        pub waiting: bool,
        pub words: Option<Vec<String>>,
    }
    pub struct PluginMessageMark {
        pub at: i64,
        pub text: String,
    }
    pub struct PluginCode {
        pub looked: Option<PluginMessageMark>,
        pub asking: Option<PluginMessageMark>,
        pub waiting: bool,
        pub protected: bool,
    }
    pub struct PluginCodeStep {
        pub state: PluginCode,
        pub inspect: bool,
        pub changed: bool,
        pub notify: bool,
    }
    pub struct PluginArrival {
        pub inspect: bool,
        pub apply: bool,
    }
    pub struct PluginListControls {
        pub tabs: Vec<u32>,
        pub kinds: Vec<u32>,
        pub hidden: u32,
    }
}

const LOOKED: usize = 20;

fn number(text: &str) -> Option<i64> {
    let text = text.trim();
    let sign = if text.starts_with('-') { -1i64 } else { 1 };
    let unsigned = text.trim_start_matches(['-', '+']);
    if let Some(hex) = unsigned.strip_prefix("0x").or_else(|| unsigned.strip_prefix("0X")) {
        return Some((u64::from_str_radix(hex, 16).ok()? as i64).wrapping_mul(sign));
    }
    text.parse().ok()
}

fn muted(raw: &str) -> impl Iterator<Item = PluginMute> + '_ {
    raw.split(',').filter_map(|item| {
        let mut parts = item.split(':');
        let thread = number(parts.next()?)?;
        let plugin = parts.next()?.to_owned();
        let section = parts.next()?.to_owned();
        parts.next().is_none().then_some(PluginMute { thread, plugin, section })
    })
}

fn kept(values: impl Iterator<Item = PluginMute>) -> String {
    values.map(|m| format!("{}:{}:{}", m.thread, m.plugin, m.section)).collect::<Vec<_>>().join(",")
}

fn allows(column: Option<&PluginColumn>, selected: Option<&str>, searching: bool, others: bool, also: bool) -> bool {
    match selected {
        Some("*hidden") => column.map_or(!others, |s| s.filter && !s.shown),
        Some(id) => also || column.is_some_and(|s| s.id == id),
        None => searching || column.map_or(others, |s| s.shown),
    }
}

fn summary(columns: &[PluginColumn], texts: Vec<PluginTally>, chats: Vec<PluginTally>) -> PluginCounts {
    let spam = columns.iter().find(|c| c.id == "spam");
    let mut totals = HashMap::<String, (u32, u32)>::new();
    let mut others = 0;
    let mut at = Vec::with_capacity(chats.len());
    for (chat, rows) in [(false, texts), (true, chats)] {
        for mut row in rows {
            if let (true, Some(spam), Some(flagged)) = (chat, spam, row.flagged) {
                if flagged {
                    row.section = Some(spam.id.clone());
                } else if row.section.as_ref() == Some(&spam.id) {
                    row.section = None;
                }
            }
            if chat {
                at.push(row.section.clone().unwrap_or_default());
            }
            if let Some(id) = row.section {
                let item = totals.entry(id).or_default();
                item.0 += 1;
                item.1 += u32::from(row.unread);
                for view in row.also {
                    totals.entry(view).or_default().0 += 1;
                }
            } else {
                others += 1;
            }
        }
    }
    let sections = columns
        .iter()
        .filter_map(|column| {
            let (count, unread) = totals.get(&column.id).copied().unwrap_or_default();
            (count != 0 || column.always).then(|| PluginCount { id: column.id.clone(), count, unread })
        })
        .collect();
    PluginCounts { sections, others, chats: at }
}

// A result is for the exact message that was asked about. The phone may
// answer after another text came in. Keep the newer request pending.
fn code(state: Option<PluginCode>, event: &str, mark: PluginMessageMark, result: Option<bool>) -> PluginCodeStep {
    let mut state = state.unwrap_or(PluginCode { looked: None, asking: None, waiting: false, protected: false });
    let mut changed = false;
    let mut inspect = false;
    let asking = state.asking.as_ref() == Some(&mark);
    let known = state.looked.as_ref() == Some(&mark);
    match event {
        "queued" if !known && !asking => {
            state.asking = Some(mark);
            changed = true;
        }
        "begin" if !known => {
            inspect = true;
            state.looked = Some(mark);
        }
        "begin" | "answer" => {
            if event == "answer" {
                // When contact with the phone failed, treat the code as
                // present and let the same message be checked next time.
                if result.is_none() && known {
                    state.looked = None;
                }
                let waiting = result.unwrap_or(true);
                changed = state.waiting != waiting;
                state.waiting = waiting;
            }
            if asking {
                state.asking = None;
                changed = true;
            }
        }
        "read" => state.waiting = false,
        _ => {}
    }
    state.protected = state.waiting || state.asking.is_some();
    PluginCodeStep { state, inspect, changed, notify: changed && event != "queued" }
}

fn manual(filed: &str, present: bool, builtin: bool, paused: bool, allowed: bool) -> &'static str {
    if filed.is_empty() {
        "main"
    } else if present && (builtin || allowed && !paused) {
        "filed"
    } else {
        "rules"
    }
}

fn tabs(tabs: &[PluginTab], primary: &str, plugin: &str, hidden: bool, filed: bool, allowed: bool) -> Vec<u32> {
    if filed || !allowed || plugin == "spam" || hidden {
        return vec![];
    }
    tabs.iter().enumerate().filter_map(|(i, tab)| (tab.id != primary && !tab.builtin && !tab.filter && !tab.leaves).then_some(i as u32)).collect()
}

calls! {
    now {
        /// Dispatch in registry order. Built-ins share a single classification
        /// pass, then interleave their tags with the host's SDK callbacks.
        pub fn plugin_classifiers(plugins: Vec<PluginClassifier>) -> PluginClassifiers {
            use PluginDispatchMode::*;
            let mut ask = vec![];
            let mut codes = false;
            let mut kinds = false;
            let mut spam = false;
            for (i, plugin) in plugins.into_iter().enumerate() {
                let mut add = |mode| ask.push(PluginDispatch { index: i as u32, mode });
                if plugin.codes || plugin.kinds || plugin.spam {
                    codes |= plugin.codes;
                    kinds |= plugin.kinds;
                    spam |= plugin.spam;
                    if plugin.codes { add(Codes); }
                    if plugin.kinds { add(Kinds); }
                    if plugin.spam { add(Spam); }
                } else if plugin.pack && plugin.tuned {
                    add(Batch);
                } else if plugin.plain || plugin.tuned {
                    add(Other);
                }
            }
            let prefixes = ["plugin_kinds_", "plugin_spam_", "filter_"].into_iter().map(String::from).collect();
            PluginClassifiers { codes, kinds, spam, builtin: codes || kinds || spam, prefixes, ask }
        }
        /// A different host list has no previous stamp. Even without active
        /// sections a stored mute still needs to be reconciled.
        pub fn plugin_sort_plan(previous: Option<PluginSortStamp>, current: PluginSortStamp, builtin: Vec<bool>, muted: bool) -> PluginSortPlan {
            let reuse = previous.as_ref() == Some(&current);
            let classify = !reuse && (!builtin.is_empty() || muted);
            let tabs = builtin.into_iter().enumerate().filter_map(|(i, own)| (!reuse && !own).then_some(i as u32)).collect();
            PluginSortPlan { reuse, classify, tabs }
        }
        /// Only message identity and timing cross when validating a selected workspace operation.
        pub fn plugin_workspace_messages(root: &str, message: &str, messages: Vec<PluginWorkspaceMessage>) -> WorkspaceMessageState {
            let latest_mine = messages.iter().filter(|it| it.mine).map(|it| it.at).max();
            let root_present = messages.iter().any(|it| it.id == root);
            let selected = messages.into_iter().rev().find(|it| it.id == message);
            let sending = selected.as_ref().is_some_and(|it| it.sending);
            let message_root = selected.map(|it| it.parent.unwrap_or_default());
            WorkspaceMessageState { root_present, message_root, sending, latest_mine }
        }
        pub fn plugin_workspace_effect(update: WorkspaceUpdate, dirty: bool) -> PluginWorkspaceEffect {
            use WorkspaceUpdate::*;
            PluginWorkspaceEffect { replace: update != List, notify: dirty && !matches!(update, List|Restore|Gap) }
        }
        /// Sort only active threads. A pending code check shields unread
        /// messages just as a confirmed waiting code does.
        pub fn plugin_sort_rows(rows: Vec<PluginRowState>) -> Vec<PluginSortRow> {
            rows.into_iter().enumerate().filter(|(_, row)| !row.archived).map(|(i, row)| PluginSortRow {
                index: i as u32, clear: !row.unread && row.waiting, protect: row.unread && row.protected,
            }).collect()
        }
        /// The same installed instance must independently request the exact
        /// effect for each unread message, even after a reload with the same id.
        pub fn plugin_requested(action: &str, attempts: Vec<PluginRequested>) -> bool {
            matches!(action, "read" | "mute") && attempts.iter().any(|attempt| attempt.same && attempt.action == action)
        }
        pub fn plugin_chat_thread(key: &str) -> i64 {
            chat_number(key)
        }
        pub fn plugin_manual(filed: &str, present: bool, builtin: bool, paused: bool, text: PackText) -> String {
            manual(filed, present, builtin, paused, pack_allows(text, true)).into()
        }
        pub fn plugin_extra_tabs(choices: Vec<PluginTab>, primary: &str, plugin: &str, hidden: bool, filed: bool, text: PackText) -> Vec<u32> {
            tabs(&choices,primary,plugin,hidden,filed,pack_allows(text, true))
        }
        pub fn plugin_code(state: Option<PluginCode>, event: &str, mark: PluginMessageMark, result: Option<bool>) -> PluginCodeStep {
            code(state, event, mark, result)
        }
        pub fn plugin_arrival(external: Vec<bool>, section: bool, remote: bool) -> PluginArrival {
            let inspect = section || external.iter().any(|&it| it);
            PluginArrival { inspect, apply: !remote && (inspect || !external.is_empty()) }
        }
        pub fn plugin_tally(columns: Vec<PluginColumn>, texts: Vec<PluginTally>, chats: Vec<PluginTally>) -> PluginCounts {
            summary(&columns, texts, chats)
        }
        pub fn plugin_list_controls(columns: Vec<PluginColumn>, counts: Vec<u32>, others: u32, show_others: bool) -> PluginListControls {
            let mut tabs = vec![];
            let mut kinds = vec![];
            let mut visible = vec![];
            let mut hidden = if show_others { 0 } else { others };
            for (i, column) in columns.iter().enumerate() {
                let count = counts.get(i).copied().unwrap_or_default();
                if column.filter {
                    if !column.shown {
                        hidden += count;
                    }
                    if column.hidden {
                        kinds.push(i as u32);
                    } else {
                        visible.push(i as u32);
                    }
                } else if column.always || count != 0 {
                    tabs.push(i as u32);
                }
            }
            kinds.extend(visible);
            PluginListControls { tabs, kinds, hidden }
        }
        pub fn plugin_visible(column: Option<PluginColumn>, selected: Option<&str>, searching: bool, others: bool) -> bool {
            allows(column.as_ref(), selected, searching, others, false)
        }
        pub fn plugin_pick(
            columns: Vec<PluginColumn>,
            rows: Vec<PluginThread>,
            also: Vec<i64>,
            selected: Option<&str>,
            searching: bool,
            others: bool,
        ) -> Vec<u32> {
            let views = also.into_iter().collect::<HashSet<_>>();
            let by = columns.iter().map(|s| (s.id.as_str(), s)).collect::<HashMap<_, _>>();
            rows.iter()
                .enumerate()
                .filter_map(|(i, row)| {
                    let column = row.section.as_ref().and_then(|s| by.get(s.as_str())).copied();
                    allows(column, selected, searching, others, views.contains(&row.thread)).then_some(i as u32)
                })
                .collect()
        }
        pub fn plugin_active_groups(columns: Vec<String>, rows: Vec<PluginGroupRow>) -> Vec<PluginThreads> {
            let active = rows.into_iter().filter(|row| !row.archived).map(|row| PluginThread { thread: row.thread, section: row.section }).collect();
            plugin_groups(columns, active)
        }
        pub fn plugin_groups(columns: Vec<String>, rows: Vec<PluginThread>) -> Vec<PluginThreads> {
            let mut groups = HashMap::<String, Vec<i64>>::new();
            for row in rows {
                groups.entry(row.section.unwrap_or_else(|| "*other".to_owned())).or_default().push(row.thread);
            }
            columns
                .into_iter()
                .chain(std::iter::once("*other".to_owned()))
                .filter_map(|id| groups.remove(&id).map(|threads| PluginThreads { id, threads }))
                .collect()
        }
        pub fn plugin_unread_limit() -> u32 {
            LOOKED as u32
        }
        pub fn plugin_unread(messages: Vec<PluginUnread>) -> PluginUnreadView {
            let incoming = |m: &PluginUnread| !m.outgoing && !m.read;
            let complete = messages.len() < LOOKED || !messages.last().is_some_and(incoming);
            let mut waiting = false;
            let mut words = vec![];
            for message in messages {
                if !incoming(&message) {
                    continue;
                }
                waiting |= sign_in_code(&message.body).is_some() || may_hold_code(&message.body);
                words.push(message.body);
            }
            PluginUnreadView { waiting, words: complete.then_some(words) }
        }
        pub fn plugin_to_unmute(raw: &str, listed: Vec<PluginThread>, enabled: Vec<String>) -> Vec<PluginMute> {
            let sections = listed.into_iter().map(|s| (s.thread, s.section.unwrap_or_default())).collect::<HashMap<_, _>>();
            muted(raw).filter(|m| sections.get(&m.thread).is_some_and(|s| !enabled.contains(&m.plugin) || *s != m.section)).collect()
        }
        pub fn plugin_unmuted(raw: &str, undo: Vec<PluginMute>) -> String {
            kept(muted(raw).filter(|m| !undo.contains(m)))
        }
        pub fn plugin_muted(raw: &str, entry: PluginMute) -> String {
            kept(muted(raw).chain(std::iter::once(entry)))
        }
        pub fn plugin_incoming_step(action: &str, builtin: bool, waiting: bool, checked: Option<bool>, already: bool, raw: &str, thread: i64) -> String {
            if !builtin && matches!(action, "read" | "mute") {
                if waiting || checked == Some(false) {
                    return "skip".into();
                }
                if checked.is_none() {
                    return "inspect".into();
                }
                if action == "mute" {
                    return "cancel".into();
                }
            }
            if action == "mute" && (already || muted(raw).any(|m| m.thread == thread)) {
                return "skip".into();
            }
            action.into()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::json::Json;
    #[test]
    fn classifier_order_sort_reuse_and_archives_match_the_device() {
        let data = Json::read(include_str!("../../vectors/plugin_sort_v3.json")).unwrap();
        for (i, row) in data.get("sort").unwrap().list().unwrap().iter().enumerate() {
            let bit = |n: usize| i & (1usize << n) != 0;
            let previous = bit(0).then_some(PluginSortStamp { tags: 1, choices: 1, chats: 1, codes: 1 });
            let current = PluginSortStamp { tags: bit(1).into(), choices: bit(2).into(), chats: bit(3).into(), codes: bit(4).into() };
            let sections = if bit(5) { vec![] } else { vec![true, false, bit(1)] };
            let plan = plugin_sort_plan(previous, current, sections, bit(6));
            let [reuse, classify, tabs] = row.list().unwrap() else { panic!() };
            assert_eq!(Some(plan.reuse), reuse.bool());
            assert_eq!(Some(plan.classify), classify.bool());
            assert_eq!(Json::from(plan.tabs.into_iter().map(i64::from).collect::<Vec<_>>()), *tabs);
            let plugin = PluginClassifier { codes: bit(0), kinds: bit(1), spam: bit(2), pack: bit(3), tuned: bit(4), plain: bit(5) };
            let result = plugin_classifiers(vec![plugin]);
            let expected = data.get("ask").unwrap().list().unwrap()[i].list().unwrap();
            for (flag, got) in expected.iter().zip([result.codes, result.kinds, result.spam, result.builtin]) {
                assert_eq!(flag.bool(), Some(got));
            }
            let modes = expected[4].list().unwrap();
            assert_eq!(result.ask.len(), modes.len());
            for (step, mode) in result.ask.iter().zip(modes) {
                assert_eq!(step.index, 0);
                assert_eq!(Some(step.mode), PluginDispatchMode::named(mode.str().unwrap()));
            }
            if i < 8 {
                let rows = (0..3).map(|j| PluginGroupRow { thread: j as i64 + 10, section: None, archived: bit(j) }).collect();
                let groups = plugin_active_groups(vec![], rows);
                let threads = groups.into_iter().flat_map(|group| group.threads).collect::<Vec<_>>();
                assert_eq!(Json::from(threads), data.get("groups").unwrap().list().unwrap()[i]);
            }
        }
    }

    #[test]
    fn classifier_callbacks_keep_their_original_registry_positions() {
        use PluginDispatchMode::*;
        let other = PluginClassifier { codes: false, kinds: false, spam: false, pack: false, tuned: false, plain: false };
        let plan = plugin_classifiers(vec![
            other.clone(),
            PluginClassifier { spam: true, ..other.clone() },
            PluginClassifier { tuned: true, pack: true, ..other.clone() },
            PluginClassifier { plain: true, ..other.clone() },
            PluginClassifier { kinds: true, ..other },
        ]);
        assert_eq!(plan.ask.into_iter().map(|step| (step.index, step.mode)).collect::<Vec<_>>(), [(1, Spam), (2, Batch), (3, Other), (4, Kinds)]);
    }

    #[test]
    fn selected_workspace_message_and_latest_own_post_match_dart() {
        let data = Json::read(include_str!("../../vectors/plugin_inputs_v3.json")).unwrap();
        let msg =
            |id: &str, parent: &str, sending, at, mine| PluginWorkspaceMessage { id: id.into(), parent: Some(parent.into()), sending, mine, at };
        let rows = [
            msg("root", "", false, 30, true),
            msg("msg", "first", false, 20, false),
            msg("msg", "root", true, 10, true),
            msg("other", "root", true, 90, true),
        ];
        for (i, row) in data.get("messages").unwrap().list().unwrap().iter().enumerate() {
            let [root, parent, sending, mine] = row.list().unwrap() else { panic!() };
            let messages = rows.iter().enumerate().filter(|(j, _)| i & (1usize << j) != 0).map(|(_, row)| row.clone()).collect();
            let got = plugin_workspace_messages("root", "msg", messages);
            assert_eq!(Some(got.root_present), root.bool());
            assert_eq!(got.message_root.as_deref(), parent.str());
            assert_eq!(Some(got.sending), sending.bool());
            assert_eq!(got.latest_mine, mine.int());
        }
        assert!(!plugin_workspace_effect(WorkspaceUpdate::Restore, true).notify);
        assert!(!plugin_workspace_effect(WorkspaceUpdate::List, true).replace);
        assert!(plugin_workspace_effect(WorkspaceUpdate::Save, true).notify);
    }

    #[test]
    fn row_protection_and_unread_checks_match_dart() {
        let data = Json::read(include_str!("../../vectors/plugin_registry_v3.json")).unwrap();
        let original = data.get("rows").unwrap().list().unwrap();
        let rows = (0..16).map(|i| PluginRowState { archived: i & 1 != 0, unread: i & 2 != 0, waiting: i & 4 != 0, protected: i & 8 != 0 }).collect();
        let plan = plugin_sort_rows(rows);
        assert_eq!(plan.len(), original.iter().filter(|item| item.list().is_some()).count());
        for row in plan {
            let pair = original[row.index as usize].list().unwrap();
            assert_eq!((Some(row.clear), Some(row.protect)), (pair[0].bool(), pair[1].bool()));
        }
        for (i, expected) in data.get("checks").unwrap().list().unwrap().iter().enumerate() {
            let bit = |n: usize| i & (1usize << n) != 0;
            let action = |n| if bit(n) { "read" } else { "mute" };
            let attempts = (0..2).map(|j| PluginRequested { same: bit(1 + 2 * j), action: action(2 + 2 * j).into() }).collect();
            assert_eq!(Some(plugin_requested(action(0), attempts)), expected.bool());
        }
    }

    #[test]
    fn filing_privacy_and_additive_tabs_follow_the_old_dispatcher() {
        let data = Json::read(include_str!("../../vectors/plugin_dispatch_v1.json")).unwrap();
        let mut places = data.get("filed").unwrap().list().unwrap().iter();
        let mut views = data.get("tabs").unwrap().list().unwrap().iter();
        let mut options = vec![PluginTab { id: "x".into(), builtin: false, filter: false, leaves: false }];
        options.extend((0..8).map(|i| PluginTab { id: format!("v{i}"), builtin: i & 1 != 0, filter: i & 2 != 0, leaves: i & 4 != 0 }));
        for file in [None, Some(""), Some("x"), Some("missing")] {
            for i in 0..32 {
                let choice = file.map_or("rules", |id| manual(id, id == "x", i & 4 != 0, i & 2 != 0, i & 1 != 0));
                let id = match choice {
                    "main" => None,
                    "filed" => file,
                    _ => Some("auto"),
                };
                assert_eq!(id, places.next().unwrap().str());
                let also = tabs(&options, "x", if i & 8 != 0 { "spam" } else { "test" }, i & 16 != 0, file.is_some(), i & 1 != 0);
                let labels = also.into_iter().map(|n| Json::from(options[n as usize].id.clone())).collect();
                assert_eq!(Json::List(labels), *views.next().unwrap());
            }
        }
    }

    #[test]
    fn checking_the_phone_replays_repeated_requests_and_failures() {
        let data = Json::read(include_str!("../../vectors/plugin_codes_v1.json")).unwrap();
        for row in data.list().unwrap() {
            let [first, later, snapshots] = row.list().unwrap() else { panic!() };
            let mut state = None;
            let (mut version, mut notified, mut calls) = (0, 0, 0);
            let steps = [(1, true), (1, true), (1, false), (1, true), (2, true), (1, false), (2, false), (2, true), (2, false)];
            for (i, (at, enqueue)) in steps.into_iter().enumerate() {
                let mark = PluginMessageMark { at, text: format!("text{at}") };
                let mut next = code(state, if enqueue { "queued" } else { "begin" }, mark.clone(), None);
                if next.inspect {
                    calls += 1;
                    let answer = if i == 2 { first } else { later };
                    next = code(Some(next.state), "answer", mark, answer.bool());
                }
                version += i64::from(next.changed);
                notified += i64::from(next.notify);
                let s = next.state;
                let got =
                    crate::json!([s.waiting, s.looked.as_ref().map(|v| v.at), s.asking.as_ref().map(|v| v.at), version, notified, calls as i64]);
                assert_eq!(got, snapshots.list().unwrap()[i]);
                state = Some(s);
            }
        }
    }

    #[test]
    fn reads_the_recorded_muted_lists() {
        let data = Json::read(include_str!("../../vectors/plugin_device_v1.json")).unwrap();
        for row in data.get("muted").unwrap().list().unwrap() {
            let [raw, items] = row.list().unwrap() else { panic!() };
            let values = items
                .list()
                .unwrap()
                .iter()
                .map(|it| {
                    let [id, plugin, section] = it.list().unwrap() else { panic!() };
                    format!("{}:{}:{}", id.int().unwrap(), plugin.str().unwrap(), section.str().unwrap())
                })
                .collect::<Vec<_>>()
                .join(",");
            assert_eq!(plugin_unmuted(raw.str().unwrap(), vec![]), values);
        }
    }
    #[test]
    fn old_sections_counts_and_groups_replay() {
        let data = Json::read(include_str!("../../vectors/plugin_threads_v1.json")).unwrap();
        for row in data.list().unwrap() {
            let [others, shown, hidden, picks, groups] = row.list().unwrap() else { panic!() };
            let columns: Vec<_> = ["spam", "other", "box", "also"]
                .into_iter()
                .enumerate()
                .map(|(i, id)| PluginColumn {
                    id: id.into(),
                    filter: i < 2,
                    shown: i == 3 || shown.list().unwrap().contains(&Json::from(id)),
                    hidden: i == 0,
                    always: false,
                })
                .collect();
            let all: Vec<_> = (0..9).map(|i| PluginThread { thread: i, section: (i < 8).then(|| columns[i as usize % 4].id.clone()) }).collect();
            assert_eq!(plugin_list_controls(columns.clone(), vec![2; 4], 1, others.bool().unwrap()).hidden as i64, hidden.int().unwrap());
            for test in picks.list().unwrap() {
                let [selected, search, found] = test.list().unwrap() else { panic!() };
                let also = if selected.str() == Some("also") { vec![4] } else { vec![] };
                let got = plugin_pick(columns.clone(), all.clone(), also, selected.str(), search.bool().unwrap(), others.bool().unwrap());
                assert_eq!(got, found.list().unwrap().iter().map(|v| v.int().unwrap() as u32).collect::<Vec<_>>());
            }
            let received = plugin_groups(columns.iter().map(|c| c.id.clone()).collect(), all.into_iter().filter(|r| r.thread != 7).collect());
            assert_eq!(received.len(), groups.list().unwrap().len());
            for (got, row) in received.iter().zip(groups.list().unwrap()) {
                let [id, threads] = row.list().unwrap() else { panic!() };
                assert_eq!(got.id, id.str().unwrap());
                assert_eq!(got.threads, threads.list().unwrap().iter().map(|n| n.int().unwrap()).collect::<Vec<_>>());
            }
        }
    }
    #[test]
    fn unread_actions_use_the_entire_batch_and_the_actual_plugin() {
        let unread = PluginUnread { outgoing: false, read: false, body: "Code: 482912".into() };
        let batch = plugin_unread(vec![unread; LOOKED]);
        assert!(batch.waiting && batch.words.is_none());
        assert_eq!(plugin_incoming_step("mute", false, false, None, false, "", 3), "inspect");
        assert_eq!(plugin_incoming_step("mute", false, false, Some(true), false, "", 3), "cancel");
        assert_eq!(plugin_incoming_step("read", false, true, Some(true), false, "", 3), "skip");
        assert_eq!(plugin_incoming_step("mute", true, false, None, false, "3:quiet:spam", 3), "skip");
    }
}
