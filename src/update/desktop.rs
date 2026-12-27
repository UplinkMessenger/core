//! Desktop installer policy. Paths returned to the host are names under the
//! host's cache. Cleanup only refers to entries the host enumerated itself.
use super::{MAX_FILE, plan::FEED_MAX};
use crate::text::units;
use crate::{calls, names, wire};

names! {
    pub enum DeskFeed { Read, Absent, Rejected, TooLong }
    pub enum DeskTransfer { Verify, Cached, Incremental, Ranges, Sequential, Complete }
    pub enum DeskPackage { Size, Hash, Discard, Accepted }
    pub enum DeskDeb { Launch, Cancelled, Failed }
    pub enum DeskLayout { Deb, Probe, Folder, ReadOnly }
}
wire! {
    pub struct DeskConfig {
        pub feed:String,
        pub restart:bool,
    }
    pub struct DeskEntry {
        pub path:String,
        pub file:bool,
        pub bytes:Option<i64>,
        pub modified:Option<i64>,
    }
    pub struct DeskCache {
        pub discard:Vec<u32>,
        pub bases:Vec<u32>,
    }
    pub struct DeskProgress {
        pub fraction:f64,
        pub announce:bool,
    }
}

fn package_name(name: &str, build: i64) -> String {
    let name = if name.is_empty() { "update" } else { name };
    match name.rfind('.') {
        Some(dot) if dot > 0 => format!("{}-{build}{}", &name[..dot], &name[dot..]),
        _ => format!("{name}-{build}"),
    }
}

fn cache(entries: Vec<DeskEntry>, keep: &str, prune: bool) -> DeskCache {
    let mut discard = vec![];
    let mut bases = vec![];
    for (i, e) in entries.iter().enumerate() {
        if prune {
            if e.path != keep {
                discard.push(i as u32);
            }
        } else if !e.file || e.path.ends_with(".part") {
            discard.push(i as u32);
        } else if e.path != keep && e.bytes.is_some_and(|b| (1..=MAX_FILE as i64).contains(&b)) {
            bases.push(i as u32);
        }
    }
    // Unreadable timestamps compare equal in the old adapter. Keep their
    // enumeration position rather than inventing a date.
    for group in bases.split_mut(|i| entries[*i as usize].modified.is_none()) {
        group.sort_by_key(|i| std::cmp::Reverse(entries[*i as usize].modified));
    }
    bases.truncate(2);
    DeskCache { discard, bases }
}

fn windows_dir(root: &str, exe: &str, build: i64) -> Option<String> {
    if build <= 0 || root.is_empty() {
        return None;
    }
    let home = format!("{root}\\Programs\\Ghost Messaging\\").to_lowercase();
    exe.to_lowercase().starts_with(&home).then(|| format!("{root}\\Ghost Messaging\\updates"))
}

fn apt(path: &str) -> String {
    let clean = !path.is_empty() && path.bytes().all(|b| b.is_ascii_alphanumeric() || b"._-/".contains(&b));
    let arg = if clean { path.to_owned() } else { format!("'{}'", path.replace('\'', "'\\''")) };
    format!("sudo apt install {arg}")
}

