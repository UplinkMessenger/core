//! The helper programs, fetched as a network is first switched on. What each must be is written into this build of the app:
//! only a file of that size and SHA-256 is ever run, wherever it came from. One that is here already is checked before every
//! start as well, since any program of the person's can write to where it is kept.
//!
//! Whoever runs this fetches, reads and moves the files: each [`HelperStep`] is done and then told of.
use crate::{names, wire};
use std::collections::{BTreeMap, VecDeque};

wire! {
    /// What a helper must be in this build.
    pub struct HelperPin {
        /// What its file is called.
        pub file: String,
        /// The version of its source it was built from.
        pub version: String,
        pub sha: String,
        pub bytes: i64,
    }

    /// One thing to be done with a helper's file.
    pub struct HelperStep {
        pub name: String,
        pub task: HelperTask,
        /// Where the file is kept, in the folder of the helpers, and where it is fetched from, under the address of them:
        /// `<name>/<sha>/<file>`. While it comes in, and until it was checked, it is there with `.part` behind its name.
        pub place: String,
        /// How many bytes it has. No more than that is taken.
        pub bytes: i64,
    }
}

names! {
    pub enum HelperTask {
        /// Bring it down, going on from the part that is there. Told by [`Store::fetched`].
        Fetch,
        /// Say how large the part is, and its SHA-256. Told by [`Store::checked`].
        CheckPart,
        /// The same for the file that is here.
        Check,
        /// Make the part a program that can be run, and only then give it its own name. Told by [`Store::placed`].
        Place,
        /// Delete the part: it is not the file.
        DropPart,
        /// Delete the file: it is not what it was.
        Drop,
        /// Delete the folders of this helper but the one of `place`: they are of other versions.
        DropOthers,
        /// Delete `place`, the whole folder of this helper.
        Clear,
    }

    /// Why a helper is not here.
    pub enum HelperFault {
        /// It could not be brought down, or not be kept.
        Unreached,
        /// What came is not the file this build asks for.
        WrongFile,
    }
}

/// The helpers of this build for this kind of device.
#[derive(Default)]
pub struct Store {
    pins: BTreeMap<String, HelperPin>,
    /// Those that are on their way: what is being done, and how many bytes are here.
    going: BTreeMap<String, (HelperTask, i64)>,
    faults: BTreeMap<String, HelperFault>,
    /// What is to be done, in this order. Whoever takes a step leaves the others.
    pub steps: VecDeque<HelperStep>,
    /// What came of each that was wanted: where it is, or none. It may be started at once.
    pub ready: Vec<(String, Option<String>)>,
}

impl HelperPin {
    /// `<name>:<file>:<version>:<sha>:<bytes>`, as a release names it to the build.
    fn read(words: &str) -> Option<(String, Self)> {
        let [name, file, version, sha, bytes] = words.split(':').collect::<Vec<_>>().try_into().ok()?;
        let is_hex = |it: &str, long: usize| it.len() == long && it.bytes().all(|it| matches!(it, b'0'..=b'9' | b'a'..=b'f'));
        let is_name = !name.is_empty() && name.bytes().all(|it| it.is_ascii_lowercase());
        // It is a file in the folder it is put in, and nowhere else.
        let is_file = file.starts_with(|it: char| it.is_ascii_lowercase())
            && file.bytes().all(|it| it.is_ascii_lowercase() || it.is_ascii_digit() || matches!(it, b'-' | b'.'));
        let bytes = Some(bytes).filter(|it| it.bytes().all(|it| it.is_ascii_digit())).and_then(|it| it.parse().ok()).filter(|it| *it > 0)?;
        let is_one = is_name && is_file && is_hex(version, 12) && is_hex(sha, 64);
        is_one.then(|| (name.into(), Self { file: file.into(), version: version.into(), sha: sha.into(), bytes }))
    }
}

