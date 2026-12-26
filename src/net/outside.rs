//! What the network asks of other parts of the core that are still whoever runs it.
use super::run;
use crate::running::{Core, circle_relays, may_move as ask_may_move};
use crate::wire;

wire! {
    /// A circle with relays that its members keep for it.
    pub struct RelaysOfCircle {
        /// Its seed, and its name.
        pub circle: String,
        pub name: String,
        /// By grants that are signed and hold now.
        pub relays: Vec<RelayOfCircle>,
    }
    pub struct RelayOfCircle {
        /// Its key, which is its name.
        pub name: String,
        /// `ghost-relay://<name>?via=…`: its `via` is one of Uplink's.
        pub address: String,
        /// The account of whoever keeps it.
        pub host: String,
        /// Their device on the direct network, where they let the circle reach them straight; empty otherwise.
        pub direct: String,
    }
    pub struct CirclesReach {
        /// The person chose Direct, it is on, and it may be used straight.
        pub direct: bool,
        pub circles: Vec<RelaysOfCircle>,
    }
    /// Whether the app may move to another relay by itself.
    pub struct MayMove {
        /// The person leaves the choice of a relay to the app.
        pub picks: bool,
        /// A move would break off a call.
        pub in_call: bool,
    }
}

/// Does `then` with whether the app may look for a nearer relay and move to it.
pub fn may_move(core: &mut Core, then: impl FnOnce(&mut Core, bool) + Send + 'static) {
    ask_may_move(core, move |core, said| {
        then(core, said.is_some_and(|it| it.picks && !it.in_call));
        run(core);
    });
}

/// The same with whether a move would break off a call. That is not known where nobody says.
pub fn in_a_call(core: &mut Core, then: impl FnOnce(&mut Core, bool) + Send + 'static) {
    ask_may_move(core, move |core, said| {
        then(core, said.is_none_or(|it| it.in_call));
        run(core);
    });
}

/// The circles that have relays, and whether they can be reached.
pub fn circles(core: &mut Core, then: impl FnOnce(&mut Core, Option<CirclesReach>) + Send + 'static) {
    circle_relays(core, move |core, said| {
        then(core, said);
        run(core);
    });
}