calls! {
    now {
        pub fn update_desktop_config(disabled:bool,setting:&str,valid:bool,fallback:&str,restart:&str)->Option<DeskConfig>{
            let value=units::trim(setting);
            if disabled || value=="off" {return None}
            Some(DeskConfig{feed:if valid {value} else {fallback}.to_owned(),restart:restart=="now"})
        }
        pub fn update_desktop_feed(status:i64,bytes:i64)->DeskFeed {
            match status {404=>DeskFeed::Absent,200 if bytes>FEED_MAX as i64=>DeskFeed::TooLong,200=>DeskFeed::Read,_=>DeskFeed::Rejected}
        }
        pub fn update_desktop_name(name:&str,build:i64)->String {package_name(name,build)}
        pub fn update_desktop_cache(entries:Vec<DeskEntry>,keep:&str,prune:bool)->DeskCache {cache(entries,keep,prune)}
        pub fn update_desktop_progress(got:i64,bytes:i64,said:f64)->DeskProgress{
            let fraction=got as f64/bytes as f64;
            DeskProgress{fraction,announce:fraction-said>=0.01}
        }
        pub fn update_desktop_transfer(found:Option<i64>,bytes:i64,matching:Option<bool>,chunks:bool,bases:bool,assembled:Option<bool>,no_ranges:bool)->DeskTransfer{
            use DeskTransfer::*;
            if let Some(done)=assembled {
                return if done {Complete}else if no_ranges{Sequential}else{Ranges}
            }
            if found==Some(bytes) {
                match matching {None=>return Verify,Some(true)=>return Cached,Some(false)=>{}}
            }
            if chunks && bases {Incremental} else {Ranges}
        }
        pub fn update_desktop_package(size:Option<i64>,bytes:i64,expected:&str,digest:Option<&str>)->DeskPackage{
            if size!=Some(bytes){return DeskPackage::Size}
            match digest {None=>DeskPackage::Hash,Some(actual) if actual==expected.to_lowercase()=>DeskPackage::Accepted,_=>DeskPackage::Discard}
        }
        pub fn update_windows_dir(root:&str,exe:&str,build:i64)->Option<String>{windows_dir(root,exe,build)}
        pub fn update_linux_layout(exe:&str,writable:Option<bool>)->DeskLayout {
            if exe.starts_with("/opt/ghost-messaging/"){return DeskLayout::Deb}
            match writable {Some(true)=>DeskLayout::Folder,Some(false)=>DeskLayout::ReadOnly,None=>DeskLayout::Probe}
        }
        pub fn update_linux_dir(cache:&str,home:&str,build:i64)->Option<String>{
            if build<=0 {return None}
            let base=if cache.is_empty(){format!("{home}/.cache")}else{cache.to_owned()};
            Some(format!("{base}/ghost-messaging/updates"))
        }
        pub fn update_apt_command(path:&str)->String{apt(path)}
        pub fn update_install_args(tool:&str,path:&str)->Vec<String>{vec![tool.into(),"/usr/bin/apt-get".into(),"install".into(),"-y".into(),path.into()]}
        pub fn update_deb_result(code:i64)->DeskDeb{
            match code {0=>DeskDeb::Launch,126=>DeskDeb::Cancelled,_=>DeskDeb::Failed}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::json::Json;
    #[test]
    fn platform_hosts_match_dart() {
        let rows = Json::read(include_str!("../../vectors/desktop_install_v1.json")).unwrap();
        for (i, row) in rows.list().unwrap().iter().enumerate() {
            let r = row.list().unwrap();
            let input = r[0].str().unwrap();
            match i {
                0..=4 => {
                    assert_eq!(apt(input), r[1].str().unwrap());
                    assert_eq!(
                        update_install_args("/usr/bin/pkexec", input),
                        r[2].list().unwrap().iter().map(|s| s.str().unwrap()).collect::<Vec<_>>()
                    );
                }
                5..=10 => {
                    assert_eq!(windows_dir(input, r"c:\users\one\Programs\Ghost Messaging\uplink.exe", r[1].int().unwrap()).as_deref(), r[2].str())
                }
                11..=12 => assert_eq!(update_linux_dir(input, "/tmp/home", 2).as_deref(), r[3].str()),
                _ => {
                    let choice = update_desktop_config(false, input, input.starts_with("http"), r[1].str().unwrap_or_default(), "now");
                    assert_eq!(choice.as_ref().map(|c| c.feed.as_str()), r[1].str());
                    assert_eq!(choice.map(|c| c.restart), r[2].bool());
                }
            }
        }
    }
    #[test]
    fn retain_two_latest_bases_and_verify_first() {
        let entry = |s: &str, t: i64| DeskEntry { path: s.into(), file: true, bytes: Some(11), modified: Some(t) };
        let c = cache(vec![entry("a", 1), entry("b", 3), entry("c", 2), entry("z.part", 5), entry("keep", 9)], "keep", false);
        assert_eq!(c.discard, [3]);
        assert_eq!(c.bases, [1, 2]);
        assert_eq!(package_name("app.tar.gz", 4), "app.tar-4.gz");
        assert!(matches!(update_desktop_transfer(Some(11), 11, None, true, true, None, false), DeskTransfer::Verify));
        assert!(matches!(update_desktop_transfer(Some(11), 11, Some(false), true, true, None, false), DeskTransfer::Incremental));
        assert!(matches!(update_desktop_transfer(None, 11, None, true, true, Some(false), true), DeskTransfer::Sequential));
        assert!(matches!(update_desktop_package(Some(11), 11, "ab", Some("ac")), DeskPackage::Discard));
    }
}
