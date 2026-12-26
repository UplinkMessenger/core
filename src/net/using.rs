//! Which relay the account uses: how those there are stand, and the nearest of Uplink's own, which the app moves to by
//! itself unless the person chose another.
use super::visits::RelayMet;
use super::{fallback, outside, run, visits};
use crate::relays::choice::{Do, Measured, NotAdded, OFFICIAL, Relays, Shown, official};
use crate::relays::visit::{Answer, Why};
use crate::relays::wire::RelayAt;
use crate::running::{Core, relay_added, relay_use, relays_measure};
use crate::{calls, names, wire};
use std::collections::{HashMap, HashSet};

wire! {
    /// How one of Uplink's own relays took being measured.
    pub struct RelayMeasured<'a> {
        pub hub: &'a str,
        pub how: RelayMeasure,
        /// How long it took, in milliseconds, and what it says at `/mesh`.
        pub ms: i64,
        pub mesh: &'a str,
    }
    pub struct RelayLinkIs {
        /// The code of the relay it is to.
        pub to: String,
        pub up: bool,
        pub ms: Option<i64>,
    }
    /// How a relay stands, as it was last asked.
    pub struct RelayStands {
        /// Its hub's address.
        pub hub: String,
        /// Whether it is known; what follows says nothing otherwise.
        pub known: bool,
        pub up: bool,
        pub ms: Option<i64>,
        /// For Uplink's own, its links to the others.
        pub links: Vec<RelayLinkIs>,
        /// For one that was added: whether it passes packets on to other relays, and where it says it is.
        pub talks: bool,
        pub place: Option<RelayAt>,
    }
    pub struct RelaysNow {
        /// Those that changed.
        pub relays: Vec<RelayStands>,
        /// All that the person added, by their hubs; none where that did not change.
        pub added: Option<Vec<String>>,
    }
}

names! {
    pub enum RelayMeasure {
        Took,
        Silent,
        /// It could not be asked, which says nothing of the relay.
        Unknown,
    }
    pub enum RelayNotAdded {
        NoAddress,
        /// It is one of Uplink's own, which are there already.
        Official,
        TooMany,
        /// No relay answered there.
        NoAnswer,
    }
    /// Why the app moves to another relay by itself.
    pub enum RelayUse {
        /// It is nearer.
        Nearer,
        /// None of Uplink's own answers, and a circle has relays: over one of them to another, or straight to its only one.
        OverHop,
        Straight,
        /// Uplink's own answer again.
        Back,
    }
}

calls! {
    turn {
        /// Begins with the relays the person added. With `picks` the app looks for a nearer relay by itself from now on, as long
        /// as it may.
        pub fn relays_begin(core: &mut Core, picks: bool) {
            let using = core.net.homes.link().and_then(|link| core.net.links.link(link)).map(|it| it.url.clone());
            core.net.using = Using { relays: Relays::new(core.now, core.kept(ADDED), picks), ..Using::default() };
            is(core, using.as_deref());
            work(core, None);
            run(core);
        }
        /// Which of them someone is looking at.
        pub fn relays_shown(core: &mut Core, shown: Shown) {
            let now = core.now;
            core.net.using.relays.show(now, shown);
            work(core, None);
            run(core);
        }
        /// The app came into sight, or went.
        pub fn relays_sight(core: &mut Core, in_sight: bool) {
            let now = core.now;
            core.net.using.relays.sight(now, in_sight);
            work(core, None);
            run(core);
        }
        /// Asks the one in use now, where anyone sees how it stands: the way to it is another.
        pub fn relays_ask(core: &mut Core) {
            let now = core.now;
            core.net.using.relays.ask_now(now);
            work(core, None);
            run(core);
        }
        /// Looks for a nearer relay now, as the app does by itself from time to time.
        pub fn relays_look(core: &mut Core) {
            look(core);
            run(core);
        }
        /// What came of measuring some of those that `relays_measure` named, each once.
        pub fn relays_measured(core: &mut Core, all: Vec<RelayMeasured>) {
            for it in all {
                let how = match it.how {
                    RelayMeasure::Took => Measured::Took(it.ms, it.mesh),
                    RelayMeasure::Silent => Measured::Silent,
                    RelayMeasure::Unknown => Measured::Unknown,
                };
                core.net.using.relays.measured(it.hub, &how);
            }
            work(core, None);
            run(core);
        }
        /// Adds a relay at the address the person typed, once one answers there: `relay_added` says under `number` what came
        /// of it.
        pub fn relay_add(core: &mut Core, number: u32, typed: &str) {
            let using = &mut core.net.using;
            let address = using.relays.add(typed);
            using.adding.entry(address).or_default().push(number);
            work(core, None);
            run(core);
        }
        pub fn relay_remove(core: &mut Core, address: &str) {
            core.net.using.relays.remove(address);
            work(core, None);
            run(core);
        }
    }
    feed {
        /// Uplink's own relays, and those the person added.
        pub fn relays(core: &Core, first: bool) -> Option<RelaysNow> {
            let using = &core.net.using;
            let added = (first || using.listed).then(|| using.relays.added().to_vec());
            let own = OFFICIAL.iter().map(|it| it.hub());
            let all = own.chain(using.relays.added().iter().cloned()).filter(|it| first || using.changed.contains(it));
            let relays: Vec<_> = all.map(|hub| using.stands(hub)).filter(|it| !first || it.known).collect();
            (first || added.is_some() || !relays.is_empty()).then_some(RelaysNow { relays, added })
        }
    }
}

