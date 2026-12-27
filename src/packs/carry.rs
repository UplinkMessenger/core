//! Device views of the account's portable records. The body of a connection or
//! workspace comes from portable.rs, exactly as it does for the account merge.
use super::portable::{connection, hidden_name, of_chat, workspace};
use crate::account::carried::{CarriedConnection, CarriedDraft};
use crate::text::units;
use crate::{calls, wire};

wire! {
    pub struct PortableWorkspace {
        pub id: String,
        pub label: String,
        pub me: String,
        pub connected: bool,
        pub synced: Option<bool>,
        pub hidden: Option<bool>,
    }
    pub struct PortableNetwork {
        pub network: String,
        pub user: Option<String>,
        pub troubled: bool,
        pub workspaces: Vec<PortableWorkspace>,
    }
    pub struct PortableMatch {
        pub name: String,
        pub index: u32,
        pub workspace: Option<String>,
        pub connected: bool,
        pub record: String,
    }
    pub struct PortableService {
        pub id: String,
        pub label: String,
        pub soon: bool,
        pub state: String,
        pub wanting: bool,
        pub fetching: bool,
    }
    pub struct PortableListed {
        pub id: String,
        pub connected: bool,
    }
    pub struct PortableRow {
        pub index: u32,
        pub service: Option<u32>,
        pub label: String,
        pub status: String,
    }
    pub struct PortableSetting {
        pub plugin: String,
        pub pack: String,
        pub version: String,
        pub reviewed: bool,
        pub paused: bool,
        pub incoming: bool,
        pub signed_id: String,
        pub signed_version: String,
        pub hash: String,
        pub keys: Vec<String>,
    }
    pub struct PortableKey {
        pub name: String,
        pub key: String,
    }
}

fn rows(connections: &[CarriedConnection], services: &[PortableService], matches: &[PortableListed]) -> Vec<PortableRow> {
    let mut rows = connections
        .iter()
        .enumerate()
        .map(|(index, it)| {
            let network = services.iter().enumerate().find(|(_, n)| n.id == it.network);
            let available = network.filter(|(_, n)| !(n.soon || n.state == "unavailable" && !n.wanting && !n.fetching));
            let status = match available {
                None => "absent",
                Some((_, n)) => match matches.iter().find(|m| m.id == it.name).map(|m| m.connected) {
                    Some(true) => "ready",
                    Some(false) => "review",
                    None if n.state == "ready" => "away",
                    None => "sign_in",
                },
            };
            let title = network.map_or(&it.network, |(_, n)| &n.label);
            let name = it.label.clone().unwrap_or_else(|| units::start(&it.name, 6));
            PortableRow { index: index as u32, service: available.map(|(i, _)| i as u32), label: format!("{title} · {name}"), status: status.into() }
        })
        .collect::<Vec<_>>();
    let item = |row: &PortableRow| &connections[row.index as usize];
    let order = |row: &PortableRow| item(row).place.unwrap_or(connections.len() as i64);
    rows.sort_by(|a, b| {
        order(a).cmp(&order(b)).then_with(|| units::order(&a.label, &b.label)).then_with(|| units::order(&item(a).name, &item(b).name))
    });
    rows
}

