//! Changes that require another pass over the dashboard or invalidate a
//! model callback. The host compares opaque provider objects and UI handles.
use crate::{calls, names, wire};
use std::collections::BTreeMap;
names! {
    pub enum RecapScanEvent { Start, Disabled, Checked, Collected, Offline, Stop, Invalidate, Finish }
    pub enum RecapRefresh { Keep, Compare, Work, Show }
    pub enum RecapRun { Stop, Probe, Work }
}
wire! {
    pub struct RecapScanState {
        pub running:bool,pub collecting:bool,pub stopped:bool,pub unavailable:bool,pub checked:u32,
    }
    pub struct RecapTargets {
        pub key:String,pub circle:Option<String>,pub room:Option<String>,pub seed:Option<String>,
        pub chat:Option<String>,pub provider:Option<String>,pub network:Option<String>,
        pub text:bool,pub last:Option<i64>,pub count:u32,
    }
    pub struct RecapCardIds {pub source:String,pub network:String,pub reply:String,pub version:String}
    pub struct RecapWeekJob {pub chat:u32,pub batch:u32,pub ask:bool}

    pub struct RecapObserver {
        pub cache_only:bool,pub busy:bool,pub gone:bool,pub chosen:bool,pub model:Option<bool>,pub ready:bool,
    }
    pub struct RecapOrigin {
        pub at:i64,pub mine:bool,pub sender:String,pub name:String,pub mentions:Vec<String>,
    }
    pub struct RecapHandle {pub id:String,pub name:Option<String>}
    pub struct RecapDependencies {
        pub names:Vec<RecapHandle>,pub changes:Vec<RecapHandle>,pub until:Option<i64>,pub retain:u32,
    }
    pub struct RecapPrior {pub names:Vec<RecapHandle>}
}

