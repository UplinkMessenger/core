//! The list model used before a live book is available. Reuse the kept-log format and folder path rules.
use super::device::page_count;
use super::list::{self, Entry};
use crate::json::Json;
use crate::{calls, json, wire};

const CHECKS: usize = 256;
const CHECK_PAGE: u64 = 512 << 10;

wire! {
    /// The log fields surrounding the opaque operation. The trust index is the same as FileBelief's.
    pub struct FileLogEntry {
        pub seq: i64,
        pub by: String,
        pub at: i64,
        pub op: Option<String>,
        pub trust: u32,
        pub revision: Option<i64>,
        pub relay_revision: Option<i64>,
        pub hash: Option<String>,
        pub exact: bool,
    }
}

impl From<&Entry> for FileLogEntry {
    fn from(entry: &Entry) -> Self {
        Self {
            seq: entry.seq,
            by: entry.by.clone(),
            at: entry.at,
            op: entry.body.as_ref().map(ToString::to_string),
            trust: entry.trust as u32,
            revision: entry.revision,
            relay_revision: entry.relay_revision,
            hash: entry.hash.clone(),
            exact: entry.exact,
        }
    }
}

calls! {
    now {
        pub fn file_trust_index(code: Option<&str>) -> u32 {list::trust_of(code) as u32}
        pub fn file_trust_letter(index: u32) -> String {list::trust_letter(index).into()}
        pub fn file_read_log(text: &str) -> Option<FileLogEntry> {
            Some((&Entry::stored(&Json::read(text)?)?).into())
        }
        pub fn files_log_lines(entries: Vec<FileLogEntry>) -> Option<Vec<String>> {
            entries.iter().map(|it| Some(Entry::from_row(it)?.write().to_string())).collect()
        }
        /// A full repair or the metadata accompanying batches of restored entries.
        pub fn files_snapshot(entries: Vec<FileLogEntry>, strict: Option<i64>, info: Option<&str>) -> Option<String> {
            let log = entries.iter().map(|it| Some(Entry::from_row(it)?.write())).collect::<Option<Vec<_>>>()?;
            let info = match info { Some(s) => Some(Json::read(s)?), None => None };
            Some(json!({"log": Json::List(log)}).and("sa",strict).and("info",info).to_string())
        }
        pub fn file_check_window() -> u32 { CHECKS as u32 }
        pub fn file_check_count(lengths: Vec<u32>) -> u32 {page_count(lengths,CHECKS,CHECK_PAGE)}
        pub fn file_folder_names(path: Option<&str>) -> Vec<String> {
            path.filter(|v| !v.is_empty()).map(|v| v.split('/').map(String::from).collect()).unwrap_or_default()
        }
        pub fn file_folder_parent(path: &str) -> Option<String> {list::parent(path).map(String::from)}
        pub fn file_folder_name(path: &str) -> String {list::own_name(path).into()}
        pub fn file_folder_line(path: &str) -> Vec<String> {
            if path.is_empty() {return Vec::new()}
            path.match_indices('/').map(|(i,_)|path[..i].to_owned()).chain(std::iter::once(path.into())).collect()
        }
        pub fn file_in_folder(folder: Option<&str>, path: &str) -> bool {
            folder.is_some_and(|f| list::is_in(f,path))
        }
        pub fn file_join_folder(parent: Option<&str>, name: &str) -> Option<String> {list::join(parent,name)}
        /// Insertion order is significant. Include a file directly inside this folder, never the folder itself.
        pub fn files_under(folders: Vec<Option<&str>>, path: &str, directories: bool) -> Vec<u32> {
            folders.into_iter().enumerate().filter_map(|(i,folder)| {
                (file_in_folder(folder,path) && (!directories || folder != Some(path))).then_some(i as u32)
            }).collect()
        }
        pub fn file_sort_index(name: Option<&str>) -> u32 {
            list::Sort::named(name.unwrap_or_default()) as u32
        }
    }
}
