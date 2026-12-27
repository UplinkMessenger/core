//! A linked computer's first handover and later exchanges with its phone.
use crate::json::Json;
use crate::running::Kept;
use crate::time::MINUTE;
use crate::{calls, names, wire};
use std::collections::HashSet;

names! {
    pub enum HandoverStep { Idle, Waiting, Old, Adopt, Check, Exchange }
    pub enum CopyKey { Keep, Replace, Clear }
    pub enum CatchUpWith { Nobody, Account, Friends }
}

wire! {
    pub struct PhoneHandover {
        pub busy: bool,
        pub online: bool,
        pub supported: bool,
        pub adopted: bool,
        pub asked: bool,
        pub since: Option<i64>,
        pub marked: bool,
        pub same: bool,
    }
}

calls! {
    now {
        /// A matching mark can stand for both lists only while this list too is unchanged.
        pub fn handover_step(state: PhoneHandover) -> HandoverStep {
            let PhoneHandover { busy, online, supported, adopted, asked, since, marked, same } = state;
            use HandoverStep::*;
            if busy { return Idle; }
            if !online { return if adopted { Idle } else { Waiting }; }
            if !supported { return if adopted { Idle } else { Old }; }
            if !adopted { return Adopt; }
            if !asked && since.is_some_and(|it|it < 5 * MINUTE) { return Idle; }
            if marked && same { Check } else { Exchange }
        }

        /// Once adopted, take only fields still missing and never the same value that was cleared here.
        pub fn handover_profile(kept: &str, current: Vec<Kept>, phone: &str, only_missing: bool) -> Vec<Kept> {
            let mut taken = Json::read(kept).unwrap_or_default().into_map();
            let mut changes = Vec::new();
            let Some(Json::Map(said)) = Json::read(phone) else { return changes };
            for (name, field) in [("me_username","u"), ("me_display","n"), ("me_bio","b")] {
                let Some(value) = said.get(field).and_then(Json::str).filter(|it|!it.is_empty()) else { continue };
                let have = current.iter().find(|it|it.name==name).map_or("",|it|it.value.as_str());
                if have == value || (only_missing && (!have.is_empty() || taken.get(name).and_then(Json::str)==Some(value))) { continue; }
                changes.push(Kept {name:name.into(),value:value.into()});
                taken.set(name,value);
            }
            if !changes.is_empty() {
                let mut value = String::new();
                Json::Map(taken).write(&mut value);
                changes.push(Kept {name:"me_from_phone".into(),value});
            }
            changes
        }

        /// The key itself stays in the device store.
        pub fn handover_key(same_account: bool, has_key: bool, has_address: bool, held: bool, unchanged: bool, cleared: bool) -> CopyKey {
            if !same_account { return CopyKey::Keep; }
            if has_key && (!unchanged || !held) { CopyKey::Replace }
            else if !has_key && !has_address && (!cleared || held) { CopyKey::Clear }
            else { CopyKey::Keep }
        }

        pub fn handover_catch_up(keyed: bool, held: bool, before: &str, after: &str) -> CatchUpWith {
            if !held { return CatchUpWith::Nobody; }
            if !keyed { return CatchUpWith::Account; }
            if before != after && !ids(after).is_subset(&ids(before)) { CatchUpWith::Friends } else { CatchUpWith::Nobody }
        }
    }
}

fn ids(list: &str) -> HashSet<String> {
    let Some(Json::List(rows)) = Json::read(list) else { return HashSet::new() };
    rows.iter().filter_map(|it| it.get_text("i")).collect()
}
