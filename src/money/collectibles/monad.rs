//! UplinkCollectibles on Monad and its testnet. Everything here is read-only or a
//! proposal for native review. No wallet, identity key or network lives here.
//! The host pins deployment config and reads the indicated method from that
//! contract at a finalized block. A plugin may never supply either input.
use super::{CollectiblePrice, collectible_price, price, tradable};
use crate::crypto::{name_of, p256::public_point, verify};
use crate::files::{hex, unhex};
use crate::money::amount::Amount;
use crate::money::chain::{MONAD, NOWHERE, USDC, read_payee};
use crate::money::names::{self, Act};
use crate::money::tx::{Domain, Signature, Word, call, read_signature, read_word, signer, word};
use crate::{calls, wire};

mod batch;
mod checkout;
// Preview arithmetic only. Do not feed this into the existing fixed-price mint.
#[cfg_attr(not(test), allow(dead_code))]
pub(crate) mod name_target;
pub mod sponsored;
pub(crate) use checkout::peer_params;
use checkout::{Live, prepared};

pub(crate) fn ledger_transaction(payment: CollectiblePayment) -> Option<crate::money::tx::Tx> {
    Some(prepared(payment)?.tx)
}

const MINT: &str = "Mint(bytes32 nameKey,address buyer,address currency,uint256 price,uint256 nonce,uint64 deadline)";
// The same token pinned by UplinkCollectibles on Monad testnet.
const TEST_USDC: &str = "0x534b2f3A21130d7a60830c2Df862319e593943A3";
const MAX_CHECKOUT: i64 = 600;
const MAX_BINDING: i64 = 900;
const MAX_SECONDS: i64 = 8_640_000_000_000;
const SALE_PERCENT: u64 = 3;