/// What the relays the person added are kept under.
pub const ADDED: &str = "net_relays";

pub struct Using {
    pub relays: Relays,
    /// Who waits for a relay to be added, by its address.
    adding: HashMap<String, Vec<u32>>,
    changed: HashSet<String>,
    listed: bool,
}

impl Default for Using {
    fn default() -> Self {
        let (adding, changed) = Default::default();
        Self { relays: Relays::new(0, "", false), adding, changed, listed: false }
    }
}

impl Using {
    pub fn wake(&self) -> Option<i64> {
        self.relays.wake()
    }

    pub fn look(&mut self) {
        (self.changed, self.listed) = self.relays.changed();
    }

    pub fn settle(&mut self) {
        self.changed.clear();
        self.listed = false;
    }

    fn stands(&self, hub: String) -> RelayStands {
        let reach = self.relays.reach(&hub);
        let known = reach.is_some();
        let it = reach.cloned().unwrap_or_default();
        let links = it.links.into_iter().map(|link| RelayLinkIs { to: link.to.into(), up: link.up, ms: link.ms }).collect();
        RelayStands { hub, known, up: it.up, ms: it.ms, links, talks: it.talks, place: it.place }
    }
}

/// Has done what the relays want done; `met` is what was just heard of one that was asked.
pub fn work(core: &mut Core, met: Option<&RelayMet>) {
    let mut hubs = Vec::new();
    loop {
        let all = core.net.using.relays.todo();
        if all.is_empty() {
            break;
        }
        for one in all {
            match one {
                Do::Measure(hub) => hubs.push(hub),
                Do::Check(address) => {
                    let of = address.clone();
                    visits::check(core, &address, move |core, met| checked(core, &of, met));
                }
                Do::Keep(all) => core.keep(ADDED, all),
                Do::Added(address, how) => {
                    let no = how.err().map(|no| match no {
                        NotAdded::NoAddress => RelayNotAdded::NoAddress,
                        NotAdded::Official => RelayNotAdded::Official,
                        NotAdded::TooMany => RelayNotAdded::TooMany,
                        NotAdded::Why(_) => RelayNotAdded::NoAnswer,
                    });
                    let met = met.filter(|_| no == Some(RelayNotAdded::NoAnswer));
                    for number in core.net.using.adding.remove(&address).unwrap_or_default() {
                        relay_added(core, number, no, met.and_then(|it| it.why), met.and_then(|it| it.said.as_deref()));
                    }
                }
                Do::Look => look(core),
                Do::Use(it) => {
                    let (hub, from) = (it.hub(), core.net.using.relays.using.clone());
                    // The person may have chosen meanwhile, or a call may have begun.
                    outside::may_move(core, move |core, may| {
                        if may && core.net.using.relays.using == from {
                            relay_use(core, &hub, RelayUse::Nearer, "", |_, _| {});
                        }
                    });
                }
            }
        }
    }
    if !hubs.is_empty() {
        relays_measure(core, hubs);
    }
    fallback::said(core);
}

fn look(core: &mut Core) {
    outside::may_move(core, |core, may| {
        if may {
            let now = core.now;
            core.net.using.relays.look(now);
            work(core, None);
        }
    });
}

fn checked(core: &mut Core, address: &str, met: visits::Met) {
    let answer = match &met.what {
        Ok(Answer::Relay(hello)) => Ok((met.took, &**hello)),
        Ok(Answer::Found(_)) => Err(Why::NoRelay),
        Err(why) => Err(why.clone()),
    };
    core.net.using.relays.checked(address, answer);
    work(core, Some(&(&met).into()));
}

/// The account uses another relay now, or none.
pub fn is(core: &mut Core, url: Option<&str>) {
    core.net.using.relays.using = url.unwrap_or_default().into();
}

pub fn woke(core: &mut Core) {
    let now = core.now;
    core.net.using.relays.woke(now);
    work(core, None);
}

/// The hubs of those of Uplink's own that answered; none where none could be asked.
pub fn up(core: &Core) -> Option<Vec<String>> {
    let relays = &core.net.using.relays;
    let known: Vec<_> = OFFICIAL.iter().map(|it| it.hub()).filter_map(|hub| Some((relays.reach(&hub)?.up, hub))).collect();
    (!known.is_empty()).then(|| known.into_iter().filter(|(up, _)| *up).map(|(_, hub)| hub).collect())
}

pub fn is_official(url: &str) -> bool {
    official(url).is_some()
}
