//! Remote relay management. The relay host owns the files and signing key.
use crate::crypto::{name_of, sha256, verify};
use crate::files::{hex, is_hex, unhex};
use crate::json::Json;
use crate::relays::address::{escaped, read_query};
use crate::text::{base64, is_gap, units};
use crate::{calls, json, wire};

const LETTERS: &str = "0123456789ABCDEFGHJKMNPQRSTVWXYZ";
const WINDOW: u64 = 300_000;
const OPS: [&str; 7] = ["pair", "get-limits", "set-limits", "stats", "pause", "resume", "set-grants"];

wire! {
    pub struct HostingPair {
        pub relay: String,
        pub code: String,
    }
    pub struct HostingAttempt {
        pub accepted: bool,
        pub keep: Option<String>,
    }
    pub struct HostingCommand {
        pub relay:String,
        pub op:String,
        pub body:String,
        pub by:String,
        pub key:String,
        pub at:i64,
        pub nonce:String,
    }
    pub struct HostingReply {
        pub relay:String,
        pub op:String,
        pub body:String,
        pub ok:bool,
        pub error:Option<String>,
        pub key:String,
        pub at:i64,
        pub nonce:String,
    }
    pub struct HostingMessage {
        pub unsigned:String,
        pub words:Vec<u8>,
    }
    pub struct HostResponse {
        pub ok:bool,
        pub body:String,
        pub error:Option<String>,
    }
    pub struct HostingDevice {
        pub id:String,
        pub key:String,
        pub name:String,
        pub since:i64,
    }
}

fn normal(typed: &str) -> String {
    typed
        .to_uppercase()
        .chars()
        .filter(|c| *c != '-' && !is_gap(*c))
        .map(|c| match c {
            'O' => '0',
            'I' | 'L' => '1',
            _ => c,
        })
        .collect()
}

fn query(link: &str) -> Option<std::collections::HashMap<String, String>> {
    let (where_, parameters) = units::trim(link).split_once('?')?;
    if !where_.trim_end_matches('/').eq_ignore_ascii_case("ghostmsg://relay-pair") {
        return None;
    }
    read_query(parameters.split('#').next()?)
}

fn pairing(link: &str) -> Option<HostingPair> {
    let (relay, code) = if let Some(mut q) = query(link) {
        (q.remove("r")?.to_lowercase(), normal(&q.remove("c")?))
    } else {
        let (id, code) = units::trim(link).split_once(is_gap)?;
        (id.to_lowercase(), normal(code))
    };
    if !is_hex(&relay, 32) || code.len() != 12 || !code.chars().all(|c| LETTERS.contains(c)) {
        return None;
    }
    Some(HostingPair { relay, code })
}

fn digest(salt: &str, code: &str) -> String {
    hex(&sha256(format!("{salt}|{}", normal(code)).as_bytes()))
}

fn attempt(record: &str, code: Option<&str>, now: i64) -> Option<HostingAttempt> {
    let item = Json::read(record)?;
    if !item.get("v")?.is_one() {
        return None;
    }
    let salt = item.get_str("salt")?;
    let hash = item.get_str("hash")?;
    let used = item.get("tries")?.whole()?;
    let until = item.get("until")?.whole()?;
    if now > until || used >= 5 {
        return Some(HostingAttempt { accepted: false, keep: None });
    }
    let Some(code) = code else { return Some(HostingAttempt { accepted: false, keep: Some(record.to_owned()) }) };
    let accepted = digest(salt, code) == hash;
    let keep = if accepted || used >= 4 {
        None
    } else {
        let mut m = item.into_map();
        m.set("tries", used + 1);
        Some(Json::from(m).to_string())
    };
    Some(HostingAttempt { accepted, keep })
}

fn device(j: &Json) -> Option<HostingDevice> {
    let id = j.get_text("id")?;
    let key = j.get_text("key")?;
    if name_of(&unhex(&key)?)? != id {
        return None;
    }
    Some(HostingDevice { id, key, name: j.get_text("name").unwrap_or_default(), since: j.get("at").and_then(Json::whole).unwrap_or(0) })
}

fn devices(raw: &str) -> Option<Vec<HostingDevice>> {
    let item = Json::read(raw)?;
    if !item.get("v")?.is_one() {
        return None;
    }
    Some(item.get("managers")?.list()?.iter().take(8).filter_map(device).collect())
}