wire! {
    /// Trusted host configuration, never a listing, plugin or directory reply.
    pub struct CollectibleNetwork {
        pub chain: i64,
        pub contract: String,
        pub registrar: String,
        /// None disables USDC. Never assume a mainnet token on the testnet.
        pub usdc: Option<String>,
    }
    /// A fresh lookup from the configured contract, tied to the name the host queried.
    pub struct CollectibleAlias {
        pub name: String,
        pub reply: String,
    }
    pub struct CollectibleOffer {
        /// None is an open listing. Some limits it to that buyer.
        pub buyer: Option<String>,
        pub price: CollectiblePrice,
        /// Exclusive Unix seconds.
        pub deadline: i64,
    }
    pub struct CollectibleView {
        pub name: String,
        pub owner: Option<String>,
        /// Absent until both the identity and the wallet approve a binding.
        pub identity: Option<String>,
        pub epoch: String,
        pub revision: String,
        pub offer: Option<CollectibleOffer>,
    }
    pub struct CollectiblePrimary {
        pub name: String,
        pub epoch: String,
    }
    /// A fresh lookup and the connected wallet. Supply the host clock in Unix milliseconds.
    pub struct CollectibleContext {
        pub network: CollectibleNetwork,
        pub alias: CollectibleAlias,
        pub wallet: String,
        pub now: i64,
    }
    /// Fresh UplinkNames.holderOf result and nonceOf(holder.id). The
    /// identity authorizes the existing release message, never an account move.
    pub struct CollectibleLegacy {
        pub holder: String,
        pub nonce: i64,
    }
    /// Trusted, fresh mainnet checkout inputs. The directory address comes
    /// from host configuration. A voucher or plugin may not select it.
    pub struct CollectibleCheckout {
        pub context: CollectibleContext,
        pub directory: String,
        /// The activated collection's priorityEndsAt(), Unix seconds.
        pub priority_ends_at: i64,
        /// Full 0x-prefixed mintNonce result from the collection.
        pub nonce: String,
        pub deadline: i64,
        /// Registrar voucher as 0x-prefixed r || s || v. Empty only for issuance.
        pub signature: String,
        pub legacy: CollectibleLegacy,
        /// mint, holderMint, or upgrade.
        pub mode: String,
    }
    pub struct CollectibleBinding {
        pub context: CollectibleContext,
        pub nonce: String,
        pub deadline: i64,
    }
    /// A gift is a safe transfer of one exact token. The original lookup
    /// pins the ownership epoch, listing and binding the sender reviewed.
    pub struct CollectibleGift {
        pub context: CollectibleContext,
        pub original: CollectibleAlias,
        pub recipient: String,
        /// Local confirmation expiry in seconds, not part of the ERC-721 calldata.
        pub until: i64,
    }
    /// One independently reviewed registration, binding or gift. Wallet nonce,
    /// gas limit and both fees per gas in wei are unsigned decimal strings.
    pub struct CollectiblePayment {
        pub checkout: Option<CollectibleCheckout>,
        pub binding: Option<CollectibleBinding>,
        pub gift: Option<CollectibleGift>,
        pub key: Vec<u8>,
        pub signature: Vec<u8>,
        pub reviewed: CollectibleReview,
        pub approved: bool,
        pub nonce: String,
        pub gas: String,
        pub tip: String,
        pub most: String,
    }
    /// A checkout names the helper as buyer. Delivery separately binds the payer and final owner.
    pub struct BatchAuthorization {
        pub checkout: CollectibleCheckout,
        pub recipient: String,
        pub delivery: String,
    }
    /// Supplied only by the app. The helper is a local deployment pin, never supplied by a plugin.
    pub struct BatchRegistration {
        pub helper: String,
        pub payer: String,
        pub key: Vec<u8>,
        pub items: Vec<BatchAuthorization>,
    }
    pub struct BatchRecipient {
        pub name: String,
        pub recipient: String,
    }
    pub struct BatchOrder {
        pub helper: String,
        pub payer: String,
        pub collection: String,
        pub rows: Vec<BatchRecipient>,
        pub deadline: i64,
        pub value: String,
        pub data: String,
    }
    pub struct BatchFees {
        pub nonce: String,
        pub gas: String,
        pub tip: String,
        pub most: String,
    }
    pub struct BatchApproval {
        pub order: BatchOrder,
        pub fees: BatchFees,
        pub maximum_fee: String,
        pub maximum_total: String,
    }
    pub struct BatchSettlement {
        /// In the reviewed order: minted, gifted or skipped.
        pub outcomes: Vec<String>,
        pub refunded: String,
    }
    pub struct CollectibleSent {
        pub raw: String,
        pub hash: String,
    }
    /// The buyer pays the agreed price and their own gas. The fee comes out of the price.
    pub struct CollectibleSaleQuote {
        pub price: CollectiblePrice,
        pub fee: CollectiblePrice,
        pub proceeds: CollectiblePrice,
    }
    /// Present the exact action and terms in native UI. Rebuild after confirmation,
    /// compare all fields, and abort if anything changed. No signature or payment is sent.
    pub struct CollectibleReview {
        pub action: String,
        pub name: String,
        pub chain: i64,
        pub contract: String,
        pub wallet: String,
        pub other: Option<String>,
        pub price: Option<CollectiblePrice>,
        /// Token contract, or the zero address for MON.
        pub currency: Option<String>,
        /// Native MON in wei to send with this transaction, as decimal digits.
        pub value: String,
        pub data: String,
        /// Only for USDC checkout. If needed, separately confirm this exact allowance
        /// on the currency contract, then re-check the purchase before signing.
        pub approval_data: Option<String>,
        /// Exclusive Unix seconds.
        pub deadline: Option<i64>,
        pub identity: Option<String>,
        pub clears_binding: bool,
        /// Present on a listing or purchase. Gifts and primary mints have no sale split.
        pub sale: Option<CollectibleSaleQuote>,
    }
}

