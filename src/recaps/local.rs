//! The exact questions asked of a local model and how its answers are read.
use super::asked::{self, Kind};
use crate::text::{is_gap, units};
use crate::{calls, wire};

wire! {
    pub struct LocalQuestion {
        pub system:String,pub user:String,pub recap:bool,pub brief:bool,
    }
    pub struct LocalActivity {
        pub waiting:bool,pub resting:bool,pub count:u32,
    }
    pub struct LocalSettings {
        pub timeout:u32,pub poll:u32,pub show:u32,pub cache:u32,pub schema:String,
    }
}
const MESSAGE: &str = "Summarize the message below for me in one sentence of at most 25 words. Only use facts from the message. No preamble.";
const CHAT: &str = "Summarize the chat below for me in one sentence of at most 25 words. Each line is \"name: message\". Lines starting \"You:\" are mine; everyone else is someone else. Say who said what by name, and say plainly if anyone asked me for something. Only use facts from the chat. No preamble.";
const REPLY: &str = "Suggest three different short replies I could send next in the chat below, each at most 8 words, written casually like a text, in the chat's language. Each line is \"name: message\"; lines starting \"You:\" are mine. Reply to the newest messages from others. Do not start a reply with a name.";
const SCHEMA: &str = r#"{"type":"json_schema","json_schema":{"schema":{"type":"object","properties":{"replies":{"type":"array","items":{"type":"string","maxLength":60},"minItems":3,"maxItems":3}},"required":["replies"]}}}"#;

calls! {
    now {
        pub fn recap_local(kind:&str,text:&str,code:&str,language:&str,model:Option<&str>)->LocalQuestion{
            let lang=(!code.is_empty()).then_some((code,language));
            let summary=Kind::of(kind);
            let brief=summary==Some(Kind::Day) && model==Some("qwen25");
            let recap=matches!(summary,Some(Kind::Actions|Kind::Day|Kind::Section));
            let system=match summary{
                None=>REPLY.to_owned(),
                Some(_) if brief=>asked::in_brief(lang),
                Some(k) if recap=>asked::instructions(k,text,lang).unwrap_or_default(),
                Some(k)=>{
                    let prompt=if k==Kind::Message{MESSAGE}else{CHAT};
                    format!("{prompt} Write in {}.",asked::output(lang))
                }
            };
            let label=if summary==Some(Kind::Message){"Message"}else{"Chat"};
            LocalQuestion{system,user:format!("{label}:\n{text}"),recap,brief}
        }
        pub fn recap_local_result(answer:Option<&str>)->Option<String>{
            let raw=units::trim(answer?);
            let result=if raw.get(..8).is_some_and(|s|s.eq_ignore_ascii_case("summary:")){
                raw[8..].trim_start_matches(is_gap)
            }else{raw};
            (!result.is_empty()).then(||result.to_owned())
        }
        pub fn recap_local_settings()->LocalSettings {
            LocalSettings{timeout:20_000,poll:250,show:200_000,cache:200,schema:SCHEMA.into()}
        }
        pub fn recap_body(line:&str)->String{asked::body(line).to_owned()}
        pub fn recap_language(selected:&str,app:&str,available:Vec<&str>)->String{
            if selected=="app"{app}else if available.contains(&selected){selected}else{""}.to_owned()
        }
        pub fn recap_activity(active:bool,waiting:bool,queued:u32,preparing:u32)->LocalActivity{
            LocalActivity{waiting:!active && (waiting || (queued==0 && preparing>0)),resting:!active && !waiting && queued>0,count:queued.saturating_add(preparing)}
        }
        pub fn recap_model_state(supported:bool,installed:bool,downloading:bool,failed:bool,individual:bool)->String{
            if individual && !supported {"unsupported"}else if installed{"ready"}else if downloading{"downloading"}
            else if failed{"failed"}else if supported{"absent"}else{"unsupported"}.to_owned()
        }
        pub fn recap_read_unread(reading:bool,saved:bool,seen:bool,digest:bool,available:bool)->bool{
            !reading && !saved && (!seen || (digest && available))
        }
        pub fn recap_ignore(muted:bool,blocked:bool,people:Vec<bool>)->bool{ muted || blocked || people.as_slice()==[true] }
        pub fn recap_old_keys(names:Vec<&str>)->Vec<String>{
            names.into_iter().filter(|k|{
                if let Some(number)=k.strip_prefix("summary_"){
                    let s=units::trim(number);
                    return s.parse::<i64>().is_ok() || s.strip_prefix("0x").or_else(||s.strip_prefix("0X")).is_some_and(|v|u64::from_str_radix(v,16).is_ok());
                }
                ["tldr_summaries_","tldr_week_","map_summaries_"].iter().any(|prefix|k.starts_with(prefix))
            }).map(str::to_owned).collect()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::json::Json;
    #[test]
    fn original_questions_and_answers() {
        let data = Json::read(include_str!("../../vectors/recap_prompts_v1.json")).unwrap();
        for row in data.get("prompts").unwrap().list().unwrap() {
            let [kind, lang, answer] = row.list().unwrap() else { panic!() };
            let (code, name) = if lang.str().unwrap().ends_with("(es)") { ("es", "Español") } else { ("", "") };
            let request = recap_local(kind.str().unwrap(), "Jo: Hello", code, name, None);
            let answer = answer.list().unwrap();
            assert_eq!(request.system, answer[0].str().unwrap());
            assert_eq!(request.user, answer[1].str().unwrap());
            assert!(!request.recap && !request.brief);
        }
        let replies = recap_local("replies", "Jo: Hello", "", "", None);
        assert_eq!(replies.system, data.get("replies").unwrap().list().unwrap()[0].str().unwrap());
        assert_eq!(Json::read(SCHEMA).as_ref(), data.get("format"));
        for row in data.get("cleaned").unwrap().list().unwrap() {
            let [answer, result] = row.list().unwrap() else { panic!() };
            assert_eq!(recap_local_result(answer.str()).as_deref(), result.str());
        }
    }
    #[test]
    fn chooses_only_per_conversation_and_legacy_cache_names() {
        assert_eq!(
            recap_old_keys(vec!["summary_language", "summary_inbox_42", "summary_-7", "tldr_week_3", "summary_1.2", "map_summaries_a"]),
            ["summary_-7", "tldr_week_3", "map_summaries_a"]
        );
    }
}