fn message(j: Json) -> HostingMessage {
    HostingMessage { unsigned: j.to_string(), words: j.sorted().to_string().into_bytes() }
}

fn object(s: &str) -> Option<Json> {
    Json::read(s).filter(|j| j.map().is_some())
}

fn check(raw: &str, relay: &str, nonce: Option<&str>, now: i64) -> Result<(), &'static str> {
    let j = Json::read(raw).unwrap_or(Json::Null);
    let tag = j.get_str("t").unwrap_or_default();
    let version = j.get("v").is_some_and(Json::is_one);
    let key = j.get_str("key").and_then(unhex);
    let signer = key.as_deref().and_then(name_of);
    if let Some(nonce) = nonce {
        if tag != "manage-said" || !version {
            return Err("not an answer");
        }
        if j.get_str("relay") != Some(relay) || j.get_str("n") != Some(nonce) {
            return Err("not this answer");
        }
        if signer.as_deref() != Some(relay) {
            return Err("not the relay's key");
        }
    } else {
        if tag != "manage" || !version {
            return Err("not a request");
        }
        if j.get_str("relay") != Some(relay) {
            return Err("for another relay");
        }
        if !j.get_str("op").is_some_and(|op| OPS.contains(&op)) {
            return Err("unknown op");
        }
        if j.get("body").and_then(Json::map).is_none() {
            return Err("no body");
        }
        let by = j.get_str("by").ok_or("not a request")?;
        let at = j.get("at").and_then(Json::real).ok_or("not a request")?;
        if j.get_str("key").is_none() || j.get_str("n").is_none_or(|n| n.is_empty() || n.encode_utf16().count() > 64) {
            return Err("not a request");
        }
        if signer.as_deref() != Some(by) {
            return Err("key is not by");
        }
        if (now as f64 - at).abs() > WINDOW as f64 {
            return Err("stale");
        }
    }
    let sig = base64::decode(j.get_str("sig").ok_or("unsigned")?).ok_or("bad signature")?;
    let mut data = j.into_map();
    data.remove("sig");
    if verify(&key.ok_or("unsigned")?, Json::from(data).sorted().to_string().as_bytes(), &sig) { Ok(()) } else { Err("bad signature") }
}

