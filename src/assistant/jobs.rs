//! The things a computer does for a task. The number belongs to a single step, so an answer abandoned for a new one
//! cannot be taken for it.
use super::Assistant;
use super::desk::{Brought, Desk, Job, Kept};
use super::dm::Chat;
use super::engine::{finish, room};
use super::run::{Do, End};
use super::setup::Setup;
use crate::json::Json;
use crate::running::Core;
use crate::{calls, names, wire};
use std::collections::BTreeMap;

names! {
    pub enum TaskStep { Begin, Bring, Keep, Close, Ask, LetGo, Save, Command, Restart, Interrupt, Edit, Browse, SendFiles, Over }
    pub enum TaskEnd { Said, Stopped, AtBudget, AtSteps, Declined, NoKey, WrongKey, KeyRefused, NoCredit, Unreached, Unreadable, Refused }
}
wire! {
    pub struct TaskStepId {
        pub who: Assistant,
        pub task: String,
        pub number: u32,
    }
    pub struct TaskJob {
        pub id: TaskStepId,
        pub step: TaskStep,
        /// The words or name of the step, and its arguments or file names.
        pub words: String,
        pub args: Vec<String>,
        /// A request or the conversation to keep, in UTF-8.
        pub body: Vec<u8>,
        pub end: Option<TaskEnd>,
        pub status: u32,
    }
    pub struct TaskHistory {
        pub turns: Vec<u8>,
        pub system: Option<String>,
        pub tools: Option<String>,
        pub folder: String,
        pub notes: String,
        pub browser: bool,
        pub can_send: bool,
    }
    pub struct TaskFile {
        pub path: Option<String>,
        pub shown: Option<String>,
    }
    pub struct DeskTimes {
        pub claim: i64,
        pub beat: i64,
        pub doing: i64,
        pub ready: Option<i64>,
    }
    pub struct TaskEdit {
        pub content: String,
        pub picture: Option<String>,
        pub failed: bool,
    }
}

pub(super) struct Device {
    desk: Desk,
    next: u32,
    pending: BTreeMap<String, u32>,
    ends: BTreeMap<String, End>,
}

impl Device {
    pub(super) fn look(&mut self, chat: &mut Chat, now: i64) -> (Vec<TaskJob>, Option<i64>) {
        self.desk.look(chat, now);
        let jobs = std::mem::take(&mut self.desk.jobs).into_iter().map(|(task, job)| self.job(task, job, chat.assistant)).collect();
        (jobs, self.desk.next(chat, now))
    }

    fn history(&mut self, task: &str) -> Vec<u8> {
        let Some(run) = self.desk.run(task) else { return Vec::new() };
        let mut out = String::from("[");
        for (i, turn) in run.turns.iter().enumerate() {
            if i > 0 {
                out.push(',');
            }
            turn.write(&mut out);
        }
        out.push(']');
        out.into_bytes()
    }

    fn job(&mut self, task: String, job: Job, who: Assistant) -> TaskJob {
        self.next = self.next.wrapping_add(1);
        let id = TaskStepId { who, task: task.clone(), number: self.next };
        let mut out = TaskJob { id, step: TaskStep::Begin, words: String::new(), args: Vec::new(), body: Vec::new(), end: None, status: 0 };
        out.step = match job {
            Job::Begin => TaskStep::Begin,
            Job::Bring(ids) => {
                out.args = ids;
                TaskStep::Bring
            }
            Job::Keep(system, tools) => {
                out.words = system;
                out.body = Json::from(tools).to_string().into_bytes();
                TaskStep::Keep
            }
            Job::Close => TaskStep::Close,
            Job::Do(it) => match it {
                Do::Ask(ask) => {
                    out.words = ask.url.into();
                    let (name, prefix) = self.desk.setup.assistant.key_header();
                    out.args = vec![name.into(), prefix.into()];
                    for (name, value) in ask.headers {
                        out.args.push(name.into());
                        out.args.push(value.into());
                    }
                    out.body = ask.body.into_bytes();
                    TaskStep::Ask
                }
                Do::LetGo => TaskStep::LetGo,
                Do::Save => {
                    out.body = self.history(&task);
                    TaskStep::Save
                }
                Do::Run(command) => {
                    out.words = command;
                    TaskStep::Command
                }
                Do::Restart => TaskStep::Restart,
                Do::Interrupt => TaskStep::Interrupt,
                Do::Edit(input) => {
                    out.words = input.to_string();
                    TaskStep::Edit
                }
                Do::Browse(name, input) => {
                    out.words = name;
                    out.args.push(input.to_string());
                    TaskStep::Browse
                }
                Do::SendFiles(paths, caption) => {
                    out.words = caption;
                    out.args = paths;
                    TaskStep::SendFiles
                }
                Do::Over(end) => {
                    out.end = Some(match &end {
                        End::Said(it) => {
                            out.words = it.clone();
                            TaskEnd::Said
                        }
                        End::AtBudget(it) => {
                            out.words = it.clone();
                            TaskEnd::AtBudget
                        }
                        End::AtSteps(it) => {
                            out.words = it.clone();
                            TaskEnd::AtSteps
                        }
                        End::Stopped => TaskEnd::Stopped,
                        End::Declined => TaskEnd::Declined,
                        End::NoKey => TaskEnd::NoKey,
                        End::WrongKey => TaskEnd::WrongKey,
                        End::KeyRefused => TaskEnd::KeyRefused,
                        End::NoCredit => TaskEnd::NoCredit,
                        End::Unreached => TaskEnd::Unreached,
                        End::Unreadable => TaskEnd::Unreadable,
                        End::Refused(status, it) => {
                            out.status = (*status).into();
                            out.words = it.clone();
                            TaskEnd::Refused
                        }
                    });
                    self.ends.insert(task.clone(), end);
                    out.body = self.history(&task);
                    TaskStep::Over
                }
                Do::Doing(_) | Do::Said(_) | Do::Hear => unreachable!("the desk does this"),
            },
        };
        if !matches!(out.step, TaskStep::Keep | TaskStep::Save | TaskStep::Interrupt | TaskStep::Close) {
            self.pending.insert(task, self.next);
        }
        out
    }
}

