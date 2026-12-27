//! What a face needs when somebody types a name, adds a link, or signs a statement.
use crate::account::profile::{self, accounts, call_sign, links, proof, usernames, worn};
use crate::json::Json;
use crate::signed::tidy_username;
use crate::text::is_gap;
use crate::{calls, wire};
use std::collections::HashSet;

wire! {
    pub struct HandleNetwork {
        pub network: String,
        pub sign_in: bool,
        pub soon: bool,
        pub follows: bool,
    }
    pub struct WrittenNumber {
        pub number: String,
        pub whole: bool,
        pub shown: String,
    }
    pub struct ProfileLink {
        pub name: String,
        pub address: String,
        pub problem: Option<String>,
    }
    pub struct ProfileProof {
        pub problem: Option<String>,
        pub key: Vec<u8>,
        pub words: String,
        pub at: i64,
    }
    pub struct ProfileNote {
        pub at: f64,
        pub duration: f64,
        pub step: u8,
    }
    pub struct ProfileLayout {
        pub full_side: u32,
        pub banner_widths: Vec<u32>,
        pub banner_shape: f64,
        pub banner_qualities: Vec<u8>,
        pub banner_most: u32,
    }
}

calls! {
    now {
        /// Networks in the order the app offers them.
        pub fn handle_networks() -> Vec<HandleNetwork> {
            ["discord", "telegram", "x", "bluesky", "mastodon", "github"]
                .into_iter()
                .enumerate()
                .map(|(i, id)| {
                    let (sign_in, soon) = (i < 3, i >= 3);
                    HandleNetwork { network: id.into(), sign_in, soon, follows: !sign_in && !soon }
                })
                .collect()
        }
        /// The page of an account where a handle alone names one.
        pub fn handle_page(network: &str, handle: &str) -> Option<String> {
            Some(match network {
                "telegram" => format!("https://t.me/{handle}"),
                "x" => format!("https://x.com/{handle}"),
                "bluesky" => format!("https://bsky.app/profile/{handle}"),
                "github" => format!("https://github.com/{handle}"),
                "mastodon" => {
                    let (name, host) = handle.split_once('@')?;
                    format!("https://{host}/@{name}")
                }
                _ => return None,
            })
        }
        pub fn handle_tidy(typed: &str) -> String {
            tidy_username(typed)
        }
        pub fn handle_fits(network: &str, handle: &str) -> bool {
            handle == tidy_username(handle) && accounts::is_handle(network, handle)
        }
        pub fn handle_key(network: &str, handle: &str) -> String {
            accounts::handle_key(network, handle)
        }
        pub fn handle_split(typed: &str) -> Vec<String> {
            let mut seen = HashSet::new();
            typed.split(|c| is_gap(c) || matches!(c, ',' | ';')).map(tidy_username).filter(|s| !s.is_empty() && seen.insert(s.clone())).collect()
        }
        pub fn handle_number(typed: &str) -> WrittenNumber {
            let number = accounts::tidy_number(typed);
            WrittenNumber { whole: accounts::number(&number).is_some(), shown: accounts::shown(&number), number }
        }
        pub fn handle_text_code(text: &str) -> Option<String> {
            let lower = text.to_lowercase();
            (lower.contains("uplink") || lower.contains("ghost")).then(|| crate::strangers::sign_in_code(text)).flatten()
        }
        pub fn username_hash(name: &str) -> String {
            usernames::name_key(name)
        }
        pub fn username_directory(a: &str, b: &str) -> bool {
            usernames::is_one_directory(a, b)
        }
        pub fn profile_bare(name: &str) -> String {
            profile::bare_name(name).into()
        }
        pub fn profile_mark(picture: &str) -> String {
            profile::mark(picture)
        }
        pub fn profile_banner_fits(picture: &str) -> bool {
            profile::is_banner(picture)
        }
        pub fn profile_photo_fits(picture: &str) -> bool {
            !picture.is_empty() && picture.len() <= profile::MOST_PICTURE && picture.bytes().all(|c| c.is_ascii_alphanumeric() || b"+/=".contains(&c))
        }
        pub fn profile_layout() -> ProfileLayout {
            ProfileLayout {
                full_side: 640,
                banner_widths: vec![480, 420, 360, 300, 240, 192],
                banner_shape: 3.0,
                banner_qualities: vec![80, 68, 56],
                banner_most: profile::MOST_BANNER as u32,
            }
        }
        pub fn profile_link_label(name: &str) -> String {
            profile::one_line(name)
        }
        pub fn profile_link_address(address: &str) -> String {
            links::Link::tidy_address(address)
        }
        pub fn profile_link_problem(name: &str, address: &str) -> Option<String> {
            links::Link::checked(name.into(), address.into()).err().map(|reason| format!("{reason:?}"))
        }
        pub fn profile_link(name: &str, address: &str) -> ProfileLink {
            match links::Link::new(name, address) {
                Ok(link) => ProfileLink { name: link.name, address: link.address, problem: None },
                Err(reason) => ProfileLink { name: String::new(), address: String::new(), problem: Some(format!("{reason:?}")) },
            }
        }
        pub fn profile_links(text: &str) -> Option<Vec<ProfileLink>> {
            Some(
                links::Link::read_all(&Json::read(text)?)?
                    .into_iter()
                    .map(|link| ProfileLink { name: link.name, address: link.address, problem: None })
                    .collect(),
            )
        }
        pub fn profile_worn(text: &str) -> Option<String> {
            Some(worn::Worn::read(&Json::read(text)?)?.to_json().to_string())
        }
        pub fn profile_score(key: &str) -> String {
            call_sign::score(key)
        }
        pub fn profile_notes(score: &str) -> Option<Vec<ProfileNote>> {
            Some(call_sign::notes(score)?.into_iter().map(|it| ProfileNote { at: it.at, duration: it.long, step: it.step }).collect())
        }
        pub fn profile_did(key: &[u8]) -> Option<String> {
            let key: &[u8; 33] = key.try_into().ok()?;
            matches!(key, [2 | 3, ..]).then(|| proof::did(key))
        }
        pub fn profile_did_key(did: &str) -> Option<Vec<u8>> {
            Some(proof::key_of(did)?.into())
        }
        pub fn profile_statement(text: &str) -> String {
            proof::tidy(text)
        }
        /// Empty, long or marked where the words cannot be signed.
        pub fn profile_refusal(text: &str) -> Option<String> {
            proof::Statement::new(text, &[0; 33], 0).err().map(|it| format!("{it:?}"))
        }
        pub fn profile_to_sign(text: &str, key: &[u8], at: i64) -> Option<String> {
            Some(proof::Statement::new(text, key.try_into().ok()?, at).ok()?.to_sign())
        }
        pub fn profile_proof(text: &str, key: &[u8], at: i64, signature: &[u8]) -> Option<String> {
            Some(proof::Statement::new(text, key.try_into().ok()?, at).ok()?.proof(signature))
        }
        pub fn profile_check(text: &str) -> ProfileProof {
            match proof::check(text) {
                Ok(it) => ProfileProof { problem: None, key: it.key.into(), words: it.words, at: it.at },
                Err(reason) => ProfileProof { problem: Some(format!("{reason:?}")), key: vec![], words: String::new(), at: 0 },
            }
        }
    }
}
