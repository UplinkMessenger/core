//! What money asks of whoever runs the core: a chain's servers, the relay that keeps Stardust, and a signature. Where each
//! is found and what its answer says is worked out here.
use super::chain::{Fault, Question, Way, read_reply};
use super::stardust::Request;
use super::told::Ask;
use crate::crypto::sha256;
use crate::files::hex;
use crate::json::Json;
use crate::money::tx::hexed;
use crate::relays::request::{Base, headers, words_to_sign};
use crate::running::{Core, chain_ask, money_relay, relay_ask, sign, wallet_sign};
use crate::wire;

wire! {
    /// What a server on the web answered.
    pub struct WebSaid {
        pub status: u32,
        pub body: Vec<u8>,
        /// Its header `x-relay-pass`, by which a relay says that it handed the question on.
        pub passed: Option<String>,
    }
    pub struct WebHeader {
        pub name: String,
        pub value: String,
    }
    /// The relay that keeps an account's Stardust, and whom it knows the account by.
    pub struct MoneyRelay {
        pub hub: String,
        /// Empty with no account.
        pub id: String,
        pub key: Vec<u8>,
    }
}

impl WebSaid {
    fn status(&self) -> u16 {
        self.status.try_into().unwrap_or(0)
    }
}

type Then = Box<dyn FnOnce(&mut Core, Result<Json, Fault>) + Send>;

/// Asks, and does `then` with the answer. What the person is asked is not asked here.
pub fn ask(core: &mut Core, what: Ask, by: Option<&str>, then: Then) {
    match what {
        Ask::Chain(question, server) => ask_chain(core, &question, server, then),
        Ask::Relay(request) => ask_relay(core, request, then),
        Ask::Sign(hash) => {
            let said = |it: Vec<u8>| Json::from(hexed(&it));
            wallet_sign(core, by.unwrap_or_default(), &hash, move |core, it| then(core, it.map(said).ok_or(Fault::Silent)));
        }
        Ask::Agree(_) => then(core, Err(Fault::Silent)),
    }
}

fn ask_chain(core: &mut Core, question: &Question, server: &str, then: Then) {
    let way = question.way;
    chain_ask(core, server, way == Way::Straight, &question.body(), move |core, said| {
        let read = |it: WebSaid| read_reply(way, it.status(), it.passed.as_deref(), &it.body);
        then(core, said.map_or(Err(Fault::Silent), read));
    });
}

fn ask_relay(core: &mut Core, request: Request, then: Then) {
    money_relay(core, move |core, relay| {
        let Some((relay, base)) = relay.and_then(|it| Some((Base::service(&it.hub, "stardust")?, it)).map(|(base, it)| (it, base))) else {
            return then(core, Err(Fault::Silent));
        };
        let path = format!("{}{}", base.path, request.path);
        let url = format!("{}{path}", base.origin);
        let Some(body) = request.body.clone() else { return post(core, &url, vec![], request, then) };
        if relay.id.is_empty() {
            return then(core, Err(Fault::Refused("no_identity".into())));
        }
        let time = request.time;
        let words = words_to_sign("stardust", "POST", &path, time, &hex(&sha256(body.as_bytes())));
        sign(core, &relay.id, &words, move |core, signature| {
            let Some(signature) = signature.filter(|it| it.len() == 64) else { return then(core, Err(Fault::Silent)) };
            let mut all = vec![WebHeader { name: "content-type".into(), value: "application/json; charset=utf-8".into() }];
            all.extend(headers(&relay.key, time, &signature).map(|(name, value)| WebHeader { name: name.into(), value }));
            post(core, &url, all, request, then);
        });
    });
}

fn post(core: &mut Core, url: &str, headers: Vec<WebHeader>, request: Request, then: Then) {
    let body = request.body.clone();
    relay_ask(core, url, headers, body.as_deref(), move |core, said| {
        then(core, said.map_or(Err(Fault::Silent), |it| request.read_answer(it.status(), &it.body)));
    });
}