fn take(core: &mut Core, id: &TaskStepId, once: bool, what: impl FnOnce(&mut Device, &mut Chat, i64)) {
    let now = core.now;
    if let Some(it) = room(core, id.who)
        && let Some(desk) = &mut it.desk
        && desk.pending.get(&id.task) == Some(&id.number)
    {
        if once {
            desk.pending.remove(&id.task);
        }
        what(desk, &mut it.chat, now);
        if once {
            finish(core, id.who);
        }
    }
}

fn list(text: &str) -> Vec<Json> {
    match Json::read(text) {
        Some(Json::List(it)) => it,
        _ => Vec::new(),
    }
}

calls! {
    now {
        /// Checks the service before a key is put into a request.
        pub fn assistant_wrong_key(who: Assistant, key: &str) -> bool {
            who.is_for_another(key)
        }
        /// What is told to a task when it is first taken.
        pub fn assistant_system(who: Assistant, settings: &str, folder: &str, task: &str, tools: &str, request: &str) -> String {
            let setup = Setup::read(who, &Json::read(settings).unwrap_or(Json::Null));
            super::told::system(&setup, folder, task, &list(tools), request)
        }
        /// The beginning and end of unusually long output.
        pub fn assistant_cut(words: &str, most: u32) -> String {
            super::tools::cut(words, most as usize)
        }
        /// A short description of what the computer is doing.
        pub fn assistant_doing(tool: &str, input: &str, browser: bool) -> String {
            super::tools::doing(tool, &Json::read(input).unwrap_or(Json::Null), browser)
        }
        /// Whether a reply asks for the person's answer.
        pub fn assistant_asks(words: &str) -> bool {
            super::tools::asks(words)
        }
        /// The name a task's log goes by on disk.
        pub fn assistant_log_name(task: &str) -> String {
            super::desk::log_name(task)
        }
        /// The name for a file that came in a task's thread.
        pub fn assistant_file_name(name: &str, others: u32) -> String {
            super::desk::kept_name(name, others as usize)
        }
    }
    aside {
        /// A PDF for a conversation, if it can be shown.
        pub fn assistant_pdf(path: &str) -> Option<String> {
            #[cfg(not(target_family = "wasm"))]
            {
                super::editor::pdf(path).map(|it| it.to_string())
            }
            #[cfg(target_family = "wasm")]
            {
                let _ = path;
                None
            }
        }
        /// An editor action, confined to the task's folder. The host makes pictures ready.
        pub fn assistant_edit(root: &str, input: &str) -> TaskEdit {
            #[cfg(not(target_family = "wasm"))]
            {
                use super::editor::{Edited, edit};
                match edit(root, &Json::read(input).unwrap_or(Json::Null)) {
                    Edited::Shown(content) => TaskEdit { content: content.to_string(), picture: None, failed: false },
                    Edited::Picture(path) => TaskEdit { content: String::new(), picture: Some(path), failed: false },
                    Edited::Failed(reason) => TaskEdit { content: Json::from(reason).to_string(), picture: None, failed: true },
                }
            }
            #[cfg(target_family = "wasm")]
            {
                let _ = (root, input);
                TaskEdit { content: "null".into(), picture: None, failed: true }
            }
        }
    }
    turn {
        /// This computer starts taking tasks, or has new settings.
        pub fn assistant_desk(core: &mut Core, who: Assistant, device: &str, settings: &str, has_key: bool, times: DeskTimes) {
            let now = core.now;
            if who == Assistant::Local {
                return;
            }
            if let Some(it) = room(core, who) {
                let setup = Setup::read(who, &Json::read(settings).unwrap_or(Json::Null));
                let is_new = it.desk.is_none();
                let desk = &mut it
                    .desk
                    .get_or_insert_with(|| Device {
                        desk: Desk::new(device, setup.clone()),
                        next: u32::from_le_bytes(crate::crypto::random()),
                        pending: BTreeMap::new(),
                        ends: BTreeMap::new(),
                    })
                    .desk;
                desk.setup = setup;
                desk.claim_wait = times.claim.clamp(0, 1500);
                desk.beat = times.beat.clamp(1, 20_000);
                desk.doing_every = times.doing.clamp(0, 2500);
                desk.ready_every = times.ready.map(|it| it.clamp(1, 30_000));
                desk.ready(has_key, now);
                if is_new || !desk.is_on {
                    desk.start(&mut it.chat, now);
                }
                finish(core, who);
            }
        }
        /// This computer no longer takes tasks.
        pub fn assistant_leave(core: &mut Core, who: Assistant) {
            let now = core.now;
            if let Some(it) = room(core, who)
                && let Some(desk) = it.desk.as_mut()
            {
                desk.desk.stop(&mut it.chat, now);
                finish(core, who);
            }
        }
        /// The task's history, notes and available tools.
        pub fn assistant_history(core: &mut Core, id: TaskStepId, history: TaskHistory) {
            take(core, &id, true, |device, chat, now| {
                device.ends.remove(&id.task);
                let kept = Kept {
                    turns: list(std::str::from_utf8(&history.turns).unwrap_or_default()),
                    system: history.system,
                    tools: history.tools.as_deref().map(list),
                    folder: history.folder,
                    notes: history.notes,
                    has_browser: history.browser,
                    can_send: history.can_send,
                };
                device.desk.begin(&id.task, kept, chat, now);
            });
        }
        /// Where the requested files were saved.
        pub fn assistant_brought(core: &mut Core, id: TaskStepId, files: Vec<Vec<TaskFile>>) {
            take(core, &id, true, |device, chat, now| {
                let files = files
                    .into_iter()
                    .map(|row| row.into_iter().map(|file| Brought { path: file.path, shown: file.shown.as_deref().and_then(Json::read) }).collect())
                    .collect::<Vec<_>>();
                device.desk.brought(&id.task, &files, chat, now);
            });
        }
        /// A piece of a response. Only the first piece needs the status code.
        pub fn assistant_answer(core: &mut Core, id: TaskStepId, status: Option<u32>, bytes: &[u8], done: bool, lost: bool, retry: Option<i64>) {
            take(core, &id, done, |device, _, now| {
                if let Some(run) = device.desk.run(&id.task) {
                    if let Some(status) = status {
                        run.answered(status as u16);
                    }
                    run.read(bytes);
                    if done {
                        run.ended(lost, now);
                        if let Some(ms) = retry {
                            run.retry_after(now, ms);
                        }
                    }
                }
            });
        }
        /// A tool's result, in JSON, or the output of a shell command with its exit code.
        /// With a command, error says if the shell was interrupted while it ran.
        pub fn assistant_used(core: &mut Core, id: TaskStepId, content: &str, error: bool, code: Option<i64>) {
            take(core, &id, true, |device, _, _| {
                if let Some(run) = device.desk.run(&id.task) {
                    if let Some(code) = code {
                        run.shell_result(code, content, error);
                    } else {
                        run.used(Json::read(content).unwrap_or(Json::Null), error);
                    }
                }
            });
        }
        /// Everything for the task is closed and its conversation saved. These words go into its thread.
        pub fn assistant_over(core: &mut Core, id: TaskStepId, words: &str, refusal: Option<TaskEnd>) {
            take(core, &id, true, |device, chat, now| {
                let end = match refusal {
                    Some(TaskEnd::WrongKey) => End::WrongKey,
                    Some(TaskEnd::NoKey) => End::NoKey,
                    _ => device.ends.remove(&id.task).unwrap_or(End::Unreadable),
                };
                device.desk.over(&id.task, &end, words, chat, now);
            });
        }
    }
}
