//! Choose rows by their position in the device snapshot. A row id is only meaningful
//! to its own provider. Photos, files, people and navigation handles stay there.
use super::day::{self, Card, Chat, Line, Of, Said};
use super::requests::RecapSource;
use super::{asked, names_in};
use crate::json::Json;
use crate::{calls, wire};
use std::collections::HashSet;

wire! {
    pub struct RecapChatRows<'a> {
        pub network: &'a str,
        pub source: &'a str,
        pub title: &'a str,
        pub at: i64,
        pub unread: u32,
        pub mentions: u32,
        pub snippet: bool,
        pub since: i64,
        pub rows: Vec<RecapStamp>,
    }
    pub struct RecapStamp {
        pub at: i64,
        pub mine: bool,
        pub unread: bool,
        pub tagged: bool,
        pub blocked: bool,
        pub event: bool,
        pub thread: Option<String>,
        pub empty: bool,
    }
    pub struct RecapSelection {
        pub key: String,
        pub title: String,
        pub rows: Vec<u32>,
        pub snippet: bool,
        pub count: u32,
        pub unread: u32,
        pub mentioned: bool,
        pub mention: Option<u32>,
        pub newest: Option<u32>,
        pub last: i64,
    }
    pub struct RecapCluster {
        pub room: String,
        pub name: String,
        pub last: i64,
        pub count: u32,
        pub unread: u32,
        pub ping: Option<i64>,
        pub times: Vec<i64>,
    }
    pub struct RecapGroup {
        pub circle: u32,
        pub target: u32,
        pub place: String,
        pub rows: Vec<u32>,
        pub count: u32,
        pub unread: u32,
        pub last: i64,
    }
    pub struct RecapSources {
        pub enabled: String,
        pub hidden: String,
        pub ids: Vec<String>,
        pub raw: String,
    }
    pub struct RecapVisibility {
        pub id: String,
        pub shown: bool,
    }
    pub struct RecapDemand {
        pub worth: bool,
        pub answered: bool,
        pub replies: bool,
    }
    pub struct RecapProgress {
        pub done: u32,
        pub total: u32,
        pub sentence: Option<u32>,
        pub reply: Option<u32>,
        pub finished: bool,
    }
}

fn chat(source: String, title: String) -> Chat {
    Chat {
        source,
        title,
        network: String::new(),
        of: Of::Chat,
        place: String::new(),
        known: true,
        pinned: false,
        photo: None,
        at: 0,
        row: None,
        unread: 0,
        mentions: 0,
    }
}

fn position(id: Option<&str>) -> Option<u32> {
    id?.parse().ok()
}

impl From<Card> for RecapSelection {
    fn from(card: Card) -> Self {
        let linked = matches!(card.chat.network.as_str(), "slack" | "discord");
        Self {
            key: card.key(),
            title: card.name(),
            rows: card.lines.iter().filter_map(|it| position(it.id.as_deref())).collect(),
            snippet: card.lines.first().is_some_and(|it| it.id.is_none()),
            count: card.count as u32,
            unread: card.unread as u32,
            mentioned: card.mentioned,
            mention: card.mention.as_ref().and_then(|it| position(it.id.as_deref())),
            newest: position(card.newest.as_deref()).filter(|_| linked),
            last: card.last,
        }
    }
}

