//! Chat maps and dashboard requests. Indices point into the original rows held by the screen.
use super::topics::{Ref, Topics};
use super::{ahead,day};
use super::layout::{Layout, Options};
use super::sections::{self, Mark, Section};
use crate::json::Json;
use crate::{calls, wire};

wire! {
    pub struct RecapMark<'a> {
        pub id: &'a str,
        pub at: i64,
        pub day: i32,
        pub who: &'a str,
        pub name: &'a str,
        pub mine: bool,
        pub text: &'a str,
        pub event: bool,
        pub hidden: bool,
    }
    pub struct RecapRange {
        pub first: u32,
        pub end: u32,
        pub count: u32,
        pub group: u32,
    }
    pub struct RecapExcerpt {
        pub first: Option<u32>,
        pub last: Option<u32>,
        pub reply: Option<u32>,
    }
    pub struct RecapChunk {
        pub section: u32,
        pub text: String,
        pub worth: bool,
    }
}

fn read(marks: Vec<RecapMark>) -> Vec<Mark> {
    marks.into_iter().map(|it| Mark {
        id:it.id, at:it.at, day:it.day, who:it.who, name:it.name, mine:it.mine, text:it.text, event:it.event, hidden:it.hidden,
    }).collect()
}

calls! {
    now {
        /// Local time is supplied by the device, including an offset change within the coming week.
        pub fn recap_plan(text: &str, sent: i64, offset: i64, change: Option<i64>, next: i64) -> Option<i64> {
            super::front::plan(text,sent,&|at|if change.is_some_and(|time|at>=time){next}else{offset})
        }
        pub fn recap_open_chat(muted: bool, blocked: bool, archived: bool, snoozed: bool, deleted: bool, hidden: bool, held: bool, scam: bool, service: bool, away: bool) -> bool {
            ahead::Closed{muted,blocked,archived,snoozed,deleted,hidden,held,scam,service,away}.may_read()
        }
        pub fn recap_hide(raw: &str, chat: &str, hide: bool) -> String {
            day::hide(raw,chat,hide)
        }
        pub fn recap_topic_key(id: &str, address: Option<&str>) -> String {
            Topics::key(id,address)
        }
        pub fn recap_topic_allowed(words: &str) -> bool {
            super::topics::may_be_in(words)
        }
        /// The caller resolves the references again from local messages only, immediately before the edit.
        pub fn recap_edit_topics(raw: &str, action: &str, name: &str, refs: &str, visible: &str, flag: bool, earlier: &str, later: &str) -> Option<String> {
            let mut topics=Topics::read(raw)?;
            let read=|text:&str| Json::read(text)?.list()?.iter().map(Ref::read).collect::<Option<Vec<_>>>();
            let refs=read(refs)?;
            let visible=read(visible)?;
            let now=|it:&Ref| visible.iter().find(|row|row.id==it.id).cloned();
            let ok=match (action,refs.as_slice()) {
                ("attach",[it])=>topics.attach(name,it.clone(),flag,&now),
                ("review",[it])=>topics.review(name,it.clone(),&now),
                ("confirm",[a,b])=>topics.confirm(name,a.clone(),b.clone(),flag,&now),
                ("destination",[it])=>topics.may_tell(name,&(earlier.into(),later.into()),it,&now),
                ("dismiss",[it])=>{topics.dismiss(name,&it.version);true},
                ("undo",[])=>{topics.undo(name);true},
                ("remove",[])=>{topics.remove(name);true},
                ("remove",[it])=>{topics.take_out(name,it);true},
                ("suggest",[])=>{topics.suggest(name,flag);true},
                _=>false
            };
            ok.then(|| topics.written())
        }
        /// Oldest first, with the end index exclusive.
        pub fn recap_ranges(marks: Vec<RecapMark>, turns: bool, bookmarks: Vec<&str>, folds: Vec<Vec<String>>) -> Vec<RecapRange> {
            sections::sections(&read(marks), turns, &bookmarks.into_iter().collect(), &folds)
                .into_iter().map(|it|RecapRange{ first:it.from as u32, end:it.to as u32, count:it.count as u32, group:it.group }).collect()
        }
        pub fn recap_excerpt(marks: Vec<RecapMark>) -> RecapExcerpt {
            let marks=read(marks);
            let span=Section{from:0,to:marks.len(),count:marks.len(),group:0};
            let (first,last)=sections::quotes(&marks,&span);
            let reply=sections::reply(&marks,&span);
            RecapExcerpt{first:first.map(|i|i as u32), last:last.map(|i|i as u32), reply:reply.map(|i|i as u32)}
        }
        pub fn recap_chunks(marks: Vec<RecapMark>, ranges: Vec<RecapRange>) -> Vec<RecapChunk> {
            let ranges:Vec<_>=ranges.into_iter().map(|it|Section{from:it.first as usize,to:it.end as usize,count:it.count as usize,group:it.group}).collect();
            if ranges.iter().any(|it|it.from>it.to || it.to>marks.len()) {return Vec::new();}
            sections::chunks(&read(marks),&ranges).into_iter().map(|it|RecapChunk{section:it.section as u32,text:it.text,worth:it.worth}).collect()
        }
        pub fn recap_words(text: &str) -> Vec<String> {
            sections::words(text)
        }
        pub fn recap_folds(raw: &str) -> Vec<Vec<String>> {
            sections::folds(raw)
        }
        pub fn recap_folded(groups: Vec<Vec<String>>) -> String {
            sections::folds_written(&groups)
        }
        pub fn recap_takes(layout: &str, kind: &str) -> bool {
            Layout::read(layout).is_some_and(|it| it.takes(kind))
        }
        /// Apply a single edit to the original layout of a gesture.
        pub fn recap_layout(layout: &str, action: &str, key: &str, x: i64, y: i64, minimum: i64, options: &str) -> Option<String> {
            let mut page=Layout::read(layout)?;
            match action {
                "configure"=>page.configure(key, Options::read(&Json::read(options)?)),
                "remove"=>page.remove(key),
                "add"=>page.add(key),
                "move"=>page=page.shift(key,x,y),
                "reorder"=>page=page.reorder(key,y),
                "resize"=>page=page.resize(key,x,y,minimum),
                _=>{}
            }
            Some(page.written())
        }
    }
}
