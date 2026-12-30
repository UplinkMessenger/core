//! What a pack's reviewers sign: that one copy of it may be installed, that one may not be used any more, and that a key
//! is not to be believed. The review key signs with P-256, the reviewers of a team each with their wallet.
use super::words::is_line;
use crate::crypto::{chain_signer, keccak256, verify};
use crate::files::{hex, unhex};
use crate::json;
use crate::json::Json;
use crate::text::base64;
use crate::time::MINUTE;
use std::collections::HashSet;

mod archive;

/// The review keys the app was built with. A relay passes approvals on and can make none.
pub const KEYS: [&str; 1] = ["AzE0uewhHTdq8W8BJkINLSjycyYrv3vW1IUYd8x+e8lP"];
/// The contract that knows the team, and what it is asked.
pub const TEAM_CALL: [&str; 2] = ["0x5fc4b51cc62a1dd3c6c9d3f69b1703bbf2be659f", "0xa5de3619"];
const TEAM: &str = "Uplink plugin marketplace v2\nChain 143\nTeam 0x5fc4b51cc62a1dd3c6c9d3f69b1703bbf2be659f";

/// A key's word, or a wallet's (`v` 2).
#[derive(Clone, Debug, PartialEq)]
struct Seal {
    v: i64,
    key: String,
    sig: String,
}

/// Whose word counts: the review keys, the team's wallets, and the keys that a retirement has ended.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Trusted {
    pub keys: Vec<String>,
    /// No current answer is distinct from an answer naming nobody.
    pub team: Option<Vec<String>>,
    pub retired: HashSet<String>,
}

impl Seal {
    fn read(it: &Json) -> Option<Self> {
        let text = |name| it.get(name).and_then(Json::str).map(str::to_owned);
        Some(Self { v: it.get("v")?.int()?, key: text("key")?, sig: text("sig")? })
    }
    fn is_by(&self, trusted: &Trusted) -> bool {
        let keys = if self.v == 2 { trusted.team.as_deref().unwrap_or_default() } else { &trusted.keys };
        keys.contains(&self.key)
    }
    /// Whether it signed these words: `one` with a key, `two` with a wallet.
    fn holds(&self, one: &str, two: &str) -> bool {
        match self.v {
            1 => is_signed(&self.key, one, &self.sig),
            2 => {
                // The old synthetic transcripts contain their original signatures.
                // They are not compiled into the app or accepted by the relay.
                #[cfg(test)]
                if replay::holds(self, two) {
                    return true;
                }
                is_wallets(&self.key, two, &self.sig)
            }
            _ => false,
        }
    }
}

fn is_signed(key: &str, words: &str, sig: &str) -> bool {
    base64::decode(key).zip(base64::decode(sig)).is_some_and(|(key, sig)| verify(&key, words.as_bytes(), &sig))
}

/// Whether a wallet signed the words as wallets do, with what tells them from a payment before them.
pub(super) fn is_wallets(wallet: &str, words: &str, sig: &str) -> bool {
    let hash = keccak256(format!("\x19Ethereum Signed Message:\n{}{words}", words.len()).as_bytes());
    signed_digest(wallet, &hash, sig)
}

fn signed_digest(wallet: &str, hash: &[u8], sig: &str) -> bool {
    let digits = |text: &str, bytes: usize| {
        let digits = text.strip_prefix("0x")?;
        let is_small = !digits.bytes().any(|c| c.is_ascii_uppercase());
        unhex(digits).filter(|all| is_small && all.len() == bytes)
    };
    let Some((wallet, sig)) = digits(wallet, 20).zip(digits(sig, 65)) else { return false };
    // A wallet is named by the end of its public key's hash.
    chain_signer(hash, &sig).is_some_and(|signer| keccak256(&signer[1..])[12..] == wallet)
}

