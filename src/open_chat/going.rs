//! Where a message goes, what follows each step on its way, and what becomes of the words when it did not go. There are four
//! ways to ask ([`Asks`]), which do not agree in everything; the table of all cases is in the tests.
//!
//! What was written to a friend by username is never handed to texting, whatever becomes of its own way: no carrier knows the
//! name, and the words would lie unsealed among the phone's texts.
use crate::names;
use crate::text::units;

names! {
    pub enum Asks {
        /// The box of a chat is sent.
        Written,
        /// One that failed goes again; so do the words of a reaction and of a correction.
        Again,
        /// The time came that a message was to go at.
        Later,
        /// The box of one person's chats shown together, for the one of them it goes to ([`next_chat`]).
        Together,
    }
    /// What this device is: one that sends by itself, one that is paired with a phone, which sends for it, and one that has
    /// an account of its own besides.
    pub enum Device { Own, Paired, PairedWithAccount }
    /// Why a message does not go, or did not.
    pub enum NoWay {
        Empty,
        /// There is nobody to send it to.
        Nobody,
        /// The people of a Google Messages group can't be told apart, or not where this has to go.
        Unverified,
        /// Nothing is written in this group any more, or not from here.
        Closed,
        /// A friend by username is written to from the phone itself, or from a device with an account of its own.
        FromPhone,
        /// The same of files, which go to one friend and never to a group with a friend in it.
        FilesFromPhone,
        /// Files don't go there, or the person may send none.
        NoFiles,
        NotAFriend,
        /// The rules of the space block these words.
        Blocked,
        /// The person has to wait before they write in this space again.
        Slow,
        /// The way to a friend or a group of friends did not take it: there is no connection, or their relay said why.
        NoRoute,
        /// What it was handed to refused it, and says why.
        Refused,
        /// The files went, and the words with them did not. Only the words are to be sent again.
        CaptionLeft,
    }
    pub enum Step {
        /// The words, to a friend, by the app's own way.
        Friend,
        /// The files, sealed, to a friend by username.
        Files,
        /// A text to everyone, or with files a picture message.
        Text,
        /// The picture message that failed, with the files the phone still has of it.
        Resend,
        GoogleGroup,
        FriendGroup,
        Network,
        Space,
        /// The copy that had failed is taken away, once the message went. Where that fails it is told, and the message has
        /// gone all the same.
        DeleteOld,
    }
}

/// Where it is written.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Chat<'a> {
    /// Texts to these numbers and usernames. `friend` is whether the one it is to is a friend.
    People { to: &'a [&'a str], friend: bool },
    /// A group of Google Messages, and whether its people are known.
    GoogleGroup { known: bool },
    /// A group of friends, and whether nothing can be written in it, here or at all.
    FriendGroup { closed: bool },
    /// A chat of a linked network, and whether files go where this is written: an answer takes none on some.
    Network { files: bool },
    /// A space, with what it holds against these words, this moment, and files of this person.
    Space { blocked: bool, slow: bool, files: bool },
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct What {
    pub words: bool,
    pub files: bool,
}

fn is_username(address: &str) -> bool {
    address.starts_with('@')
}

/// A message on its way, by the step it is at.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Going {
    pub step: Step,
    /// It goes as a text where its own way does not take it.
    or_text: bool,
    /// Words go after the files.
    caption: bool,
    /// There is a copy that had failed.
    old: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Next {
    Do(Step),
    Done,
    Failed(NoWay),
}

/// How a message goes, or why it does not. For [`Asks::Again`], `files` is whether it was a picture message, or had files.
pub fn way(asks: Asks, chat: Chat<'_>, what: What, device: Device) -> Result<Going, NoWay> {
    let going = |step| Going { step, or_text: false, caption: false, old: asks == Asks::Again && step != Step::Resend };
    if !what.words && !what.files {
        return Err(NoWay::Empty);
    }
    match chat {
        Chat::People { to, friend } => people(asks, to, friend, what, device).map(|(step, or_text)| {
            let caption = step == Step::Files && what.words;
            Going { or_text, caption, ..going(step) }
        }),
        Chat::GoogleGroup { known } => {
            let here = asks == Asks::Written || asks == Asks::Again && !what.files;
            if known && here { Ok(going(Step::GoogleGroup)) } else { Err(NoWay::Unverified) }
        }
        // One that was to go later is tried: the group may be open again.
        Chat::FriendGroup { closed: true } if asks != Asks::Later => Err(NoWay::Closed),
        Chat::FriendGroup { .. } if what.files => Err(NoWay::NoFiles),
        Chat::FriendGroup { .. } => Ok(going(Step::FriendGroup)),
        Chat::Network { files: false } if what.files => Err(NoWay::NoFiles),
        Chat::Network { .. } => Ok(going(Step::Network)),
        Chat::Space { blocked: true, .. } => Err(NoWay::Blocked),
        Chat::Space { slow: true, .. } if asks == Asks::Written => Err(NoWay::Slow),
        Chat::Space { files: false, .. } if what.files => Err(NoWay::NoFiles),
        Chat::Space { .. } => Ok(going(Step::Space)),
    }
}