calls! {
    now {
        /// Rows are oldest first for every source, including texts. Only metadata crosses here.
        pub fn recap_select(input: RecapChatRows) -> Vec<RecapSelection> {
            let RecapChatRows { network, source, title, at, unread, mentions, snippet, since, rows } = input;
            let mut chat=chat(source.into(),title.into());
            chat.network=network.into();
            chat.at=at;
            chat.unread=unread as usize;
            chat.mentions=mentions as usize;
            chat.row=snippet.then(||Line {at,text:".".into(),..Line::default()});
            let said:Vec<_>=rows.into_iter().enumerate().filter(|(_,m)|!m.event).map(|(i,m)| Said{
                blocked:m.blocked, unread:m.unread,
                line:Line {id:Some(i.to_string()), at:m.at,mine:m.mine,tagged:m.tagged,thread:m.thread,
                    text:if m.empty {String::new()}else{".".into()},..Line::default()}
            }).collect();
            let cards=match network {
                "text"=>day::text(&chat,&said,since).into_iter().collect(),
                "space"=>day::space(&chat,&said,since).into_iter().collect(),
                _=>day::linked(&chat,&said,network=="slack",since),
            };
            cards.into_iter().map(RecapSelection::from).collect()
        }
        /// Combine active rooms once across circles and choose the room to open for each.
        pub fn recap_groups(circles:Vec<Vec<RecapCluster>>)->Vec<RecapGroup>{
            let mut targets=std::collections::HashMap::new();
            let mut running=0u32;
            let groups=circles.into_iter().enumerate().map(|(i,rooms)| {
                let cards=rooms.into_iter().enumerate().map(|(j,room)| {
                    let key=format!("space:{}",room.room);
                    targets.entry(key.clone()).or_insert(j as u32);
                    let mut card=Card::quiet(chat(key,room.name));
                    card.last=room.last;
                    card.unread=room.unread as usize;
                    card.count=room.count as usize;
                    card.mention=room.ping.map(|at|Line{at,..Line::default()});
                    card.mentioned=card.mention.is_some();
                    card.lines=room.times.into_iter().map(|at|{
                        let id=running.to_string();
                        running+=1;
                        Line{at,id:Some(id),..Line::default()}
                    }).collect();
                    card
                }).collect();
                (i.to_string(),String::new(),cards)
            }).collect();
            day::circles(groups).into_iter().map(|card|RecapGroup {
                circle:position(Some(&card.chat.source)).unwrap_or_default(), target:targets[&card.opens],
                place:card.chat.place, count:card.count as u32, unread:card.unread as u32, last:card.last,
                rows:card.lines.iter().filter_map(|it|position(it.id.as_deref())).collect(),
            }).collect()
        }
        /// Only the public room id or workspace key belongs in a preference.
        pub fn recap_sources(community:&str,raw:&str,changes:Vec<RecapVisibility>)->RecapSources {
            let (enabled,hidden)=day::page_keys(community);
            let mut ids=names_in(raw);
            for change in changes {
                if change.shown {ids.remove(&change.id);} else {ids.insert(change.id);}
            }
            let raw=Json::List(ids.iter().cloned().map(Json::from).collect()).to_string();
            RecapSources{enabled,hidden,ids:ids.into_iter().collect(),raw}
        }
        pub fn recap_writers(lines:Vec<RecapSource>)->Vec<String>{
            let mut seen=HashSet::new();
            lines.iter().rev().filter(|l|!l.mine && !l.who.is_empty() && seen.insert(l.who)).map(|l|l.who.to_owned()).collect()
        }
        pub fn recap_worth(lengths:Vec<u32>)->bool {
            day::worth(lengths.len(),lengths.iter().map(|n|*n as usize))
        }
        pub fn recap_tail(count:u32,most:u32,summary:bool)->u32 {
            count.saturating_sub(if summary {most.min(asked::MOST as u32)}else{most})
        }
        /// Completed sentences count even when the model declined to supply an answer.
        pub fn recap_progress(cards:Vec<RecapDemand>,model:bool)->RecapProgress {
            let mut plan=RecapProgress{done:0,total:0,sentence:None,reply:None,finished:model};
            for (i,c) in cards.into_iter().enumerate() {
                if c.worth {
                    plan.total+=1;
                    if c.answered {plan.done+=1;}else if model && plan.sentence.is_none(){plan.sentence=Some(i as u32);}
                }
                if c.replies && plan.reply.is_none(){plan.reply=Some(i as u32);}
            }
            plan.finished=model && plan.sentence.is_none() && plan.reply.is_none();
            plan
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::json;
    use crate::recaps::tests::{n, s};
    #[test]
    fn dart_rows() {
        // Original _textCard and _conversations with a fixed snippet and 168 histories.
        // Each row carries time, mine/unread/tagged/event/blocked/empty bits and thread.
        let cases = Json::read(include_str!("../../vectors/recaps_rows_v1.json")).unwrap();
        for case in cases.list().unwrap() {
            let [net, unread, mentions, items, expected] = case.list().unwrap() else { panic!() };
            let net = s(net);
            let rows = items
                .list()
                .unwrap()
                .iter()
                .map(|row| {
                    let [at, flags, thread] = row.list().unwrap() else { panic!() };
                    let bits = n(flags);
                    let mine = bits & 1 != 0;
                    RecapStamp {
                        at: at.int().unwrap(),
                        mine,
                        unread: bits & 2 != 0,
                        tagged: net != "text" && bits & 4 != 0,
                        event: bits & 8 != 0,
                        blocked: !mine && bits & 16 != 0,
                        empty: bits & 32 != 0,
                        thread: thread.str().map(str::to_owned),
                    }
                })
                .collect();
            let source = if net == "text" { "text:1".into() } else { format!("net:{net}:c") };
            let cards = recap_select(RecapChatRows {
            network: net,
            source: &source,
            title: "chat",
            at: 111,
            unread: n(unread) as u32,
            mentions: n(mentions) as u32,
            snippet: true,
            since: 90,
            rows,
        });
            let got = Json::List(
                cards
                    .into_iter()
                    .map(|c| {
                        let ping = c.mention.map(|i| items.list().unwrap()[i as usize].list().unwrap()[0].clone());
                        json!([
                            c.key,
                            c.unread as i64,
                            c.count as i64,
                            c.last,
                            Json::List(c.rows.into_iter().map(|i| Json::from(i as i64)).collect()),
                            c.mentioned,
                            ping,
                            c.newest.map(i64::from),
                            c.snippet
                        ])
                    })
                    .collect(),
            );
            assert_eq!(got, *expected, "{case:?}");
        }
    }
}