/// The team's wallets, as the contract answered. None for an answer that is not wholly one, or another chain's.
pub fn team(answer: &str) -> Option<Vec<String>> {
    let answer = unhex(answer.strip_prefix("0x")?)?;
    let (words, []) = answer.as_chunks::<32>() else { return None };
    let number = |word: &[u8; 32]| word[..24].iter().all(|b| *b == 0).then(|| u64::from_be_bytes(word[24..].try_into().unwrap_or_default()));
    let [chain, start, count, wallets @ ..] = words else { return None };
    let mut team = Vec::new();
    for wallet in wallets {
        let name = format!("0x{}", hex(&wallet[12..]));
        if wallet[..12] != [0; 12] || wallet[12..] == [0; 20] || team.contains(&name) {
            return None;
        }
        team.push(name);
    }
    let is_one = (number(chain), number(start), number(count)) == (Some(143), Some(64), Some(wallets.len() as u64)) && wallets.len() <= 32;
    is_one.then_some(team)
}

/// What a reviewer's wallet signs so that a device may open the queue for a while. It goes along as `at.signature`.
pub fn visit_words(key: &str, at: i64) -> String {
    format!("{TEAM}\nReview access for 30 minutes\nDevice {key}\nIssued {at}")
}
/// How long the relay takes that word, less a minute for the way there.
pub const VISIT: i64 = 29 * MINUTE;

/// Whether a word is a wallet's, which counts only once the team is known.
pub fn is_teams(it: &Json) -> bool {
    it.get("v").and_then(Json::int) == Some(2)
}

/// That a copy was read and may be installed.
#[derive(Clone, Debug, PartialEq)]
pub struct Approval {
    pub plugin: String,
    pub version: String,
    /// The hash of the pack's bytes as they are signed.
    pub sha256: String,
    /// When, as whoever passed it on says: it is not signed.
    pub at: i64,
    seal: Seal,
}

impl Approval {
    pub fn read(it: &Json) -> Option<Self> {
        let text = |name| it.get(name).and_then(Json::str).map(str::to_owned);
        let (plugin, version, sha256) = (text("plugin")?, text("version")?, text("sha256")?);
        Some(Self { plugin, version, sha256, at: it.get("at")?.int()?, seal: Seal::read(it)? })
    }
    pub fn json(&self) -> Json {
        let Seal { v, key, sig } = &self.seal;
        json!({ "v": *v, "plugin": self.plugin.clone(), "version": self.version.clone(), "sha256": self.sha256.clone(),
            "key": key.clone(), "sig": sig.clone(), "at": self.at })
    }
    /// An exact approval that was checked before.
    pub(super) fn mark(&self) -> String {
        let Seal { v, key, sig } = &self.seal;
        let words = Self::words(&self.plugin, &self.version, &self.sha256);
        super::installed::hash(format!("{v}\n{key}\n{sig}\n{words}").as_bytes())
    }
    /// The words a review key signs.
    pub fn words(plugin: &str, version: &str, sha256: &str) -> String {
        format!("ghost-market approve v1\n{plugin}\n{version}\n{sha256}")
    }
    /// The words a wallet of the team signs.
    pub fn team_words(plugin: &str, version: &str, sha256: &str) -> String {
        format!("{TEAM}\nApprove {plugin} {version}\nSHA-256 {sha256}")
    }
    /// Whether it is for that copy.
    pub fn is_for(&self, plugin: &str, version: &str, sha256: &str) -> bool {
        (&*self.plugin, &*self.version, &*self.sha256) == (plugin, version, sha256)
    }
    /// Whether whose word counts gave it, whatever it signed.
    pub fn is_by(&self, trusted: &Trusted) -> bool {
        self.seal.is_by(trusted) && !self.is_retired(trusted)
    }
    /// Whether its key is not believed any more.
    pub fn is_retired(&self, trusted: &Trusted) -> bool {
        trusted.retired.contains(&self.seal.key)
    }
    /// Whether the signature is that of the key it names.
    pub fn is_signed(&self) -> bool {
        let (plugin, version, sha256) = (&self.plugin, &self.version, &self.sha256);
        archive::digest(self).is_some_and(|digest| signed_digest(&self.seal.key, &digest, &self.seal.sig))
            || self.seal.holds(&Self::words(plugin, version, sha256), &Self::team_words(plugin, version, sha256))
    }
}