/// The first step to people, and whether a text follows where that one fails.
fn people(asks: Asks, to: &[&str], friend: bool, what: What, device: Device) -> Result<(Step, bool), NoWay> {
    let names = to.iter().any(|it| is_username(it));
    let one = to.len() == 1;
    let by_name = one && names;
    if to.is_empty() {
        return Err(NoWay::Nobody);
    }
    if asks == Asks::Again && what.files {
        return Ok((Step::Resend, false));
    }
    if asks == Asks::Together {
        return match (names, what.files) {
            (true, _) if !friend => Err(NoWay::NotAFriend),
            (true, true) => Ok((Step::Files, false)),
            (_, false) if friend => Ok((Step::Friend, !names)),
            _ => Ok((Step::Text, false)),
        };
    }
    // Whether the app's own way is tried from here.
    let own = device == Device::Own || (device == Device::PairedWithAccount && by_name);
    match (names, what.files) {
        (true, true) if by_name && own => Ok((Step::Files, false)),
        (true, true) => Err(NoWay::FilesFromPhone),
        (true, false) if by_name && own => Ok((Step::Friend, false)),
        (true, false) if own && asks == Asks::Written => Err(NoWay::NoRoute),
        (true, false) => Err(NoWay::FromPhone),
        (false, false) if one && own && asks != Asks::Again => Ok((Step::Friend, true)),
        _ => Ok((Step::Text, false)),
    }
}

impl Going {
    /// What follows now that the step was done, or failed. `same` is whether the friend and the account are those it was
    /// written to.
    pub fn went(&mut self, went: bool, same: bool) -> Next {
        let caption = self.caption && self.step == Step::Friend;
        self.step = match self.step {
            Step::DeleteOld => return Next::Done,
            Step::Friend if !went && self.or_text => Step::Text,
            Step::Files if went && self.caption && same => Step::Friend,
            Step::Files if went && self.caption => return Next::Failed(NoWay::CaptionLeft),
            Step::Friend if caption && !went => return Next::Failed(NoWay::CaptionLeft),
            Step::Friend | Step::FriendGroup if !went => return Next::Failed(NoWay::NoRoute),
            _ if !went => return Next::Failed(NoWay::Refused),
            _ if self.old => Step::DeleteOld,
            _ => return Next::Done,
        };
        Next::Do(self.step)
    }

    /// Whether the box keeps what was written until it was taken. It is emptied then where nothing was changed in it since;
    /// for the others it is emptied at once.
    pub fn keeps_box(&self) -> bool {
        matches!(self.step, Step::GoogleGroup | Step::Space)
    }
}

/// The box a message was written in, as it is when that has failed.
#[derive(Clone, Copy, Debug)]
pub struct Left<'a> {
    pub words: &'a str,
    /// It is the box of the same chat, and of the same account.
    pub same_place: bool,
    /// A message is edited or answered in it, there are files, or something was written and taken out again since.
    pub in_use: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Back {
    /// The words are put back, and the files with them where those did not go.
    Put {
        files: bool,
    },
    /// Something else is in the box: the words are offered to be copied.
    Offer,
    Nothing,
}

/// What becomes of what was written, when it did not go: never is it put over anything written since.
pub fn give_back(written: &str, why: NoWay, left: Left<'_>) -> Back {
    if left.same_place && !left.in_use && left.words.is_empty() {
        Back::Put { files: why != NoWay::CaptionLeft }
    } else if units::trim(written).is_empty() || units::trim(left.words) == units::trim(written) {
        Back::Nothing
    } else {
        Back::Offer
    }
}

/// Which of one person's chats the next message goes to, by when the last message in each was: the one with the newest, or
/// the one that was chosen, and when, while nothing newer came in another.
pub fn next_chat(newest: &[i64], chosen: Option<(usize, i64)>) -> Option<usize> {
    let last = (0..newest.len()).rev().max_by_key(|it| newest[*it])?;
    let kept = chosen.filter(|(it, at)| newest.len() > *it && (*it == last || newest[last] <= *at));
    Some(kept.map_or(last, |it| it.0))
}
