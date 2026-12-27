//! Sidebar sections, menus, and the messages a person asked to see in a workspace.
use crate::linked::layout::{ChannelGroup, PlacedChannel, channel_groups};
use crate::linked::{LinkedChannel, LinkedKind};
use crate::text::units;
use crate::{calls, wire};
use std::cmp::Reverse;
use std::collections::{HashMap, HashSet};

wire! {
    /// Chats come first. A joined channel known only to the directory has no chat yet.
    pub struct WorkspaceRow {
        pub id:String,
        pub name:String,
        pub kind:LinkedKind,
        pub at:i64,
        pub directory:bool,
        pub revoked:bool,
        pub channel:Option<LinkedChannel>,
    }
    pub struct WorkspaceVoice {
        pub id:String,
        pub name:String,
        pub category:String,
        pub category_id:String,
        pub category_position:i64,
        pub position:i64,
    }
    pub struct WorkspaceChildren {
        pub parent:String,
        pub threads:Vec<String>,
    }
    pub struct WorkspacePage {
        pub groups:Vec<ChannelGroup>,
        pub children:Vec<WorkspaceChildren>,
        pub direct:Vec<String>,
    }
    pub struct WorkspaceMemberRow {
        pub id:String,
        pub me:bool,
        pub owner:bool,
        pub admin:bool,
        pub phone:Option<String>,
    }
    pub struct WorkspacePerson {
        pub id:String,
        pub role:String,
        pub actions:Vec<String>,
    }
    pub struct WorkspaceTexted {
        pub id:String,
        pub number:Option<String>,
        pub texter:bool,
        pub me:bool,
    }
    pub struct WorkspaceMention {
        pub id:String,
        pub mine:bool,
        pub event:bool,
        pub blocked:bool,
        pub thread:Option<String>,
        pub reply:Option<String>,
        pub author:Option<String>,
        pub mentioned:bool,
        pub unread:bool,
    }
}

/// A Discord thread follows its channel at the same service position.
fn channel_order(a: &LinkedChannel, b: &LinkedChannel) -> std::cmp::Ordering {
    fn base(channel: &LinkedChannel) -> &str {
        if channel.thread { &channel.parent } else { &channel.chat }
    }
    a.category_position
        .cmp(&b.category_position)
        .then_with(|| units::order(&a.category_id, &b.category_id))
        .then_with(|| a.position.cmp(&b.position))
        .then_with(|| units::order(base(a), base(b)))
        .then_with(|| a.thread.cmp(&b.thread))
        .then_with(|| units::order(&a.name.to_lowercase(), &b.name.to_lowercase()))
}

fn page(layout: &str, rows: Vec<WorkspaceRow>, voice: Vec<WorkspaceVoice>) -> WorkspacePage {
    let mut direct = vec![];
    let mut channels = vec![];
    let mut listed = HashSet::new();
    let mut categorized = false;
    for r in rows {
        if r.revoked {
            continue;
        }
        if matches!(r.kind, LinkedKind::Group | LinkedKind::Direct) {
            if !r.directory {
                direct.push((r.id, r.at))
            }
            continue;
        }
        if let Some(ch) = &r.channel {
            if ch.chat != r.id || !ch.member || r.directory && ch.archived {
                continue;
            }
            categorized |= !ch.category_id.is_empty();
        } else if r.directory {
            continue;
        }
        if listed.insert(r.id.clone()) {
            channels.push(r)
        }
    }
    direct.sort_by_key(|r| Reverse(r.1));
    if categorized {
        channels.sort_by(|a, b| match (&a.channel, &b.channel) {
            (Some(a), Some(b)) => channel_order(a, b),
            _ => b.channel.is_some().cmp(&a.channel.is_some()),
        });
    } else {
        channels.sort_by_cached_key(|c| c.name.to_lowercase().encode_utf16().collect::<Vec<_>>());
    }
    let mut items = vec![];
    let mut threads: HashMap<String, Vec<String>> = HashMap::new();
    for row in channels {
        let channel = row.channel.as_ref();
        if let Some(ch) = channel.filter(|v| v.thread && listed.contains(&v.parent) && v.parent != row.id) {
            threads.entry(ch.parent.clone()).or_default().push(row.id);
            continue;
        }
        items.push(PlacedChannel {
            id: row.id,
            name: row.name,
            voice: false,
            group: channel.filter(|_| categorized).map(|c| c.category_id.clone()).unwrap_or_default(),
            group_name: channel.map(|c| c.category.clone()).unwrap_or_default(),
            group_position: channel.map_or(-1, |c| c.category_position),
            position: channel.map_or(1 << 30, |c| c.position),
        });
    }
    for v in voice {
        if listed.insert(v.id.clone()) {
            items.push(PlacedChannel {
                id: v.id,
                name: v.name,
                voice: true,
                group: v.category_id,
                group_name: v.category,
                group_position: v.category_position,
                position: v.position,
            })
        }
    }
    let mut children = vec![];
    let groups = channel_groups(layout, items);
    for group in &groups {
        for parent in &group.channels {
            if let Some(threads) = threads.remove(parent) {
                children.push(WorkspaceChildren { parent: parent.clone(), threads });
            }
        }
    }
    WorkspacePage { groups, children, direct: direct.into_iter().map(|it| it.0).collect() }
}