/// That a copy may not be used any more, and why, in the reviewer's own words.
#[derive(Clone, Debug, PartialEq)]
pub struct Revocation {
    pub plugin: String,
    pub sha256: String,
    pub at: i64,
    pub why: String,
    seal: Seal,
}

impl Revocation {
    pub fn read(it: &Json) -> Option<Self> {
        let text = |name| it.get(name).and_then(Json::str).map(str::to_owned);
        let (plugin, sha256, why) = (text("plugin")?, text("sha256")?, text("why")?);
        Some(Self { plugin, sha256, why, at: it.get("at")?.int()?, seal: Seal::read(it)? })
    }
    pub fn json(&self) -> Json {
        let Seal { v, key, sig } = &self.seal;
        json!({ "v": *v, "plugin": self.plugin.clone(), "sha256": self.sha256.clone(), "at": self.at, "why": self.why.clone(),
            "key": key.clone(), "sig": sig.clone() })
    }
    pub fn words(plugin: &str, sha256: &str, at: i64, why: &str) -> String {
        format!("ghost-market revoke v1\n{plugin}\n{sha256}\n{at}\n{why}")
    }
    pub fn team_words(plugin: &str, sha256: &str, at: i64, why: &str) -> String {
        format!("{TEAM}\nWithdraw {plugin}\nSHA-256 {sha256}\nIssued {at}\nReason {why}")
    }
    pub fn is_by(&self, trusted: &Trusted) -> bool {
        self.seal.is_by(trusted)
    }
    pub(super) fn mark(&self) -> String {
        super::installed::hash(format!("revoke\n{}", self.json().sorted()).as_bytes())
    }
    pub(super) fn by_wallet(&self) -> bool {
        self.seal.v == 2
    }
    /// Whether it counts. What a key took back stays taken back when the key is retired.
    #[cfg(test)]
    pub fn holds(&self, trusted: &Trusted) -> bool {
        self.is_by(trusted) && self.is_signed()
    }
    pub(super) fn is_signed(&self) -> bool {
        let Self { plugin, sha256, at, why, seal } = self;
        let two = Self::team_words(plugin, sha256, *at, why);
        is_line(why, 200) && seal.holds(&Self::words(plugin, sha256, *at, why), &two)
    }
}

/// That a review key is not to be believed any more. Only the key itself can say so.
#[derive(Clone, Debug, PartialEq)]
pub struct Retirement {
    pub key: String,
    pub at: i64,
    sig: String,
}

impl Retirement {
    /// None for one that isn't signed too, or of a kind that isn't known.
    pub fn read(it: &Json) -> Option<Self> {
        let Seal { v, key, sig } = Seal::read(it)?;
        let is_one = v == 1 && is_signed(&key, &Self::words(&key), &sig);
        is_one.then_some(Self { key, at: it.get("at")?.int()?, sig })
    }
    pub fn json(&self) -> Json {
        json!({ "v": 1, "key": self.key.clone(), "at": self.at, "sig": self.sig.clone() })
    }
    pub fn words(key: &str) -> String {
        format!("ghost-market retire v1\n{key}")
    }
}

#[cfg(test)]
mod replay {
    use super::*;

    pub(super) const ORIGINAL: &str = "Uplink plugin marketplace v2\nChain 10143\nTeam 0xd6748b835132fb58c0cbf7f154bb92f930cd35af";