calls! {
    now {
        /// The active mint price. A positive sale price is chosen independently by its seller.
        pub fn collectible_mint_price(symbol: &str) -> Option<CollectiblePrice> {
            collectible_mint_quote(MONAD.id, symbol)
        }
        /// Calldata for a direct finalized read. No arbitrary function or token id is accepted.
        pub fn collectible_read(typed: &str, field: &str) -> Option<String> {
            let method = match field {
                "lookup" => "lookup(bytes32)",
                "bindingNonce" => "bindingNonce(bytes32)",
                "mintNonce" => "mintNonce(bytes32)",
                "holder" => "holderOf(bytes32)",
                _ => return None,
            };
            Some(call(method, &[word(&tradable(typed)?.key)]))
        }
        /// Decode the collection's lookup result. Missing, malformed or unknown answers are never a free name.
        pub fn collectible_view(network: CollectibleNetwork, alias: CollectibleAlias, now: i64) -> Option<CollectibleView> {
            view(&network.checked()?, &alias, seconds(now)?)
        }
        /// Choose only an alias freshly bound to this account's public key. To recheck a saved primary, include its epoch.
        /// Never fall through to a different alias after a transfer, even when the same wallet bought the token back.
        pub fn collectible_primary(network: CollectibleNetwork, aliases: Vec<CollectibleAlias>, typed: &str, key: &[u8], epoch: Option<&str>, now: i64) -> Option<CollectiblePrimary> {
            public_point(key)?;
            let selected = tradable(typed)?.name;
            let mut matches = aliases.iter().filter(|alias| crate::signed::tidy_username(&alias.name) == selected);
            let chosen = view(&network.checked()?, matches.next()?, seconds(now)?)?;
            if matches.next().is_some() || chosen.identity.as_deref() != Some(&name_of(key)?) || epoch.is_some_and(|it| it != chosen.epoch) {
                return None;
            }
            Some(CollectiblePrimary { name: selected, epoch: chosen.epoch })
        }
        /// A registrar-authorized testnet mint. Mainnet also requires the live directory reads in collectibleCheckout.
        /// Nonce is the full direct mintNonce reply and deadline is in Unix seconds.
        pub fn collectible_mint(context: CollectibleContext, symbol: &str, nonce: &str, deadline: i64, signature: &str) -> Option<CollectibleReview> {
            if context.network.chain != 10143 { return None; }
            Current::read(context)?.checkout(symbol, nonce, deadline, signature, None)
        }
        /// A legacy release is a separate authorization. Only the pinned testnet directory is supported.
        pub fn collectible_release_words(context: CollectibleContext, legacy: CollectibleLegacy, deadline: i64) -> Option<Vec<u8>> {
            Some(Current::read(context)?.legacy(&legacy, deadline)?.1)
        }
        /// Submit a verified legacy release and checkout together. If the transaction
        /// fails, the directory must reconcile both contracts before releasing the hold.
        pub fn collectible_upgrade(context: CollectibleContext, symbol: &str, nonce: &str, deadline: i64, signature: &str,
                                   legacy: CollectibleLegacy, release: &[u8]) -> Option<CollectibleReview> {
            let state = Current::read(context)?;
            let (key, words) = state.legacy(&legacy, deadline)?;
            if !verify(&key, &words, release) { return None; }
            let point = public_point(&key)?;
            let fields = [point[33..].try_into().ok()?, uint(deadline)?, release.get(..32)?.try_into().ok()?, release.get(32..)?.try_into().ok()?];
            let mut review = state.checkout(symbol, nonce, deadline, signature, Some(fields))?;
            review.identity = Some(name_of(&key)?);
            Some(review)
        }
        /// A direct gift transfers only the token. It clears any identity binding and sale.
        pub fn collectible_gift(context: CollectibleContext, recipient: &str) -> Option<CollectibleReview> {
            let state = Current::owned(context)?;
            let other = state.other(recipient)?;
            let data = call("safeTransferFrom(address,address,uint256)", &[word(&state.wallet), word(&other), state.key]);
            state.review("gift", data, Some(other), None, None)
        }
        /// A private sale to the specified wallet, or a public listing only when buyer is explicitly absent.
        pub fn collectible_list(context: CollectibleContext, buyer: Option<&str>, symbol: &str, typed: &str, deadline: i64) -> Option<CollectibleReview> {
            let state = Current::owned(context)?;
            if deadline <= state.now || deadline > MAX_SECONDS {
                return None;
            }
            let buyer = match buyer { Some(it) => Some(state.other(it)?), None => None };
            let amount = collectible_price(symbol, typed)?;
            let data = call("list(bytes32,address,address,uint256,uint64)", &[
                state.key, word(buyer.as_deref().unwrap_or(NOWHERE)), word(&state.network.currency(symbol)?), amount.word()?, uint(deadline)?,
            ]);
            state.review("list", data, buyer, Some(amount), Some(deadline))
        }
        /// Cancel this wallet's live listing.
        pub fn collectible_cancel(context: CollectibleContext) -> Option<CollectibleReview> {
            let state = Current::owned(context)?;
            state.view.offer.as_ref()?;
            state.review("cancel", call("cancel(bytes32)", &[state.key]), None, None, None)
        }
        /// Check the seller, revision, currency and exact base units against the offer the person saw.
        pub fn collectible_buy(context: CollectibleContext, seller: &str, revision: &str, symbol: &str, units: &str) -> Option<CollectibleReview> {
            let state = Current::read(context)?;
            let seller = state.other(seller)?;
            let offer = state.view.offer.as_ref()?;
            if state.view.owner.as_ref() != Some(&seller) || state.view.revision != revision || offer.price.units != units
                || offer.price.symbol != symbol || offer.buyer.as_ref().is_some_and(|buyer| buyer != &state.wallet) {
                return None;
            }
            let data = call("buy(bytes32,uint256,address,uint256)", &[
                state.key, Amount::read(revision)?.word(), word(&state.network.currency(symbol)?), offer.price.word()?,
            ]);
            state.review("buy", data, Some(seller), Some(offer.price.clone()), Some(offer.deadline))
        }
        /// The message the account approves for this wallet, token, ownership epoch, binding nonce and deadline.
        pub fn collectible_binding_words(context: CollectibleContext, nonce: &str, deadline: i64) -> Option<Vec<u8>> {
            Current::owned(context)?.binding_words(nonce, deadline)
        }
        /// Check the account's signature before asking the owner wallet to confirm the same binding.
        pub fn collectible_bind(context: CollectibleContext, nonce: &str, deadline: i64, key: &[u8], signature: &[u8]) -> Option<CollectibleReview> {
            let state = Current::owned(context)?;
            let point = public_point(key)?;
            if !verify(key, &state.binding_words(nonce, deadline)?, signature) {
                return None;
            }
            let data = call("bind(bytes32,bytes32,bytes32,uint64,bytes32,bytes32)", &[
                state.key, point[1..33].try_into().ok()?, point[33..].try_into().ok()?, uint(deadline)?,
                signature.get(..32)?.try_into().ok()?, signature.get(32..)?.try_into().ok()?,
            ]);
            let mut review = state.review("bind", data, None, None, Some(deadline))?;
            review.identity = Some(name_of(key)?);
            Some(review)
        }
        /// Detach the alias and invalidate prior binding authorizations. Account and wallet stay intact.
        pub fn collectible_unbind(context: CollectibleContext) -> Option<CollectibleReview> {
            let state = Current::owned(context)?;
            state.review("unbind", call("unbind(bytes32)", &[state.key]), None, None, None)
        }
        /// The exact issuance price for this chain. Mainnet checkout takes only MON.
        pub fn collectible_mint_quote(chain: i64, symbol: &str) -> Option<CollectiblePrice> {
            if !(cfg!(test) && chain == 10143 || chain == MONAD.id && symbol == "MON") {
                return None;
            }
            collectible_price(symbol, "1")
        }
        /// Exact decimal base units. Mainnet's 3% fee rounds down, with a 34-unit minimum listing price.
        pub fn collectible_sale_quote(chain: i64, symbol: &str, units: &str) -> Option<CollectibleSaleQuote> {
            let gross = Amount::read(units)?;
            let (fee, proceeds) = split_sale(chain, gross)?;
            Some(CollectibleSaleQuote { price: price(symbol, gross)?, fee: price(symbol, fee)?, proceeds: price(symbol, proceeds)? })
        }
        /// After explicit native confirmation, re-read the wallet, chain, lookup, nonce and clock.
        /// Only an exact match to the signed, displayed checkout can proceed to the wallet.
        pub fn collectible_confirm_mint(context: CollectibleContext, symbol: &str, nonce: &str, deadline: i64,
                                        signature: &str, reviewed: CollectibleReview, approved: bool) -> Option<CollectibleReview> {
            if !approved { return None; }
            let fresh = collectible_mint(context, symbol, nonce, deadline, signature)?;
            (fresh == reviewed).then_some(fresh)
        }
        /// Read nonceOf from the configured UplinkNames directory at the same block as holderOf.
        pub fn collectible_nonce_read(key: &[u8]) -> Option<String> {
            Some(call("nonceOf(bytes16)", &[checkout::account(key)?]))
        }
        /// Issuer only. Sign this raw EIP-712 digest after checking the hold and holder rights.
        pub fn collectible_checkout_digest(checkout: CollectibleCheckout, key: &[u8]) -> Option<Vec<u8>> {
            if !checkout.signature.is_empty() { return None; }
            Some(Live::read(checkout, key)?.digest.to_vec())
        }
        /// An account signs these exact bytes for a single atomic mainnet upgrade.
        /// This is never a standalone directory release or a wallet signature.
        pub fn collectible_upgrade_words(checkout: CollectibleCheckout, key: &[u8]) -> Option<Vec<u8>> {
            Live::verified(checkout, key)?.upgrade_words()
        }
        /// Review one mainnet registration. Only an upgrade needs a P-256 account signature.
        pub fn collectible_checkout(checkout: CollectibleCheckout, key: &[u8], signature: &[u8]) -> Option<CollectibleReview> {
            Live::verified(checkout, key)?.review(signature)
        }
        /// Recheck the signed price, buyer, directory state and exact calldata after explicit approval.
        pub fn collectible_confirm_checkout(checkout: CollectibleCheckout, key: &[u8], signature: &[u8], reviewed: CollectibleReview, approved: bool) -> Option<CollectibleReview> {
            if !approved { return None; }
            let fresh = collectible_checkout(checkout, key, signature)?;
            (fresh == reviewed).then_some(fresh)
        }
        /// Recheck the ownership epoch, wallet, binding nonce and identity proof after explicit approval.
        pub fn collectible_confirm_bind(context: CollectibleContext, nonce: &str, deadline: i64, key: &[u8], signature: &[u8], reviewed: CollectibleReview, approved: bool) -> Option<CollectibleReview> {
            if !approved { return None; }
            let fresh = collectible_bind(context, nonce, deadline, key, signature)?;
            (fresh == reviewed).then_some(fresh)
        }
        /// Rebuild the complete call from both issuer signatures for every reviewed name.
        pub fn collectible_batch_order(request: BatchRegistration) -> Option<BatchOrder> {
            batch::order(request)
        }
        /// Validate fee bounds and calculate exact upfront cost in wei.
        pub fn collectible_batch_approval(request: BatchRegistration, fees: BatchFees) -> Option<BatchApproval> {
            batch::approval(request, fees)
        }
        /// Recheck the approvals, recipients, price, fees and time immediately before signing.
        pub fn collectible_batch_hash(request: BatchRegistration, review: BatchApproval, approved: bool, now: i64) -> Option<Vec<u8>> {
            batch::hash(request, review, approved, now)
        }
        /// Verify the payer signature on this exact reviewed batch.
        pub fn collectible_batch_signed(request: BatchRegistration, review: BatchApproval, approved: bool, now: i64, signature: &[u8]) -> Option<CollectibleSent> {
            batch::signed(request, review, approved, now, signature)
        }
        /// Verify a successful finalized receipt from the configured helper, including each final recipient and refund.
        pub fn collectible_batch_settlement(order: BatchOrder, hash: &str, receipt: &str) -> Option<BatchSettlement> {
            batch::settlement(order, hash, receipt)
        }
        /// Raw EIP-1559 digest for the configured mainnet wallet. Only a revalidated registration, binding or gift is eligible.
        pub fn collectible_tx_hash(payment: CollectiblePayment) -> Option<Vec<u8>> {
            Some(prepared(payment)?.digest.to_vec())
        }
        /// Verify the wallet's 65-byte signature and return the signed bytes and expected transaction hash. No submission.
        pub fn collectible_signed_tx(payment: CollectiblePayment, signature: &[u8]) -> Option<CollectibleSent> {
            prepared(payment)?.signed(signature)
        }
    }
}

