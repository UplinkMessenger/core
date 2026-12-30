//! Reviewed release pins for the gas-sponsored ledger. This is separate
//! from the old wallet network used for circle passes and v1 vouchers.
use super::signed::BRIDGE;
use crate::money::chain::{STARDUST_TOKEN, same_address};

#[derive(Copy, Clone)]
pub struct Deployment {
    pub chain: i64,
    pub token: &'static str,
    pub bridge: &'static str,
}

// Replace with the verified token and bridge only after the Safe sets the
// roles. The account directory and relay cannot select a signing domain.
pub const ACTIVE: Deployment = Deployment { chain: 10143, token: STARDUST_TOKEN, bridge: BRIDGE };

impl Deployment {
    pub fn token_is(self, chain: i64, token: &str) -> bool {
        self.chain == chain && same_address(self.token, token)
    }

    pub fn accepts(self, chain: i64, token: &str, bridge: Option<&str>) -> bool {
        self.token_is(chain, token) && (self.chain == 10143 || bridge.is_some_and(|it| same_address(it, self.bridge)))
    }
}