fn person(p: WorkspaceMemberRow, admins: bool, remove: bool) -> WorkspacePerson {
    let mut actions = vec![];
    if !p.owner && !p.me {
        if admins {
            actions.push(if p.admin { "unadmin" } else { "admin" }.into())
        }
        if remove {
            actions.push("remove".into())
        }
    }
    if p.phone.is_some() {
        actions.push("copy".into())
    }
    let role = if p.owner {
        "owner"
    } else if p.admin {
        "admin"
    } else {
        "member"
    };
    WorkspacePerson { id: p.id, role: role.into(), actions }
}

calls! {
    now {
        /// A Slack channel's name is limited in UTF-16 units.
        pub fn workspace_channel_name(words: &str) -> String {
            let lower = units::trim(words).to_lowercase();
            let mut name = String::new();
            let mut space = false;
            for c in lower.strip_prefix('#').unwrap_or(&lower).chars() {
                if c.is_whitespace() || c == '\u{feff}' {
                    if !space {
                        name.push('-')
                    }
                    space = true;
                } else {
                    if c.is_ascii_alphanumeric() || c == '_' || c == '-' || c >= '\u{c0}' {
                        name.push(c)
                    }
                    space = false;
                }
            }
            units::start(&name, 80)
        }
        pub fn workspace_write(channel: Option<LinkedChannel>) -> bool {
            channel.is_none_or(|c| c.member && !c.archived && c.can_send)
        }
        /// Service support and membership must both allow an operation.
        pub fn workspace_menu(network: &str, features: Vec<&str>, channel: LinkedChannel, threads: bool, connected: bool) -> Vec<String> {
            let mut actions = vec![];
            let c = channel;
            let slack = network == "slack";
            let discord = network == "discord";
            if (!slack && !discord) || !connected {
                return vec![];
            }
            if slack && c.member && !c.archived && c.unread > 0 {
                actions.push("read")
            }
            if discord && threads && !c.thread && c.member && !c.archived {
                if c.can_send && !c.announce {
                    if c.can_start_thread {
                        actions.push("thread")
                    }
                    if c.can_start_private_thread {
                        actions.push("privateThread")
                    }
                }
                if c.can_browse_threads {
                    actions.push("archives")
                }
            }
            if features.contains(&"people") {
                actions.push("people")
            }
            if features.contains(&"pins") && c.member {
                actions.push("pins")
            }
            if c.member && !c.archived {
                if features.contains(&"topic") && !c.thread {
                    actions.push("topic")
                }
                if features.contains(&"purpose") {
                    actions.push("purpose")
                }
            }
            if slack && features.contains(&"browse") && (c.member || !c.archived) {
                actions.push(if c.member { "leave" } else { "join" })
            }
            actions.into_iter().map(str::to_owned).collect()
        }
        /// Tapping an established call opens it. A second tap while joining does nothing.
        pub fn workspace_voice(here: bool, joining: bool, connect: bool, full: bool, speak: bool) -> String {
            if here {
                "show"
            } else if !connect {
                "denied"
            } else if full {
                "full"
            } else if joining {
                "wait"
            } else if speak {
                "join"
            } else {
                "listen"
            }
            .into()
        }
        /// An owner also marked admin appears only once. Preserve service order inside each section.
        pub fn workspace_people(people: Vec<WorkspaceMemberRow>, features: Vec<&str>, can_admin: bool, can_remove: bool, drawer: bool) -> Vec<WorkspacePerson> {
            let mut people = people;
            people.sort_by_key(|p| {
                if p.owner || drawer && p.admin {
                    0
                } else if p.admin {
                    1
                } else {
                    2
                }
            });
            let admins = can_admin && features.contains(&"admins");
            let remove = can_remove && features.contains(&"removePeople");
            people.into_iter().map(|p| person(p, admins, remove)).collect()
        }
        pub fn workspace_invite(contacts: Vec<String>, members: Vec<&str>, pending: Vec<&str>) -> Vec<String> {
            let occupied: HashSet<_> = members.into_iter().chain(pending).collect();
            contacts.into_iter().filter(|id| !occupied.contains(id.as_str())).collect()
        }
        /// Only the device sending the texts knows the other members' numbers.
        pub fn workspace_texted(people: Vec<WorkspaceMemberRow>, sender: Option<&str>, mine: &str, number: &str) -> Vec<WorkspaceTexted> {
            let mut people = people;
            people.sort_by_key(|p| !p.me);
            let sending = sender == Some(mine);
            people
                .into_iter()
                .map(|p| {
                    let texter = if p.me { sending } else { sender == Some(&p.id) };
                    let number = if p.me {
                        (!number.is_empty()).then(|| number.to_owned())
                    } else if sending && !texter {
                        p.phone
                    } else {
                        None
                    };
                    WorkspaceTexted { id: p.id, number, texter, me: p.me }
                })
                .collect()
        }
        /// The enabled choices, in the same order as the settings.
        pub fn workspace_guarded(on: bool, choices: Vec<&str>) -> Vec<String> {
            if !on {
                return vec![];
            }
            ["telegram", "signal", "whatsapp", "matrix", "teams", "googlechat", "messenger", "instagram", "discord", "twitter", "slack"]
                .into_iter()
                .filter(|name| choices.contains(name))
                .map(str::to_owned)
                .collect()
        }
    }
    aside {
        pub fn workspace_page(layout: &str, rows: Vec<WorkspaceRow>, voice: Vec<WorkspaceVoice>) -> WorkspacePage {
            page(layout, rows, voice)
        }
        /// Channel browser results, with the largest memberships first.
        pub fn workspace_browse(channels: Vec<LinkedChannel>, query: &str, archived: bool) -> Vec<String> {
            let query = units::trim(query).to_lowercase();
            let mut results = channels
                .into_iter()
                .filter(|c| {
                    (archived || !c.archived) && (query.is_empty() || [&c.name, &c.topic, &c.purpose].iter().any(|s| s.to_lowercase().contains(&query)))
                })
                .collect::<Vec<_>>();
            results.sort_by_key(|c| Reverse(c.members));
            results.into_iter().map(|c| c.chat).collect()
        }
        /// One row per thread. An unread reply takes precedence over a later, already read one.
        pub fn workspace_mentions(
            messages: Vec<WorkspaceMention>,
            me: &str,
            followed: Vec<&str>,
            mine_at_origin: bool,
            watch_origin: bool,
            filter: u32,
        ) -> Vec<String> {
            let mine: HashSet<_> = messages.iter().filter(|m| m.mine).map(|m| m.id.as_str()).collect();
            let watched: HashSet<_> = followed.into_iter().collect();
            let mut rows: Vec<&WorkspaceMention> = vec![];
            let mut positions = HashMap::new();
            for m in &messages {
                if m.mine || m.event || m.blocked {
                    continue;
                }
                let parent = m.thread.as_deref().or(m.reply.as_deref());
                let reply = mine_at_origin || parent.is_some_and(|id| mine.contains(id)) || m.author.as_deref() == Some(me);
                let follow = watch_origin || parent.is_some_and(|id| watched.contains(id));
                if !match filter {
                    1 => m.mentioned,
                    2 => reply,
                    3 => follow,
                    _ => m.mentioned || reply || follow,
                } {
                    continue;
                }
                let key = m.thread.as_deref().unwrap_or(&m.id);
                let at = *positions.entry(key).or_insert(rows.len());
                if at == rows.len() {
                    rows.push(m)
                } else if !rows[at].unread {
                    rows[at] = m
                }
            }
            rows.into_iter().rev().map(|m| m.id.clone()).collect()
        }
    }
}