fn split_sale(chain: i64, gross: Amount) -> Option<(Amount, Amount)> {
    if gross.is_zero() {
        return None;
    }
    if cfg!(test) && chain == 10143 {
        return Some((Amount::default(), gross));
    }
    if chain != MONAD.id {
        return None;
    }
    // Divide first so that even the largest uint256 can be quoted. Allocate
    // all fractional rounding to the seller, matching Solidity's floor.
    let (hundreds, rest) = gross.split(100);
    let from_rest = rest * SALE_PERCENT / 100;
    let fee = hundreds.times(SALE_PERCENT.into())?.plus(from_rest.into())?;
    let proceeds = hundreds.times((100 - SALE_PERCENT).into())?.plus((rest - from_rest).into())?;
    (!fee.is_zero()).then_some((fee, proceeds))
}

impl CollectibleNetwork {
    fn checked(self) -> Option<Self> {
        let pinned_usdc = if self.chain == MONAD.id {
            USDC.token?
        } else if cfg!(test) && self.chain == 10143 {
            TEST_USDC
        } else {
            return None;
        };
        let contract = read_payee(&self.contract)?;
        let registrar = read_payee(&self.registrar)?;
        let usdc = match self.usdc {
            Some(coin) => Some(read_payee(&coin).filter(|coin| coin == pinned_usdc)?),
            None => None,
        };
        if contract == registrar || usdc.as_ref().is_some_and(|token| token == &contract || token == &registrar) {
            return None;
        }
        Some(Self { contract, registrar, usdc, ..self })
    }
    fn currency(&self, symbol: &str) -> Option<String> {
        match symbol {
            "MON" => Some(NOWHERE.into()),
            "USDC" => self.usdc.clone(),
            _ => None,
        }
    }
}