impl Store {
    /// `pins`: those of this kind of device, with commas between them. Anything else among them is left out.
    pub fn new(pins: &str) -> Self {
        Self { pins: pins.split(',').filter_map(HelperPin::read).collect(), ..Self::default() }
    }
    /// What a helper must be here. None where this build has none for this device, and the network can't be switched on.
    pub fn pin(&self, name: &str) -> Option<&HelperPin> {
        self.pins.get(name)
    }
    /// Where its file is once it is here.
    pub fn place(&self, name: &str) -> Option<String> {
        self.pin(name).map(|it| format!("{name}/{}/{}", it.sha, it.file))
    }
    pub fn fault(&self, name: &str) -> Option<HelperFault> {
        self.faults.get(name).copied()
    }
    /// How much of it is here, from 0 to 1. None while it is not being fetched.
    pub fn part(&self, name: &str) -> Option<f64> {
        let (task, got) = self.going.get(name)?;
        let all = self.pin(name)?.bytes;
        (*task != HelperTask::Check).then(|| (*got as f64 / all as f64).clamp(0.0, 1.0))
    }

    /// A helper is to be started. `size` is how large its file is here, if it is. What comes of it stands in
    /// [`Store::ready`]; asked for again meanwhile, it is the same one that is waited for.
    pub fn want(&mut self, name: &str, size: Option<i64>) {
        let Some(bytes) = self.pin(name).map(|it| it.bytes) else { return self.ready.push((name.into(), None)) };
        if !self.going.contains_key(name) {
            self.faults.remove(name);
            self.step(name, if size == Some(bytes) { HelperTask::Check } else { HelperTask::Fetch });
        }
    }
    /// So many bytes of it are here.
    pub fn came(&mut self, name: &str, got: i64) {
        if let Some((HelperTask::Fetch, here)) = self.going.get_mut(name) {
            *here = got;
        }
    }
    pub fn fetched(&mut self, name: &str, is_here: bool) {
        match self.is_at(name, HelperTask::Fetch) {
            true if is_here => self.step(name, HelperTask::CheckPart),
            true => self.failed(name, HelperFault::Unreached),
            false => {}
        }
    }
    pub fn checked(&mut self, name: &str, size: i64, sha: &str) {
        let is_it = self.pin(name).is_some_and(|it| it.bytes == size && it.sha == sha);
        match (self.going.get(name).map(|it| it.0), is_it) {
            (Some(HelperTask::Check), true) => self.done(name),
            (Some(HelperTask::Check), false) => {
                self.also(name, HelperTask::Drop);
                self.step(name, HelperTask::Fetch);
            }
            (Some(HelperTask::CheckPart), true) => self.step(name, HelperTask::Place),
            // The next try begins anew, and not from this.
            (Some(HelperTask::CheckPart), false) => {
                self.also(name, HelperTask::DropPart);
                self.failed(name, HelperFault::WrongFile);
            }
            _ => {}
        }
    }
    pub fn placed(&mut self, name: &str, is_there: bool) {
        match self.is_at(name, HelperTask::Place) {
            true if is_there => {
                self.also(name, HelperTask::DropOthers);
                self.done(name);
            }
            true => self.failed(name, HelperFault::Unreached),
            false => {}
        }
    }

    /// It is waited for no longer. Whatever is under way with its file is to stop, and what is said of it is for nothing.
    pub fn cancel(&mut self, name: &str) {
        if self.going.remove(name).is_some() {
            self.steps.retain(|it| it.name != name);
            self.ready.push((name.into(), None));
        }
    }
    /// Whether it is being brought down still.
    pub fn is_wanted(&self, name: &str) -> bool {
        self.going.contains_key(name)
    }
    /// Its network was switched off, and nothing else runs it.
    pub fn forget(&mut self, name: &str) {
        self.cancel(name);
        self.faults.remove(name);
        self.steps.push_back(HelperStep { name: name.into(), task: HelperTask::Clear, place: name.into(), bytes: 0 });
    }

    fn is_at(&self, name: &str, task: HelperTask) -> bool {
        self.going.get(name).is_some_and(|it| it.0 == task)
    }
    fn step(&mut self, name: &str, task: HelperTask) {
        self.going.entry(name.into()).or_insert((task, 0)).0 = task;
        self.also(name, task);
    }
    fn also(&mut self, name: &str, task: HelperTask) {
        if let (Some(place), Some(bytes)) = (self.place(name), self.pin(name).map(|it| it.bytes)) {
            self.steps.push_back(HelperStep { name: name.into(), task, place, bytes });
        }
    }
    fn done(&mut self, name: &str) {
        self.going.remove(name);
        self.ready.push((name.into(), self.place(name)));
    }
    fn failed(&mut self, name: &str, why: HelperFault) {
        self.going.remove(name);
        self.faults.insert(name.into(), why);
        self.ready.push((name.into(), None));
    }
}
