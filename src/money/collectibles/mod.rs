//! A collectible changes who can use a spelling. It never moves an account, its
//! keys, messages, trust, or permissions. The authenticated directory arbitrates
//! holds and old claims. A hold alone never counts as proof of ownership.
use super::amount::{Amount, coins, parse_coins};
use super::chain::{MON, USDC};
use crate::account::profile::usernames::name_key;
use crate::json::Json;
use crate::signed::{is_username, tidy_username};
use crate::{automod, calls, json, wire};

pub mod directory;
pub mod monad;

#[cfg(test)]
mod tests;

// The directory can protect more names, including current administrators and
// publishers. Keep official and privileged names out even before asking it.
const PROTECTED: &[&str] = &[
    "admin",
    "administrator",
    "uplink",
    "ghost",
    "ghostmessaging",
    "ghost_messaging",
    "support",
    "help",
    "official",
    "staff",
    "moderator",
    "mod",
    "system",
    "root",
    "security",
    "team",
    "everyone",
    "here",
    "null",
    "undefined",
    "matt",
];

wire! {
    pub struct CollectibleName {
        pub name: String,
        /// The existing username directory key. The same 32 bytes are the token id.
        pub key: String,
        pub protected: bool,
    }
    /// Only valid, distinct spellings can enter the queue. No reservation or signature.
    pub struct CollectibleBatch {
        pub names: Vec<String>,
        pub rejected: Vec<String>,
        pub duplicates: u32,
        pub total: CollectiblePrice,
    }
    pub struct CollectibleStatus {
        pub name: String,
        pub status: String,
        pub can_reserve: bool,
        /// Exclusive deadline in Unix milliseconds, only for this account's hold.
        pub expires: Option<i64>,
    }
    pub struct CollectiblePrice {
        pub symbol: String,
        /// The full decimal integer in base units, safe across JavaScript's integer limit.
        pub units: String,
        /// The amount in whole coins with every significant decimal place.
        pub display: String,
    }
}

calls! {
    now {
        /// A canonical official-directory username, or none for a malformed name.
        pub fn collectible_name(typed: &str) -> Option<CollectibleName> {
            if typed.len() > 128 || !is_username(typed) {
                return None;
            }
            let name = tidy_username(typed);
            let protected = PROTECTED.contains(&name.as_str()) || automod::check_name(&name, &automod::Rules::default()).is_some();
            Some(CollectibleName { key: name_key(&name), name, protected })
        }
        /// A paste is bounded by the same 32-name window as the account's private alias list.
        /// Never silently truncate a purchase list. The price excludes gas and creates no approval.
        pub fn collectible_batch(typed: &str) -> Option<CollectibleBatch> {
            if typed.len() > 4096 {
                return None;
            }
            let mut names = Vec::new();
            let mut rejected = Vec::new();
            let mut duplicates = 0;
            for item in typed.split(|c: char| c.is_whitespace() || matches!(c, ',' | ';')).filter(|s| !s.is_empty()) {
                if names.len() + rejected.len() >= 32 {
                    return None;
                }
                match tradable(item) {
                    Some(row) if !names.contains(&row.name) => names.push(row.name),
                    Some(_) => duplicates += 1,
                    None => rejected.push(item.to_owned()),
                }
            }
            let mint = monad::collectible_mint_quote(super::chain::MONAD.id, "MON")?;
            let total = price("MON", Amount::read(&mint.units)?.times((names.len() as u64).into())?)?;
            Some(CollectibleBatch { names, rejected, duplicates, total })
        }
        /// An SDK array is stricter than a free-form paste. One item cannot introduce a second
        /// name, and invalid entries never silently turn into a smaller order.
        pub fn collectible_registration(names: Vec<String>) -> Option<CollectibleBatch> {
            if !(1..=32).contains(&names.len()) { return None }
            let names = names.iter().map(|name| tradable(name).map(|it| it.name)).collect::<Option<Vec<_>>>()?;
            collectible_batch(&names.join("\n"))
        }
        /// Send only through the signed-in official directory. Never take an account id from the caller.
        pub fn collectible_request(typed: &str, op: &str) -> Option<String> {
            let checked = tradable(typed)?;
            operation(op).then(|| json!({"dir": "collectible", "op": op, "name": checked.name}).to_string())
        }
        /// Match the name and operation of this request. A missing, malformed or old reply grants nothing.
        pub fn collectible_status(typed: &str, op: &str, reply: &str, now: i64) -> CollectibleStatus {
            let Some(checked) = collectible_name(typed) else {
                return status(String::new(), "invalid", None);
            };
            let name = checked.name;
            if checked.protected {
                return status(name, "protected", None);
            }
            let (state, expires) = answer(&name, op, reply, now).unwrap_or(("down", None));
            status(name, state, expires)
        }
        /// A positive amount in the specified coin. Naming a coin does not enable it on a chain.
        pub fn collectible_price(symbol: &str, typed: &str) -> Option<CollectiblePrice> {
            let places = decimals(symbol)?;
            let amount = parse_coins(typed, places).filter(|amount| !amount.is_zero())?;
            price(symbol, amount)
        }
    }
}

fn tradable(typed: &str) -> Option<CollectibleName> {
    collectible_name(typed).filter(|name| !name.protected)
}

fn operation(op: &str) -> bool {
    matches!(op, "lookup" | "reserve" | "cancel")
}

fn status(name: String, state: &str, expires: Option<i64>) -> CollectibleStatus {
    CollectibleStatus { name, status: state.into(), can_reserve: matches!(state, "available" | "owned"), expires }
}

fn answer(name: &str, op: &str, reply: &str, now: i64) -> Option<(&'static str, Option<i64>)> {
    if now < 0 || !operation(op) || reply.len() > 4096 {
        return None;
    }
    let said = Json::read(reply)?;
    if said.get_str("dir")? != "collectible" || said.get_str("op")? != op || said.get_str("name")? != name {
        return None;
    }
    let ok = said.get("ok")?.bool()?;
    if !ok {
        let code = said.get_str("err")?;
        if op == "reserve" && code == "priority" {
            return Some(("priority", None));
        }
        let reason = ["unavailable", "limit", "invalid", "conflict", "disabled", "down"].into_iter().find(|&it| it == code)?;
        return Some((reason, None));
    }
    let state = said.get_str("status")?;
    if op == "lookup" && state == "priority" && said.get("expires").is_none() {
        return Some(("priority", None));
    }
    if state == "held" {
        let until = said.get("expires")?.int()?;
        if op == "cancel" || !(1..=8_640_000_000_000_000).contains(&until) {
            return None;
        }
        return Some(if until <= now { ("expired", None) } else { ("held", Some(until)) });
    }
    if op == "reserve" || said.get("expires").is_some() {
        return None;
    }
    let known = ["available", "owned", "taken", "protected", "busy"].into_iter().find(|&it| it == state)?;
    Some((known, None))
}

fn decimals(symbol: &str) -> Option<usize> {
    [&MON, &USDC].into_iter().find(|coin| coin.symbol == symbol).map(|coin| coin.places)
}

fn price(symbol: &str, amount: Amount) -> Option<CollectiblePrice> {
    Some(CollectiblePrice { symbol: symbol.into(), units: amount.digits(), display: coins(amount, decimals(symbol)?) })
}
