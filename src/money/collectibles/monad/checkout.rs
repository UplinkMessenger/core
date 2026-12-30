//! Authenticated mainnet registration. Never sign a free-standing release.
//! The directory consumes the account approval only as part of the mint.
use super::*;
use crate::money::chain::PLAIN_GAS;
use crate::money::tx::{Tx, keccak};
use crate::time::DAY;

const HOLDER_MINT: &str = "HolderMint(bytes32 nameKey,bytes16 holder,address buyer,address currency,uint256 price,uint256 nonce,uint64 deadline)";
const PRIORITY_SECONDS: i64 = 90 * (DAY / 1000);

pub(super) fn account(key: &[u8]) -> Option<Word> {
    public_point(key)?;
    let mut id = [0; 32];
    id[..16].copy_from_slice(&unhex(&name_of(key)?)?);
    (id != [0; 32]).then_some(id)
}

/// The empty holder is a successful canonical ABI reply, never a missing read.
fn holder(raw: &str) -> Option<Option<names::Holder>> {
    let digits = raw.strip_prefix("0x")?;
    if !matches!(digits.len(), 256 | 384) {
        return None;
    }
    let bytes = unhex(digits)?;
    if bytes[..32] != uint(96)? || bytes[48..64] != [0; 16] {
        return None;
    }
    if bytes.len() == 128 {
        return bytes[32..].iter().all(|b| *b == 0).then_some(None);
    }
    if bytes[96..128] != uint(33)? || bytes[161..] != [0; 31] {
        return None;
    }
    Some(Some(names::read_holder(raw)??))
}

enum Mode {
    Mint,
    Holder(Word),
    Upgrade { key: [u8; 33], nonce: u64 },
}

pub(super) struct Live {
    state: Current,
    directory: String,
    mode: Mode,
    deadline: i64,
    pub(super) digest: Word,
    voucher: Option<Signature>,
}

impl Live {
    pub(super) fn read(checkout: CollectibleCheckout, key: &[u8]) -> Option<Self> {
        let CollectibleCheckout { context, directory, priority_ends_at, nonce, deadline, legacy, mode, .. } = checkout;
        let state = Current::read(context)?;
        let directory = read_payee(&directory)?;
        let network = &state.network;
        if network.chain != MONAD.id
            || state.view.owner.is_some()
            || directory == network.contract
            || directory == network.registrar
            || directory == state.wallet
            || directory == names::CONTRACT
            || USDC.token == Some(directory.as_str())
            || !(PRIORITY_SECONDS + 1..=MAX_SECONDS).contains(&priority_ends_at)
            || state.now < priority_ends_at - PRIORITY_SECONDS
        {
            return None;
        }
        let priority = state.now < priority_ends_at;
        let amount = collectible_mint_quote(MONAD.id, "MON")?;
        let mut digest = state.mint_digest(NOWHERE, &amount, &nonce, deadline)?;
        let mode = match (mode.as_str(), holder(&legacy.holder)?) {
            ("mint", None) if !priority && legacy.nonce == 0 => {
                if !key.is_empty() {
                    account(key)?;
                }
                Mode::Mint
            }
            ("holderMint", None) if legacy.nonce == 0 => {
                // The registrar checks an existing relay name or a live secondary
                // claim. Both must bind this account, even on activation day.
                let id = account(key)?;
                let domain = Domain { name: "Uplink Collectibles", version: "1", chain: MONAD.id, contract: &network.contract };
                digest = domain.hash_to_sign(
                    HOLDER_MINT,
                    &[state.key, id, word(&state.wallet), word(NOWHERE), amount.word()?, read_word(&nonce)?, uint(deadline)?],
                );
                Mode::Holder(id)
            }
            ("upgrade", Some(held)) => {
                let since = held.since?;
                if key != held.key || !(1..=state.now).contains(&since) || (priority && since > priority_ends_at - PRIORITY_SECONDS) {
                    return None;
                }
                account(key)?;
                Mode::Upgrade { key: key.try_into().ok()?, nonce: u64::try_from(legacy.nonce).ok()? }
            }
            _ => return None,
        };
        Some(Self { state, directory, mode, deadline, digest, voucher: None })
    }

    pub(super) fn verified(mut checkout: CollectibleCheckout, key: &[u8]) -> Option<Self> {
        let signature = std::mem::take(&mut checkout.signature);
        let mut live = Self::read(checkout, key)?;
        live.voucher = Some(live.state.voucher(&live.digest, &signature)?);
        Some(live)
    }

    pub(super) fn upgrade_words(&self) -> Option<Vec<u8>> {
        let Mode::Upgrade { key, nonce } = self.mode else { return None };
        Some(
            [
                b"uplink-collectible-upgrade v1\n".as_slice(),
                &uint(MONAD.id)?,
                &word(&self.directory)[12..],
                &word(&self.state.network.contract)[12..],
                &self.state.key,
                &key,
                &nonce.to_be_bytes(),
                &word(&self.state.wallet)[12..],
                &self.digest,
                &self.deadline.to_be_bytes(),
            ]
            .concat(),
        )
    }