calls! {
    now {
        /// A finished scan stays visible until invalidated. Neither an
        /// overlapping start nor a stop after completion changes that view.
        pub fn recap_scan(previous:RecapScanState,event:RecapScanEvent)->Option<RecapScanState>{
            use RecapScanEvent::*;
            let mut state=previous;
            match event {
                Start | Disabled => {
                    if state.running {return None}
                    state.checked=0;
                    state.stopped=false;
                    state.unavailable=event==Disabled;
                    if event==Start {state.running=true;state.collecting=true;}
                }
                Checked=>state.checked=state.checked.saturating_add(1),
                Collected=>state.collecting=false,
                Offline=>state.unavailable=true,
                Stop if !state.running=>return None,
                Invalidate | Stop | Finish => {
                    state.running=false;
                    state.collecting=false;
                    if event!=Finish {state.stopped=true;}
                }
            }
            Some(state)
        }

        /// Only a public room id belongs in a source preference. The seed
        /// identifies the private reply target and never enters that id.
        pub fn recap_card_ids(input:RecapTargets)->RecapCardIds{
            let source=if let Some(circle)=input.circle{format!("circle:{circle}")}
                else if let Some(room)=input.room{format!("space:{room}")}
                else if let (Some(provider),Some(chat))=(input.provider,input.chat){format!("inbox:{provider}:{chat}")}
                else{input.key.clone()};
            let network=input.network.unwrap_or_else(||if input.text{"text".into()}else{"uplink".into()});
            let reply=input.seed.map_or(input.key,|seed|format!("space:{seed}"));
            let at=input.last.map_or_else(||"null".into(),|v|v.to_string());
            let version=format!("{reply}@{at}@{}",input.count);
            RecapCardIds{source,network,reply,version}
        }
        pub fn recap_summary_version(key:&str,last:i64,digest:&str)->String{
            format!("{key}@{last}@{digest}")
        }
        /// Short batches also count as attempted, even when no provider is called.
        pub fn recap_week_jobs(chats:Vec<Vec<bool>>)->Vec<RecapWeekJob>{
            chats.into_iter().enumerate().flat_map(|(chat,items)|items.into_iter().enumerate().map(move |(batch,ask)|
                RecapWeekJob{chat:chat as u32,batch:batch as u32,ask})).collect()
        }
        pub fn recap_refresh(force:bool, same:bool, sources:bool, reread:bool, matches:Option<bool>)->RecapRefresh {
            if force || !same || !sources {RecapRefresh::Show}
            else if !reread {RecapRefresh::Keep}
            else if matches.is_none() {RecapRefresh::Compare}
            else if matches==Some(true) {RecapRefresh::Work}
            else {RecapRefresh::Show}
        }
        pub fn recap_run(state:RecapObserver)->RecapRun {
            if state.cache_only || state.busy || state.gone || !state.chosen || state.model==Some(false) && !state.ready {
                RecapRun::Stop
            } else if state.model.is_none() {RecapRun::Probe} else {RecapRun::Work}
        }
        pub fn recap_wants_summary(gone:bool, current:bool, chosen:bool, present:bool, desktop:bool)->bool {
            !gone && current && chosen && present && !desktop
        }
        pub fn recap_wants_reply(gone:bool, current:bool, focused:bool)->bool {
            !gone && current && focused
        }
        /// A mention adds a dependency even if nobody here has supplied the
        /// current name. The final author spelling wins in encounter order.
        pub fn recap_dependencies(rows:Vec<RecapOrigin>,from:i64,previous:Vec<RecapHandle>,stable:bool)->RecapDependencies {
            let old:BTreeMap<_,_>=previous.into_iter().map(|p|(p.id,p.name)).collect();
            let retain=if stable {rows.len()} else {rows.len().min(1)} as u32;
            let mut people=BTreeMap::new();
            let mut until=None;
            for row in rows {
                if row.at>=from {until=Some(until.map_or(row.at,|v:i64|v.min(row.at)))}
                for id in row.mentions {people.entry(id).or_insert(None);}
                if !row.mine && !row.sender.is_empty() {people.insert(row.sender,Some(row.name));}
            }
            let names:Vec<_>=people.into_iter().map(|(id,name)|RecapHandle{id,name}).collect();
            let changes=names.iter().filter(|p|p.name.is_some() && old.get(&p.id)!=Some(&p.name)).cloned().collect();
            RecapDependencies{names,changes,until,retain}
        }
        pub fn recap_dependents(changes:Vec<RecapHandle>,chats:Vec<RecapPrior>)->Vec<u32> {
            let by_id:BTreeMap<_,_>=changes.into_iter().map(|p|(p.id,p.name)).collect();
            chats.into_iter().enumerate().filter_map(|(i,chat)|chat.names.iter().any(|p|
                by_id.get(&p.id).is_some_and(|other|other!=&p.name)).then_some(i as u32)).collect()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn explicit_week_scan_transitions() {
        let rows = include_str!("../../vectors/recap_scan_v1.txt");
        assert_eq!(rows.lines().count(), 128);
        for line in rows.lines() {
            let row: Vec<_> = line.split_whitespace().collect();
            let mask: u8 = row[0].parse().unwrap();
            let before =
                RecapScanState { running: mask & 1 != 0, collecting: mask & 2 != 0, stopped: mask & 4 != 0, unavailable: mask & 8 != 0, checked: 7 };
            let next = recap_scan(before.clone(), RecapScanEvent::named(row[1]).unwrap());
            assert_eq!(next.is_some(), row[2] == "true", "{line}");
            let state = next.unwrap_or(before);
            assert_eq!([state.running, state.collecting, state.stopped, state.unavailable], [3, 4, 5, 6].map(|i: usize| row[i] == "true"), "{line}");
            assert_eq!(state.checked, row[7].parse::<u32>().unwrap(), "{line}");
        }
    }
    fn origin(at: i64, id: &str, name: &str, mine: bool, mentions: &[&str]) -> RecapOrigin {
        RecapOrigin { at, mine, sender: id.into(), name: name.into(), mentions: mentions.iter().map(|s| s.to_string()).collect() }
    }
    fn prior(id: &str, name: Option<&str>) -> RecapPrior {
        RecapPrior { names: vec![RecapHandle { id: id.into(), name: name.map(str::to_string) }] }
    }
    #[test]
    fn dependency_recordings() {
        for (n, row) in include_str!("../../vectors/recap_names_v1.txt").lines().enumerate() {
            let mut rows = vec![origin(3, "a", "Ann", false, &["z"])];
            if n & 1 != 0 {
                rows.push(origin(3, "a", "Ana", false, &["b"]))
            }
            rows.push(origin(3, "b", "Bob", n & 2 != 0, &["a"]));
            rows.push(origin(3, "", "Me", false, &["c"]));
            if n & 4 != 0 {
                rows.push(origin(3, "c", "", false, &[]))
            }
            let plan = recap_dependencies(rows, 3, prior("a", Some("Ann")).names, false);
            let chats = vec![
                prior("a", (n & 8 == 0).then_some("Ann")),
                prior("b", (n & 16 == 0).then_some("Bob")),
                prior("c", None),
                prior("z", Some("Zed")),
            ];
            let indices = recap_dependents(plan.changes, chats).into_iter().map(|i| i.to_string()).collect::<Vec<_>>().join(",");
            let names = plan.names.iter().map(|p| format!("{}={}", p.id, p.name.as_deref().unwrap_or("null"))).collect::<Vec<_>>().join(",");
            assert_eq!(format!("{indices}|{names}"), row);
            assert_eq!(plan.retain, 1);
        }
    }
    #[test]
    fn count_and_work_recordings() {
        let mut lines = include_str!("../../vectors/recap_cycle_v1.txt").lines();
        for n in 0..64 {
            let got = recap_refresh(n & 1 != 0, n & 2 != 0, n & 4 != 0, n & 8 != 0, Some(n & 16 != 0));
            assert_eq!(format!("{got:?}"), lines.next().unwrap());
        }
        for model in [None, Some(false), Some(true)] {
            for n in 0..32 {
                let got = recap_run(RecapObserver {
                    cache_only: n & 1 != 0,
                    busy: n & 2 != 0,
                    gone: n & 4 != 0,
                    chosen: n & 8 != 0,
                    ready: n & 16 != 0,
                    model,
                });
                assert_eq!(format!("{got:?}"), lines.next().unwrap());
            }
        }
        for n in 0..64 {
            let summary = recap_wants_summary(n & 1 != 0, n & 2 == 0, n & 4 != 0, n & 8 != 0, n & 16 != 0);
            let reply = recap_wants_reply(n & 1 != 0, n & 2 == 0, n & 32 != 0);
            assert_eq!(format!("{summary} {reply}"), lines.next().unwrap());
        }
        for n in 0..16 {
            let rows = [2, 3, 7, 5].into_iter().enumerate().filter(|(i, _)| n & (1 << i) != 0).map(|(_, at)| origin(at, "", "", true, &[])).collect();
            let got = recap_dependencies(rows, 3, vec![], true);
            assert_eq!(got.until.map_or_else(|| "-".into(), |d| d.to_string()), lines.next().unwrap());
        }
        assert!(lines.next().is_none());
    }

    #[test]
    fn public_ids_and_private_replies() {
        let mut lines = include_str!("../../vectors/recap_cards_v1.txt").lines();
        for kind in ["text", "space", "chat", "other"] {
            for community in [false, true] {
                for network in [None, Some("account")] {
                    for last in [None, Some(5)] {
                        let key = format!("{kind}:42");
                        let id = recap_card_ids(RecapTargets {
                            key: key.clone(),
                            circle: community.then(|| "public".into()),
                            room: (kind == "space").then(|| "room".into()),
                            seed: (kind == "space").then(|| "private".into()),
                            chat: (kind == "chat").then(|| "id".into()),
                            provider: (kind == "chat").then(|| "n".into()),
                            network: network.map(String::from),
                            text: kind == "text",
                            last,
                            count: if last.is_some() { 3 } else { 0 },
                        });
                        let summary = recap_summary_version(&key, 178, "digest");
                        assert_eq!(format!("{}|{}|{}|{}|{summary}", id.source, id.network, id.reply, id.version), lines.next().unwrap());
                        assert!(!id.source.contains("private"));
                    }
                }
            }
        }
        for n in 0..16 {
            let jobs = recap_week_jobs(vec![vec![n & 1 != 0, false], vec![], vec![n & 4 != 0], vec![false]]);
            let got = jobs.into_iter().map(|j| format!("{}/{}/{}", j.chat, j.batch, j.ask)).collect::<Vec<_>>().join(",");
            assert_eq!(got, lines.next().unwrap());
        }
        assert!(lines.next().is_none());
    }
}