impl CollectiblePrice {
    fn word(&self) -> Option<Word> {
        Some(Amount::read(&self.units)?.word())
    }
}

fn seconds(ms: i64) -> Option<i64> {
    (0..=MAX_SECONDS * 1000).contains(&ms).then_some(ms / 1000)
}

fn uint(value: i64) -> Option<Word> {
    Some(Amount::from(u64::try_from(value).ok()?).word())
}

fn address(value: &Word) -> Option<String> {
    (value[..12] == [0; 12]).then(|| crate::crypto::checksummed(&hex(&value[12..])))
}

fn view(network: &CollectibleNetwork, alias: &CollectibleAlias, now: i64) -> Option<CollectibleView> {
    let name = tradable(&alias.name)?.name;
    let raw = unhex(alias.reply.strip_prefix("0x").filter(|digits| digits.len() == 512)?)?;
    let [owner, id, epoch, revision, buyer, currency, units, deadline] = raw.as_chunks::<32>().0 else { return None };
    let owner = address(owner)?;
    let epoch = Amount::from_word(epoch);
    let revision = Amount::from_word(revision);
    let identity = (id[..16] != [0; 16]).then(|| hex(&id[..16]));
    if id[16..] != [0; 16] || revision < epoch {
        return None;
    }
    let owner = if owner == NOWHERE {
        if raw.iter().any(|&byte| byte != 0) {
            return None;
        }
        None
    } else {
        if epoch.is_zero() || owner == network.contract {
            return None;
        }
        Some(owner)
    };
    let buyer = address(buyer)?;
    let currency = address(currency)?;
    let amount = Amount::from_word(units);
    let deadline = Amount::from_word(deadline).int()?;
    let offer = if amount.is_zero() {
        if buyer != NOWHERE || currency != NOWHERE || deadline != 0 {
            return None;
        }
        None
    } else {
        split_sale(network.chain, amount)?;
        if deadline == 0 || deadline > MAX_SECONDS || Some(&buyer) == owner.as_ref() || buyer == network.contract {
            return None;
        }
        let symbol = if currency == NOWHERE {
            "MON"
        } else if network.usdc.as_ref() == Some(&currency) {
            "USDC"
        } else {
            return None;
        };
        let buyer = (buyer != NOWHERE).then_some(buyer);
        (deadline > now).then_some(CollectibleOffer { buyer, price: price(symbol, amount)?, deadline })
    };
    Some(CollectibleView { name, owner, identity, epoch: epoch.digits(), revision: revision.digits(), offer })
}

