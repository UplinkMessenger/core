//! Reviewed release pins shared by the wallet, gas-sponsored ledger and circle passes.
use crate::money::chain::same_address;

#[derive(Copy, Clone)]
pub struct Deployment {
    pub chain: i64,
    pub token: &'static str,
    pub bridge: &'static str,
}

// The account directory and relay cannot select a signing domain.
pub const ACTIVE: Deployment =
    Deployment { chain: 143, token: "0x6Dea2DbD05C2d5d535C861dEcc7d3C13263f93FD", bridge: "0x211f5e951216646Ff25Ab48e36A873085b2863EE" };

impl Default for Deployment {
    fn default() -> Self {
        ACTIVE
    }
}

/// Historical fixtures replay the original signing domain explicitly.
#[cfg(test)]
pub const LEGACY: Deployment = Deployment { chain: 10143, token: "0xaeeA20c8B730bE209a62D8D82375662ac8A1D7ab", bridge: super::signed::BRIDGE };

impl Deployment {
    pub fn token_is(self, chain: i64, token: &str) -> bool {
        self.chain == chain && same_address(self.token, token)
    }

    pub fn accepts(self, chain: i64, token: &str, bridge: Option<&str>) -> bool {
        self.token_is(chain, token) && (self.chain == 10143 || bridge.is_some_and(|it| same_address(it, self.bridge)))
    }
}
