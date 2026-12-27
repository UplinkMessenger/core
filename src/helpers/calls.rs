//! What a person does with a whole account: signing in, each network in its own way, and the people, groups and lists that
//! only some networks have. What came of something with a number is told by [`linked_did`](crate::running::linked_did);
//! how a sign-in goes is in the account's own feed.
use super::matrix::Matrix;
use super::telegram::Telegram;
use super::{Helper, Spoken, kept};
use crate::calls;
use crate::json::Json;
use crate::linked::{Cookie, LinkedGroupChange, LinkedRefusal, LinkedService, asks, with_helper};
use crate::running::Core;

calls! {
    now {
        pub fn signal_can_find(query: &str) -> bool {
            <super::signal::Signal as super::phone::Phone>::sought(query).is_some()
        }
        /// The sign-in that a helper keeps in the file `name` of its folder, for the person's other devices, as the account's
        /// record of them has it. `key` opens the file. None where there is none to give.
        pub fn helper_sign_in(network: LinkedService, file: &[u8], name: &str, key: Option<&[u8]>) -> Option<String> {
            Some(Json::Map(kept::sign_in(network, file, name, key)?.json(None)).to_string())
        }
        /// A line of a helper's log as the app's own log keeps it. None for one that isn't kept.
        pub fn helper_log_line(network: LinkedService, line: &str) -> Option<String> {
            kept::log_line(network, line)
        }
    }
    turn {
        /// Signs in with the cookies of a browser, that calls itself `agent` and was at `site`. X wants a passcode too. False
        /// where one that it can't do without is missing, and nothing was begun.
        pub fn linked_sign_in(
            core: &mut Core, network: LinkedService, cookies: Vec<Cookie>, passcode: &str, agent: &str, site: &str,
        ) -> bool {
            let cookies: Vec<_> = cookies.into_iter().map(|it| (it.name, it.value)).collect();
            let mut went = false;
            with_helper(core, network, |it, now| {
                if let Spoken::Cookies(it) = it {
                    went = it.sign_in(now, &cookies, passcode, (agent, site)).is_ok();
                }
            });
            went
        }
        /// Has a code made that another device signs this one in by.
        pub fn linked_sign_in_by_code(core: &mut Core, network: LinkedService) {
            with_helper(core, network, |it, now| match it {
                Spoken::Cookies(it) => it.sign_in_by_code(now),
                Spoken::Signal(it) => it.sign_in(now),
                Spoken::WhatsApp(it) => it.sign_in(now),
                Spoken::Telegram(it) => it.ask_link(now),
                Spoken::Matrix(_) => {}
            });
        }
        /// Signs in with a phone number: WhatsApp gives a code to type there, and Telegram sends one.
        pub fn linked_sign_in_by_phone(core: &mut Core, network: LinkedService, number: &str) {
            with_helper(core, network, |it, now| match it {
                Spoken::WhatsApp(it) => it.pair(now, number),
                Spoken::Telegram(it) => it.send_phone(now, number),
                _ => {}
            });
        }
        /// Signs in on a server of Matrix, by its name, its address or a whole id. `plain`: the person was asked, and goes on
        /// though anyone on the way there can read it.
        pub fn linked_sign_in_at(core: &mut Core, server: &str, user: &str, password: &str, plain: bool) {
            matrix(core, |it, now| it.sign_in(now, server, user, password, plain));
        }
        /// The same in the browser, which comes back to `redirect` with what [`linked_came_back`] takes.
        pub fn linked_sign_in_by_browser(core: &mut Core, server: &str, redirect: &str, plain: bool) {
            matrix(core, |it, now| it.sign_in_by_browser(now, server, redirect, plain));
        }
        pub fn linked_came_back(core: &mut Core, token: &str) {
            matrix(core, |it, now| it.came_back(now, token));
        }
        /// The code that Telegram sent, and the password the person set for their account there.
        pub fn linked_send_code(core: &mut Core, code: &str) {
            telegram(core, |it, now| it.send_code(now, code));
        }
        pub fn linked_send_password(core: &mut Core, password: &str) {
            telegram(core, |it, now| it.send_password(now, password));
        }
        /// The person begins to sign in to Telegram, or begins again from the number.
        pub fn linked_sign_in_there(core: &mut Core, again: bool) {
            telegram(core, |it, now| if again { it.start_over(now) } else { it.sign_in(now) });
        }
        /// The person left the sign-in.
        pub fn linked_leave_signing(core: &mut Core, network: LinkedService) {
            with_helper(core, network, |it, now| match it {
                Spoken::Cookies(it) => it.leave_code(now),
                Spoken::Matrix(it) => it.stop_signing_in(),
                _ => {}
            });
        }
        /// Has the recovery key of the person's Matrix account sign this device.
        pub fn linked_unlock(core: &mut Core, number: i64, key: &str) {
            asks(core, LinkedService::Matrix, number, |it, now| match it {
                Spoken::Matrix(it) => it.unlock(now, key).map(Some),
                _ => Err(LinkedRefusal::Unknown),
            });
        }
        /// Lets another device of the person's in to Telegram, by the link that it shows.
        pub fn linked_approve(core: &mut Core, number: i64, link: &str) {
            on_telegram(core, number, |it, now| it.approve(now, link));
        }
        /// Telegram is to look to its connection: the network under the device is another, or it was asleep.
        pub fn linked_look_to_it(core: &mut Core) {
            telegram(core, |it, now| it.reconnect(now));
        }
        /// Pins a chat on Telegram itself, or puts it away in the archive there.
        pub fn linked_pin_chat(core: &mut Core, number: i64, chat: &str, on: bool) {
            on_telegram(core, number, |it, now| it.pin(now, chat, on));
        }
        pub fn linked_archive(core: &mut Core, number: i64, chat: &str, on: bool) {
            on_telegram(core, number, |it, now| it.archive(now, chat, on));
        }
        /// The person is in this app, or no longer.
        pub fn linked_is_here(core: &mut Core, network: LinkedService, on: bool) {
            with_helper(core, network, |it, now| {
                if let Spoken::Cookies(it) = it {
                    it.is_here(now, on);
                }
            });
        }

        /// Asks the helper of an account for something the account has no part in: `args` is a JSON object.
        /// [`linked_answered`](crate::running::linked_answered) has the answer under `number`.
        pub fn linked_ask(core: &mut Core, network: LinkedService, number: i64, op: &str, args: &str) {
            let args = Json::read(args).map(Json::into_map).unwrap_or_default();
            asks(core, network, number, |it, now| match it {
                Spoken::Cookies(it) => it.ask_for(now, op, args).map(Some),
                _ => Err(LinkedRefusal::Unknown),
            });
        }

        /// The names the service knows for the people on one reaction.
        pub fn linked_reactors(core: &mut Core, network: LinkedService, number: i64, chat: &str, message: &str, key: &str, users: Vec<String>) {
            asks(core, network, number, |it, now| match it {
                Spoken::Cookies(it) => it.reactors(now, chat, message, key, users).map(Some),
                _ => Err(LinkedRefusal::Unknown),
            });
        }

        /// Looks up people in the network's own directory.
        pub fn linked_look_up(core: &mut Core, network: LinkedService, number: i64, query: &str) {
            asks(core, network, number, |it, now| it.look_up(now, query));
        }
        /// Blocks someone at the network itself, or no longer.
        pub fn linked_block(core: &mut Core, network: LinkedService, number: i64, who: &str, on: bool) {
            asks(core, network, number, |it, now| it.block(now, who, on));
        }
        pub fn linked_blocked(core: &mut Core, network: LinkedService, number: i64) {
            asks(core, network, number, |it, now| it.blocked(now));
        }
        pub fn linked_group(core: &mut Core, network: LinkedService, number: i64, chat: &str) {
            asks(core, network, number, |it, now| it.group(now, chat));
        }
        pub fn linked_change_group(core: &mut Core, network: LinkedService, number: i64, chat: &str, change: LinkedGroupChange) {
            asks(core, network, number, |it, now| it.change_group(now, chat, &change));
        }
    }
}

fn matrix(core: &mut Core, what: impl FnOnce(&mut Helper<Matrix>, i64)) {
    with_helper(core, LinkedService::Matrix, |it, now| {
        if let Spoken::Matrix(it) = it {
            what(it, now);
        }
    });
}
fn telegram(core: &mut Core, what: impl FnOnce(&mut Helper<Telegram>, i64)) {
    with_helper(core, LinkedService::Telegram, |it, now| {
        if let Spoken::Telegram(it) = it {
            what(it, now);
        }
    });
}
fn on_telegram(core: &mut Core, number: i64, what: impl FnOnce(&mut Helper<Telegram>, i64) -> Result<i64, LinkedRefusal>) {
    asks(core, LinkedService::Telegram, number, |it, now| match it {
        Spoken::Telegram(it) => what(it, now).map(Some),
        _ => Err(LinkedRefusal::Unknown),
    });
}