    pub(super) fn review(&self, signature: &[u8]) -> Option<CollectibleReview> {
        let (issue, identity) = match self.mode {
            Mode::Mint if signature.is_empty() => (Issue::Mint, None),
            Mode::Holder(id) if signature.is_empty() => (Issue::Holder(id), Some(hex(&id[..16]))),
            Mode::Upgrade { key, .. } if verify(&key, &self.upgrade_words()?, signature) => {
                let point = public_point(&key)?;
                let fields = [
                    point[33..].try_into().ok()?,
                    uint(self.deadline)?,
                    signature.get(..32)?.try_into().ok()?,
                    signature.get(32..)?.try_into().ok()?,
                ];
                (Issue::Upgrade(fields), Some(name_of(&key)?))
            }
            _ => return None,
        };
        let price = collectible_mint_quote(MONAD.id, "MON")?;
        let mut review = self.state.issuance(price, NOWHERE.into(), self.deadline, self.voucher?, issue)?;
        review.identity = identity;
        Some(review)
    }
}

pub(super) struct Prepared {
    pub(super) tx: Tx,
    wallet: String,
    pub(super) digest: Word,
}

fn number(text: &str) -> Option<Amount> {
    Amount::read(text).filter(|amount| amount.digits() == text)
}

/// Reconstruct from the original proofs instead of accepting a destination,
/// value or arbitrary calldata from the wallet adapter.
pub(super) fn prepared(payment: CollectiblePayment) -> Option<Prepared> {
    let CollectiblePayment { checkout, binding, gift, reviewed, approved, key, signature, nonce, gas, tip, most } = payment;
    if !approved || reviewed.chain != MONAD.id {
        return None;
    }
    let review = match (checkout, binding, gift) {
        (None, None, Some(request)) => {
            let CollectibleGift { context, original, recipient, until } = request;
            let now = seconds(context.now)?;
            if !key.is_empty()
                || !signature.is_empty()
                || context.alias != original
                || until <= now + 4
                || until > now + 600
                || !context.network.contract.eq_ignore_ascii_case("0x914c2cc6966be297b95217a4eac0799e6896afbf")
            {
                return None;
            }
            let fresh = collectible_gift(context, &recipient)?;
            (fresh == reviewed).then_some(fresh)?
        }
        (Some(request), None, None) => collectible_confirm_checkout(request, &key, &signature, reviewed, approved)?,
        (None, Some(request), None) => {
            collectible_confirm_bind(request.context, &request.nonce, request.deadline, &key, &signature, reviewed, approved)?
        }
        _ => return None,
    };
    let tx = Tx {
        chain: MONAD.id,
        nonce: number(&nonce)?,
        tip: number(&tip)?,
        most: number(&most)?,
        gas: number(&gas)?,
        to: review.contract,
        value: number(&review.value)?,
        data: review.data,
    };
    if tx.gas.int()? < PLAIN_GAS as i64 || tx.nonce.int().is_none() || tx.most.is_zero() || tx.tip > tx.most {
        return None;
    }
    tx.value.plus(tx.most_fee()?)?;
    Some(Prepared { digest: keccak(&tx.unsigned()), wallet: review.wallet, tx })
}

/// WalletConnect gets exactly the reviewed transaction. It never receives
/// an account key or a generic interface to arbitrary contract calls.
pub(crate) fn peer_params(payment: CollectiblePayment, address: &str, now: i64) -> Option<crate::json::Json> {
    let deadline = payment.gift.as_ref().map(|gift| gift.until).or(payment.reviewed.deadline)?.checked_mul(1000)?;
    if deadline <= now.saturating_add(4000) || deadline > now.saturating_add(600_000) {
        return None;
    }
    let Prepared { tx, wallet, .. } = prepared(payment)?;
    if wallet != address || tx.gas.int()? > 1_500_000 || tx.most.int()? > 250_000_000_000 {
        return None;
    }
    Some(crate::json!([crate::json!({
        "from": wallet.as_str(), "to": tx.to.as_str(), "data": tx.data.as_str(),
        "value": tx.value.hex(), "gas": tx.gas.hex(), "nonce": tx.nonce.hex(),
        "maxFeePerGas": tx.most.hex(), "maxPriorityFeePerGas": tx.tip.hex()
    })]))
}

impl Prepared {
    pub(super) fn signed(self, bytes: &[u8]) -> Option<CollectibleSent> {
        let signature: &Signature = bytes.try_into().ok()?;
        if !matches!(signature[64], 27 | 28) || signer(&self.digest, signature)? != self.wallet {
            return None;
        }
        let (raw, hash) = self.tx.signed(signature);
        Some(CollectibleSent { raw, hash })
    }
}