calls! {
    now {
        pub fn plugin_setting_value(value: Option<String>, allowed: Vec<String>) -> Option<String> {
            value.filter(|v| allowed.contains(v))
        }
        pub fn plugin_connections(account: &str, networks: Vec<PortableNetwork>) -> Vec<PortableMatch> {
            let mut out = vec![];
            for (index, n) in networks.into_iter().enumerate() {
                let index = index as u32;
                let user = n.user.as_deref();
                if let Some(user) = user.filter(|u| !u.is_empty() && n.network != "slack") {
                    let (name, record) = connection(account, &n.network, user);
                    out.push(PortableMatch { name, index, workspace: None, connected: !n.troubled, record: record.to_string() });
                }
                for w in n.workspaces {
                    let who = if n.network == "slack" { &w.me } else { user.unwrap_or(&w.me) };
                    if who.is_empty() || w.id.is_empty() {
                        continue;
                    }
                    let (name, record) = workspace(account, &n.network, who, (&w.id, &w.label), w.synced.zip(w.hidden));
                    out.push(PortableMatch { name, index, workspace: Some(w.id), connected: w.connected && !n.troubled, record: record.to_string() });
                }
            }
            out
        }
        pub fn plugin_connection_rows(links: Vec<CarriedConnection>, services: Vec<PortableService>, known: Vec<PortableListed>) -> Vec<PortableRow> {
            rows(&links, &services, &known)
        }
        pub fn plugin_settings(account: &str, setting: PortableSetting) -> Vec<PortableKey> {
            if !setting.reviewed || setting.paused || setting.pack != setting.signed_id || setting.version != setting.signed_version || setting.incoming {
                return vec![];
            }
            setting.keys.into_iter().map(|key| PortableKey { name: hidden_name(account, &setting.plugin, &setting.hash, Some(&key)), key }).collect()
        }
        pub fn plugin_drafts(account: &str, chat: &str, drafts: Vec<CarriedDraft>, at: i64) -> Vec<u32> {
            if chat.is_empty() {
                return vec![];
            }
            let prefix = of_chat(account, chat);
            drafts.iter().enumerate().filter_map(|(i, d)| (d.id.starts_with(&prefix) && d.until > at).then_some(i as u32)).collect()
        }
        pub fn plugin_tag_batch(now: bool, done: i64, initial: i64, elapsed: i64, slice: i64) -> u32 {
            if done >= if now { initial } else { 1 } && elapsed >= slice {
                0
            } else if now && done < initial {
                initial.saturating_sub(done).clamp(1, 16) as u32
            } else {
                1
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::json::Json;

    #[test]
    fn displayed_connections_replay() {
        let data = Json::read(include_str!("../../vectors/plugin_portable_v1.json")).unwrap();
        let links = [("123456789", None, None), ("other", Some("Alpha"), Some(1)), ("xyz", Some("abc"), None)].map(|(id, label, place)| {
            CarriedConnection { name: id.into(), label: label.map(Into::into), place, network: "n".into(), hidden: false, forgotten: false }
        });
        let known = [PortableListed { id: "other".into(), connected: true }, PortableListed { id: "xyz".into(), connected: false }];
        for (i, want) in data.get("items").unwrap().list().unwrap().iter().enumerate() {
            let bit = |j: usize| i & (1 << j) != 0;
            let state = if bit(2) {
                "ready"
            } else if bit(3) {
                "unavailable"
            } else {
                "other"
            };
            let services = bit(0).then(|| PortableService {
                id: "n".into(),
                label: "Server".into(),
                soon: bit(1),
                state: state.into(),
                wanting: bit(4),
                fetching: bit(5),
            });
            let result = rows(&links, services.as_slice(), &known);
            let entries = want.list().unwrap();
            assert_eq!(result.len(), entries.len());
            for (row, wanted) in result.iter().zip(entries) {
                let [id, label, status, local] = wanted.list().unwrap() else { panic!() };
                let words = match row.status.as_str() {
                    "absent" => "Unavailable in this build",
                    "ready" => "Ready here",
                    "review" => "Needs review",
                    "away" => "Available on another device",
                    "sign_in" => "Sign in here",
                    _ => panic!(),
                };
                assert_eq!(links[row.index as usize].name, id.str().unwrap());
                assert_eq!(words, status.str().unwrap());
                assert_eq!(row.label, label.str().unwrap());
                assert_eq!(row.service.is_some(), local.bool().unwrap());
            }
        }
    }

    #[test]
    fn the_first_screen_and_subsequent_slices_replay() {
        let data = Json::read(include_str!("../../vectors/plugin_portable_v1.json")).unwrap();
        for item in data.get("batches").unwrap().list().unwrap() {
            let [now, first, time, sizes] = item.list().unwrap() else { panic!() };
            let width = |done| plugin_tag_batch(now.bool().unwrap(), done, first.int().unwrap(), time.int().unwrap(), 1) as i64;
            let mut done = 0;
            for expect in sizes.list().unwrap() {
                let size = width(done);
                assert_eq!(size, expect.int().unwrap());
                done += size;
            }
            assert!(done >= 67 || width(done) == 0);
        }
    }
}