calls! {
    now {
        pub fn hosting_code(typed:&str)->String {normal(typed)}
        pub fn hosting_pair(link:&str)->Option<HostingPair>{pairing(link)}
        pub fn hosting_via(link:&str)->Option<String>{
            query(link)?.remove("v").filter(|v|v.strip_prefix("ws://").or_else(||v.strip_prefix("wss://")).is_some_and(|s|!s.is_empty()&&!s.contains(is_gap)))
        }
        pub fn hosting_link(relay:&str,code:&str,via:&str)->String {
            let mut link=format!("ghostmsg://relay-pair?r={relay}&c={}",normal(code));
            if !via.is_empty() {link.push_str("&v=");link.push_str(&escaped(via));}
            link
        }
        pub fn hosting_pair_record(salt:&str,code:&str,now:i64)->String {
            json!({"v":1,"salt":salt,"hash":digest(salt,code),"until":now.saturating_add(1_800_000),"tries":0}).to_string()
        }
        pub fn hosting_attempt(record:&str,code:Option<&str>,now:i64)->Option<HostingAttempt>{ attempt(record,code,now) }
        pub fn hosting_devices(record:&str)->Vec<HostingDevice>{devices(record).unwrap_or_default()}
        pub fn hosting_managers(record:&str,add:Option<HostingDevice>,remove:Option<&str>)->Option<String>{
            let mut entries=devices(record).unwrap_or_default();
            if let Some(prefix)=remove.filter(|s|s.len()>=6) {
                let prefix=prefix.to_lowercase();
                entries.retain(|d|!d.id.starts_with(&prefix));
            }
            if let Some(dev)=add {
                if name_of(&unhex(&dev.key)?)?!=dev.id {return None}
                entries.retain(|d|d.id!=dev.id);
                if entries.len()>=8 {return None}
                entries.push(dev);
            }
            let all=entries.into_iter().map(|d|json!({"id":d.id,"key":d.key,"name":d.name,"at":d.since})).collect::<Vec<_>>();
            Some(json!({"v":1,"managers":all}).to_string())
        }
        /// The signer's public details go in the packet. Only the bytes to sign leave the device core.
        pub fn hosting_request(input:HostingCommand)->Option<HostingMessage> {
            let body=object(&input.body)?;
            Some(message(json!({"t":"manage","v":1,"relay":input.relay,"op":input.op,"body":body,
                "by":input.by,"key":input.key,"at":input.at,"n":input.nonce})))
        }
        pub fn hosting_answer(input:HostingReply)->Option<HostingMessage> {
            let body=object(&input.body)?;
            let mut j=json!({"t":"manage-said","v":1,"relay":input.relay,"op":input.op,"n":input.nonce,"ok":input.ok,"body":body}).into_map();
            if let Some(why)=input.error{j.set("err",why);}
            j.set("at",input.at);
            j.set("key",input.key);
            Some(message(Json::from(j)))
        }
        pub fn hosting_check(text:&str, relay:&str, nonce:Option<&str>, now:i64)->Option<String>{
            check(text,relay,nonce,now).err().map(String::from)
        }
        pub fn hosting_canonical(text:&str)->Option<Vec<u8>>{Some(Json::read(text)?.sorted().to_string().into_bytes())}
        pub fn hosting_other_hub(via:&str,own:Option<&str>)->Option<String>{
            if via.is_empty(){return None}
            let key=|s:&str|crate::relays::address::canonical(s).unwrap_or_else(||s.to_owned());
            let target=key(via);
            if own.map(key).as_ref()==Some(&target){None}else{Some(target)}
        }
        pub fn hosting_envelope(relay:&str,request:&str)->Option<String>{
            let request=object(request)?;
            Some(json!({"dir":"relay-manage","relay":relay,"m":request}).to_string())
        }
        pub fn hosting_matched(text:&str,relay:&str,nonce:&str)->bool{
            let Some(m)=object(text) else{return false};
            if m.get_str("dir")!=Some("relay-manage")||m.get_str("relay")!=Some(relay){return false}
            match m.get("a"){
                Some(a) if !a.is_null()=>a.get_str("n")==Some(nonce),
                _=>m.get("ok").and_then(Json::bool)==Some(false)
            }
        }
        pub fn hosting_response(text:&str,relay:&str,nonce:&str)->Option<HostResponse>{
            let envelope=object(text)?;
            let answer=envelope.get("a")?;
            check(&answer.to_string(),relay,Some(nonce),0).ok()?;
            let body=answer.get("body").filter(|b|b.map().is_some()).map(ToString::to_string).unwrap_or_else(||"{}".to_owned());
            Some(HostResponse{ok:answer.get("ok").and_then(Json::bool)==Some(true),body,error:answer.get_text("err")})
        }
        pub fn hosting_grants(text:&str)->Option<String>{
            let j=object(text)?;
            let grants=j.get("grants")?.list()?;
            if grants.len()>32{return None}
            let valid=grants.iter().filter(|g|g.map().is_some()).cloned().collect::<Vec<_>>();
            let keeper=j.get("keeper").filter(|k|k.get_str("t")==Some("relay-keeper") && k.to_string().encode_utf16().count()<=1024);
            Some(json!({"grants":valid}).and("keeper",keeper.cloned()).to_string())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn typed_and_linked_pairs_agree() {
        let id = "ab".repeat(16);
        let code = "O1IL-2345-abcd";
        let a = pairing(&format!("{id} {code}")).unwrap();
        let b = pairing(&format!("ghostmsg://relay-pair?r={id}&c={code}")).unwrap();
        assert_eq!(a.code, "01112345ABCD");
        assert_eq!(b.code, a.code);
        assert!(pairing(&format!("{id} 0000-0000-000U")).is_none());
    }
    #[test]
    fn correct_code_spends_the_record_and_expiry_is_inclusive() {
        let j = json!({"v":1,"salt":"s","hash":digest("s","TEST"),"until":100,"tries":0}).to_string();
        let good = attempt(&j, Some("TEST"), 100).unwrap();
        assert!(good.accepted && good.keep.is_none());
        let late = attempt(&j, Some("TEST"), 101).unwrap();
        assert!(!late.accepted && late.keep.is_none());
        assert!(attempt(&j, None, 100).unwrap().keep.is_some());
    }
}
