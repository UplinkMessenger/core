//! Original words and drafts. The phone seals each value under its destination name and commits a whole change at once.
use crate::{calls, wire};
use std::collections::{HashMap, HashSet};

wire! {
    /// A provider lookup for an original that belongs to a text or picture message.
    pub struct SmsLookup {
        pub name: String,
        pub kind: String,
        pub id: i64,
    }
    /// A successful read with no owner means the message is gone.
    pub struct SmsOwner {
        pub name: String,
        pub available: bool,
        pub thread: Option<i64>,
    }
    /// Remove the old entry. If a destination is present, write there first, or do neither if it cannot be opened.
    pub struct SmsMove {
        pub name: String,
        pub destination: Option<String>,
        pub sealed: bool,
    }
    /// Preserve the first words before an edit. Roll back only a copy made for this edit.
    pub struct SmsEdit {
        pub name: String,
        pub keep_first: bool,
    }
}

calls! {
    now {
        /// Which rows to ask Android about before moving originals. Reconcile also checks for orphans.
        pub fn sms_lookups(names: Vec<&str>, reconcile: bool) -> Vec<SmsLookup> {
            names
                .into_iter()
                .filter_map(|name| {
                    let row = if let Some(kept) = name.strip_prefix("v1:") {
                        if !reconcile {
                            return None;
                        }
                        kept.split_once(':')?.1
                    } else {
                        name.strip_prefix("pending:").unwrap_or(name)
                    };
                    let (kind, id) = row.split_once(':')?;
                    if !matches!(kind, "sms" | "mms") || !id.bytes().all(|it| it.is_ascii_digit()) {
                        return None;
                    }
                    Some(SmsLookup { name: name.into(), kind: kind.into(), id: id.parse().ok()? })
                })
                .collect()
        }
        /// Moves legacy edits to their thread. A denied read leaves the copy protected until a later lookup.
        pub fn sms_move_edits(names: Vec<&str>, owners: Vec<SmsOwner>) -> Vec<SmsMove> {
            let owners: HashMap<_, _> = owners.into_iter().map(|it| (it.name, (it.available, it.thread))).collect();
            let held: HashSet<_> = names.iter().copied().collect();
            let mut moves = Vec::new();
            for name in names {
                let owner = owners.get(name).copied();
                let sealed = name.starts_with("pending:");
                let destination = if let Some(rest) = name.strip_prefix("v1:") {
                    let Some((true, thread)) = owner else { continue };
                    if thread.is_some_and(|id| rest.starts_with(&format!("{id}:"))) {
                        continue;
                    }
                    None
                } else {
                    let row = name.strip_prefix("pending:").unwrap_or(name);
                    match owner {
                        Some((false, _)) if sealed => continue,
                        Some((false, _)) => Some(format!("pending:{row}")),
                        Some((true, Some(thread))) => Some(format!("v1:{thread}:{row}")).filter(|dest| !held.contains(dest.as_str())),
                        _ => None,
                    }
                };
                moves.push(SmsMove { name: name.into(), destination, sealed });
            }
            moves
        }
        /// Moves old drafts in place. A newer sealed draft has priority.
        pub fn sms_move_drafts(names: Vec<&str>) -> Vec<SmsMove> {
            let held: HashSet<_> = names.iter().copied().collect();
            names
                .into_iter()
                .filter(|id| !id.starts_with("v1:"))
                .map(|id| {
                    let destination = id.parse::<i64>().ok().map(|_| format!("v1:{id}")).filter(|dest| !held.contains(dest.as_str()));
                    SmsMove { name: id.into(), destination, sealed: false }
                })
                .collect()
        }
        /// What has to be durable before the phone changes the provider row.
        pub fn sms_edit(thread: i64, row: &str, held: Vec<&str>) -> SmsEdit {
            let name = format!("v1:{thread}:{row}");
            SmsEdit { keep_first: !held.contains(&name.as_str()), name }
        }
        /// The originals to forget after a confirmed delete of a conversation or one message.
        pub fn sms_forget(held: Vec<&str>, thread: Option<i64>, row: Option<&str>, confirmed: bool) -> Vec<String> {
            if !confirmed {
                return Vec::new();
            }
            let prefix = thread.map(|id| format!("v1:{id}:"));
            let suffix = row.map(|id| format!(":{id}"));
            held.into_iter()
                .filter(|name| match (&prefix, &suffix) {
                    (Some(start), None) => name.starts_with(start),
                    (None, Some(end)) => Some(*name) == row || name.ends_with(end),
                    _ => false,
                })
                .map(String::from)
                .collect()
        }
    }
}
