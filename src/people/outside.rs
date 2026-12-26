//! What people ask of the parts of the app that this core does not know yet, and what is told of them here: the relay and
//! the routes, the accounts that moved to new keys, the person's own profile, and what the app shows, sounds and counts.
use crate::relays::address::{Hosted, canonical, hub_of_host};
use crate::relays::choice::{is_home, official};
pub use crate::running::{
    choose_move, friend_did, friend_home, friend_news, friends_here, handing_over, held_name, may_introduce, move_heard, my_part, my_words_due,
    name_notice, own_home, say, send_mine, sign, take_my_part, who_is,
};
use crate::{names, wire};

wire! {
    /// The relay this account is signed in to.
    pub struct RelayHere {
        /// Where it says it is, and where it was dialled. Both are empty where there is none.
        pub address: String,
        pub dialled: String,
        /// Whether the account is signed in to it now.
        pub up: bool,
        /// Since when it runs, in milliseconds; 0 where it does not say.
        pub since: i64,
        /// Where this account lives, as it signed it itself; empty where it has not yet.
        pub home: String,
    }
    /// An account, and its key in base64.
    pub struct AccountKey {
        pub id: String,
        pub key: String,
    }
    /// An account that started over with new keys.
    pub struct Moved {
        pub old: String,
        /// Which one it is now, after every move there was. None where that is not certain.
        pub to: Option<AccountKey>,
        /// Those that claim to be it, where they are two or more and the person has not chosen yet.
        pub claims: Vec<AccountKey>,
    }
    /// One part of the person's own profile, and when it was last changed on any of the account's devices.
    pub struct ProfilePart {
        pub part: String,
        pub at: i64,
    }
    /// What this account says of itself.
    pub struct MyProfile {
        /// Empty where it has none.
        pub username: String,
        pub name: String,
        pub bio: String,
        pub status: String,
        /// The pictures, where one of them changed since they were last said.
        pub pictures: Option<MyPictures>,
        /// The accounts on other networks it shows, `{"github": "maya"}`.
        pub links: String,
        /// What it wears, and the links it put there itself, as they are sent.
        pub cosmetics: String,
        pub own: String,
        pub parts: Vec<ProfilePart>,
        /// Which of the account's devices this one is, and how many there are.
        pub device: u32,
        pub devices: u32,
    }
    /// The person's pictures, in base64: the small one, the sharp one, which is the same where there is no sharper, and the
    /// banner.
    pub struct MyPictures {
        pub picture: String,
        pub sharp: String,
        pub banner: String,
    }
    /// What became of something that was sent to someone.
    pub struct Went {
        pub sent: bool,
        /// Another relay took it for them.
        pub passed_on: bool,
        /// The relay keeps it until they are there.
        pub held: bool,
        /// They are there now.
        pub here: bool,
    }
    /// What a directory of usernames answered.
    pub struct WhoIs {
        /// Whose the name is; none where it is nobody's.
        pub who: Option<AccountKey>,
        /// Where they live, as they signed it; empty where that is not known.
        pub home: String,
        /// Whether this account's own relay answered for its own names.
        pub here: bool,
        /// Whether the relay they are on passes packets on to other relays.
        pub talks: bool,
        /// Why it could not be asked, in words for the person. Empty where it was.
        pub trouble: String,
        /// It could not, because this account has asked too often within the hour.
        pub too_many: bool,
    }
}

names! {
    /// How something goes to someone.
    pub enum Way {
        Sealed,
        /// Sealed, and with nothing in it that a phone is to be woken for.
        Quiet,
        /// Sealed, by the relay and by any other way that is open: for what a relay may not want them to know.
        Every,
        /// For whoever is on the way to read.
        Clear,
    }
    /// What happened between this account and someone, for the app to sound, count or pay for.
    pub enum FriendNews {
        /// They were asked to be friends, for the first time or again.
        Asked,
        AskedAgain,
        /// They ask.
        Asks,
        /// They said yes, or this person did.
        SaidYes,
        Accepted,
        Blocked,
        /// What they paid to ask goes back to them, or stays here. The payment is said with it.
        PaidBack,
        PaidKept,
        /// What they play or listen to now is said with it; empty for nothing.
        Plays,
    }
}

/// What a device of this account says when it comes.
pub const OWN_HELLO: &str = "mine-here";

#[allow(clippy::derivable_impls)] // the macro that makes it derives none
impl Default for AccountKey {
    fn default() -> Self {
        Self { id: String::new(), key: String::new() }
    }
}

impl RelayHere {
    /// Whether `address` is this relay, under any of its names.
    pub fn is_at(&self, address: &str) -> bool {
        let same = |here: &str| match (Hosted::read(here), Hosted::read(address)) {
            (Some(here), Some(it)) => here.relay == it.relay,
            (None, None) => canonical(here).is_some_and(|here| canonical(address) == Some(here)),
            _ => false,
        };
        same(&self.address) || same(&self.dialled) || (is_home(address) && is_home(&self.address) && is_home(&self.dialled))
    }

    /// Whether it is one of Uplink's.
    pub fn is_official(&self) -> bool {
        official(&self.dialled).is_some()
    }

    /// Whether `address` is on this relay's network: the relay itself, or both are Uplink's.
    pub fn is_near(&self, address: &str) -> bool {
        self.is_at(address) || (self.is_official() && official(address).is_some())
    }

    /// Whether `host`, as it is written after a username, is this relay. The first of Uplink's has the names of all of them.
    pub fn is_host(&self, host: &str) -> bool {
        hub_of_host(host).is_some_and(|hub| self.is_at(&hub) || (is_home(&hub) && self.is_near(&hub)))
    }

    pub fn is_near_host(&self, host: &str) -> bool {
        hub_of_host(host).is_some_and(|hub| self.is_near(&hub))
    }
}