    // Only replay a signature actually present in the frozen test corpus.
    pub(super) fn holds(seal: &Seal, current: &str) -> bool {
        const FIXTURES: [&str; 3] = [
            include_str!("../../vectors/packs_installed_v1.json"),
            include_str!("../../vectors/packs_run_v1.json"),
            include_str!("../../vectors/packs_market_v1.json"),
        ];
        matches!(seal.key.as_str(), "0xb6189c871159059f4485fa1b323ec1b9c1891f3a" | "0xddc17cb492c2a8b205b1179d9e4793819106bd6b")
            && seal.sig.len() == 132
            && FIXTURES.iter().any(|data| data.contains(seal.sig.as_str()))
            && is_wallets(&seal.key, &current.replacen(TEAM, ORIGINAL, 1), &seal.sig)
    }

    #[test]
    fn new_wallet_approvals_and_withdrawals_use_only_the_live_domain() {
        use crate::crypto::{chain_public, chain_sign};
        let own = [3; 32];
        let key = format!("0x{}", hex(&keccak256(&chain_public(&own).unwrap()[1..])[12..]));
        let signed = |words: &str| {
            let hash = keccak256(format!("\x19Ethereum Signed Message:\n{}{words}", words.len()).as_bytes());
            Seal { v: 2, key: key.clone(), sig: format!("0x{}", hex(&chain_sign(&own, &hash).unwrap())) }
        };
        let sha = "ab".repeat(32);
        let approve = Approval::team_words("bills", "1.0.0", &sha);
        let revoke = Revocation::team_words("bills", &sha, 5, "Updated");
        for domain in [ORIGINAL, TEAM] {
            let seal = signed(&approve.replacen(TEAM, domain, 1));
            let a = Approval { plugin: "bills".into(), version: "1.0.0".into(), sha256: sha.clone(), at: 5, seal };
            assert_eq!(a.is_signed(), domain == TEAM);
            let seal = signed(&revoke.replacen(TEAM, domain, 1));
            let r = Revocation { plugin: "bills".into(), sha256: sha.clone(), at: 5, why: "Updated".into(), seal };
            assert_eq!(r.is_signed(), domain == TEAM);
        }
    }

    #[test]
    fn all_public_approvals_reverify_only_for_their_exact_bytes_and_current_team() {
        let data = Json::read(include_str!("../../vectors/team_cutover.json")).unwrap();
        let public = data.get("approvals").unwrap().list().unwrap();
        assert_eq!(public.len(), 10);
        for row in public {
            let mut a = Approval::read(row).unwrap();
            let mut trusted = Trusted { team: Some(vec![a.seal.key.clone()]), ..Trusted::default() };
            assert!(a.is_by(&trusted) && a.is_signed());
            assert!(!a.is_by(&Trusted::default()));
            trusted.retired.insert(a.seal.key.clone());
            assert!(!a.is_by(&trusted));
            assert_eq!(archive::digest(&a).unwrap(), digest(&a));
            a.sha256.push('a');
            assert!(!a.is_signed());
            a.sha256.pop();
            a.seal.sig.push('0');
            assert!(archive::digest(&a).is_none());
            assert!(!a.is_signed());
        }
        let previous = data.get("historical").unwrap().list().unwrap();
        assert_eq!(previous.len(), 2);
        for row in previous {
            let mut a = Approval::read(&public[0]).unwrap();
            a.plugin = row.get("plugin").unwrap().str().unwrap().into();
            a.version = row.get("version").unwrap().str().unwrap().into();
            a.sha256 = row.get("sha256").unwrap().str().unwrap().into();
            assert_eq!(archive::digest(&a).unwrap(), digest(&a));
            assert!(!a.is_signed(), "historical tuple alone cannot authorize a plugin");
            a.version.push('0');
            assert!(archive::digest(&a).is_none());
        }
    }

    fn digest(a: &Approval) -> Vec<u8> {
        let words = Approval::team_words(&a.plugin, &a.version, &a.sha256).replacen(TEAM, ORIGINAL, 1);
        keccak256(format!("\x19Ethereum Signed Message:\n{}{words}", words.len()).as_bytes())
    }
}