struct Current {
    network: CollectibleNetwork,
    wallet: String,
    key: Word,
    view: CollectibleView,
    now: i64,
}

impl Current {
    fn read(input: CollectibleContext) -> Option<Self> {
        let network = input.network.checked()?;
        let wallet = read_payee(&input.wallet).filter(|wallet| wallet != &network.contract)?;
        let now = seconds(input.now)?;
        let view = view(&network, &input.alias, now)?;
        let key = word(&crate::account::profile::usernames::name_key(&view.name));
        Some(Self { network, wallet, key, view, now })
    }
    fn owned(input: CollectibleContext) -> Option<Self> {
        let state = Self::read(input)?;
        (state.view.owner.as_ref() == Some(&state.wallet)).then_some(state)
    }
    fn other(&self, address: &str) -> Option<String> {
        read_payee(address).filter(|other| other != &self.wallet && other != &self.network.contract)
    }
    fn authorization(&self, deadline: i64, window: i64) -> Option<Word> {
        (deadline > self.now && deadline <= self.now + window).then_some(uint(deadline)?)
    }
    fn mint_digest(&self, currency: &str, price: &CollectiblePrice, nonce: &str, deadline: i64) -> Option<Word> {
        if self.view.owner.is_some() {
            return None;
        }
        let domain = Domain { name: "Uplink Collectibles", version: "1", chain: self.network.chain, contract: &self.network.contract };
        let fields = [self.key, word(&self.wallet), word(currency), price.word()?, read_word(nonce)?, self.authorization(deadline, MAX_CHECKOUT)?];
        Some(domain.hash_to_sign(MINT, &fields))
    }
    fn legacy(&self, legacy: &CollectibleLegacy, deadline: i64) -> Option<([u8; 33], Vec<u8>)> {
        self.authorization(deadline, MAX_CHECKOUT)?;
        // UplinkNames is pinned only on testnet. Never sign a mainnet upgrade
        // using another chain's release domain, even if the keys match.
        if self.network.chain != 10143 || self.view.owner.is_some() || legacy.holder.len() > 1024 {
            return None;
        }
        let held = names::read_holder(&legacy.holder)??;
        let key: [u8; 33] = held.key.try_into().ok()?;
        public_point(&key)?;
        let words = names::signed_bytes(10143, names::CONTRACT, Act::Release, &self.key, &key, u64::try_from(legacy.nonce).ok()?, deadline);
        Some((key, words))
    }
    fn checkout(&self, symbol: &str, nonce: &str, deadline: i64, signature: &str, release: Option<[Word; 4]>) -> Option<CollectibleReview> {
        let amount = collectible_mint_quote(self.network.chain, symbol)?;
        let token = self.network.currency(symbol)?;
        let digest = self.mint_digest(&token, &amount, nonce, deadline)?;
        let signed = self.voucher(&digest, signature)?;
        self.issuance(amount, token, deadline, signed, release.map_or(Issue::Mint, Issue::Upgrade))
    }
    fn voucher(&self, digest: &Word, signature: &str) -> Option<Signature> {
        let signed = read_signature(signature)?;
        (matches!(signed[64], 27 | 28) && signer(digest, &signed)? == self.network.registrar).then_some(signed)
    }
    fn issuance(&self, amount: CollectiblePrice, token: String, deadline: i64, signed: Signature, issue: Issue) -> Option<CollectibleReview> {
        // The head contains a byte offset to the 65-byte signature, padded to three words.
        let mut fields = vec![self.key];
        let (action, method, offset) = match issue {
            Issue::Upgrade(_) => ("upgrade", "upgrade(bytes32,address,uint256,uint64,bytes,bytes32,uint64,bytes32,bytes32)", 9 * 32),
            Issue::Holder(id) => {
                fields.push(id);
                ("holderMint", "holderMint(bytes32,bytes16,address,uint256,uint64,bytes)", 6 * 32)
            }
            Issue::Mint => ("mint", "mint(bytes32,address,uint256,uint64,bytes)", 5 * 32),
        };
        fields.extend([word(&token), amount.word()?, uint(deadline)?, uint(offset)?]);
        if let Issue::Upgrade(release) = issue {
            fields.extend(release);
        }
        fields.push(uint(65)?);
        let mut data = call(method, &fields);
        data.push_str(&hex(&signed));
        data.push_str(&"00".repeat(31));
        self.review(action, data, None, Some(amount), Some(deadline))
    }
    fn binding_words(&self, nonce: &str, deadline: i64) -> Option<Vec<u8>> {
        self.authorization(deadline, MAX_BINDING)?;
        Some(
            [
                b"uplink-collectible-bind v1\n".as_slice(),
                &uint(self.network.chain)?,
                &word(&self.network.contract)[12..],
                &self.key,
                &word(&self.wallet)[12..],
                &Amount::read(&self.view.epoch)?.word(),
                &read_word(nonce)?,
                &deadline.to_be_bytes(),
            ]
            .concat(),
        )
    }
    fn review(
        &self,
        action: &str,
        data: String,
        other: Option<String>,
        price: Option<CollectiblePrice>,
        deadline: Option<i64>,
    ) -> Option<CollectibleReview> {
        let currency = match &price {
            Some(price) => Some(self.network.currency(&price.symbol)?),
            None => None,
        };
        let pays = matches!(action, "mint" | "holderMint" | "upgrade" | "buy");
        let approval_data = match &price {
            Some(price) if price.symbol == "USDC" && pays => Some(call("approve(address,uint256)", &[word(&self.network.contract), price.word()?])),
            _ => None,
        };
        let value = match &price {
            Some(price) if price.symbol == "MON" && pays => price.units.clone(),
            _ => "0".into(),
        };
        let sale = if matches!(action, "list" | "buy") {
            let amount = price.as_ref()?;
            Some(collectible_sale_quote(self.network.chain, &amount.symbol, &amount.units)?)
        } else {
            None
        };
        Some(CollectibleReview {
            action: action.into(),
            name: self.view.name.clone(),
            chain: self.network.chain,
            contract: self.network.contract.clone(),
            wallet: self.wallet.clone(),
            other,
            price,
            currency,
            value,
            data,
            approval_data,
            deadline,
            identity: self.view.identity.clone(),
            clears_binding: matches!(action, "gift" | "buy" | "unbind"),
            sale,
        })
    }
}

enum Issue {
    Mint,
    Holder(Word),
    Upgrade([Word; 4]),
}

#[cfg(test)]
mod tests;
