//! A person's own files go over to the drive of their new keys: each folder, then each file; one is taken off the old drive
//! only once the new one has it, so that a run cut off at any point loses nothing.
use crate::json;
use crate::json::{Json, Map};

#[derive(Clone, Debug, PartialEq)]
pub struct File {
    pub id: String,
    pub name: String,
    pub folder: Option<String>,
    pub size: i64,
}

impl File {
    fn folder_name(&self) -> &str {
        self.folder.as_deref().unwrap_or_default()
    }
}

/// What is on a drive.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Drive {
    pub files: Vec<File>,
    pub folders: Vec<String>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Do {
    /// Make this folder on the new drive.
    Folder(String),
    /// Put this file of the old drive on the new one, and say so to [`Going::is_going`] once it is on its way.
    Copy(String),
    /// Take this file off the old drive, and say so to [`Going::is_gone`] once it is.
    Delete(String),
}

/// How far that is, as it is kept.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Going {
    /// The files on their way, and those that are over and gone from the old drive.
    going: Vec<String>,
    gone: Vec<String>,
    of: usize,
    is_done: bool,
}

impl Going {
    pub fn read(kept: &Json) -> Self {
        let list = |key: &str| kept.get(key).and_then(Json::list).unwrap_or_default().iter().filter_map(Json::str).map(Into::into).collect();
        let number = kept.get("of").and_then(Json::int).and_then(|it| usize::try_from(it).ok());
        Self { going: list("q"), gone: list("gone"), of: number.unwrap_or(0), is_done: kept.get("done").and_then(Json::bool) == Some(true) }
    }
    pub fn to_json(&self) -> Map {
        let list = |all: &[String]| Json::List(all.iter().map(|it| it.as_str().into()).collect());
        let mut all = json!({"of": self.of as i64, "q": list(&self.going), "gone": list(&self.gone), "copied": self.gone.len() as i64}).into_map();
        if self.is_done {
            all.set("done", true);
        }
        all
    }

    /// What is to be done next, of both drives as they are now. Not to be asked where one of them couldn't be read.
    pub fn next(&mut self, old: &Drive, new: &Drive) -> Vec<Do> {
        self.of = old.files.len() + self.gone.len();
        // The outer folders before those in them.
        let mut folders: Vec<_> = old.folders.iter().filter(|it| !new.folders.contains(it)).collect();
        folders.sort_by_key(|it| it.matches('/').count());
        // Two that look alike may be two files: each is there only once there are as many as here.
        let alike = |all: &Drive, file: &File| {
            all.files.iter().filter(|it| (&it.name, it.size, it.folder_name()) == (&file.name, file.size, file.folder_name())).count()
        };
        let is_there = |file: &File| alike(new, file) >= alike(old, file);
        let step = |file: &File| match is_there(file) {
            true => Some(Do::Delete(file.id.clone())),
            false => Some(Do::Copy(file.id.clone())).filter(|_| !self.going.contains(&file.id)),
        };
        folders.into_iter().cloned().map(Do::Folder).chain(old.files.iter().filter_map(step)).collect()
    }
    pub fn is_going(&mut self, file: &str) {
        self.going.push(file.into());
    }
    pub fn is_gone(&mut self, file: &str) {
        self.gone.push(file.into());
    }

    /// Whether everything is over, once what there was to do was done. `old`: the drive as it was before that.
    pub fn is_over(&mut self, old: &Drive) -> bool {
        let is_over = old.files.iter().all(|it| self.gone.contains(&it.id));
        self.is_done |= is_over;
        is_over
    }
}

crate::wire! {
    pub struct RecoveryFile {
        pub id: String, pub name: String, pub folder: Option<String>, pub size: i64,
    }
    pub struct RecoveryDrive {
        pub files: Vec<RecoveryFile>, pub folders: Vec<String>,
    }
    pub struct RecoveryFiles {
        pub folders: Vec<String>, pub copy: Vec<String>, pub delete: Vec<String>,
    }
    pub struct RecoveryCopied {
        pub kept: String, pub done: bool,
    }
}

impl RecoveryDrive {
    fn drive(self) -> Drive {
        let files = self.files.into_iter().map(|it| File { id: it.id, name: it.name, folder: it.folder, size: it.size }).collect();
        Drive { files, folders: self.folders }
    }
}

crate::calls! {
    now {
        pub fn recovery_files(kept: &str, old: RecoveryDrive, next: RecoveryDrive) -> RecoveryFiles {
            let mut it = Going::read(&Json::read(kept).unwrap_or_default());
            let mut result = RecoveryFiles { folders: vec![], copy: vec![], delete: vec![] };
            for step in it.next(&old.drive(), &next.drive()) {
                match step {
                    Do::Folder(name) => result.folders.push(name),
                    Do::Copy(id) => result.copy.push(id),
                    Do::Delete(id) => result.delete.push(id),
                }
            }
            result
        }
        pub fn recovery_copied(kept: &str, old: RecoveryDrive, queued: Vec<&str>, gone: Vec<&str>) -> RecoveryCopied {
            let mut it = Going::read(&Json::read(kept).unwrap_or_default());
            let old = old.drive();
            it.of = old.files.len() + it.gone.len();
            for id in queued { it.is_going(id); }
            for id in gone { it.is_gone(id); }
            let done = it.is_over(&old);
            RecoveryCopied { kept: Json::from(it.to_json()).to_string(), done }
        }
    }
}
