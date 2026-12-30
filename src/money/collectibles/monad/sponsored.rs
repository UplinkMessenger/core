//! Gas-sponsored checkout on Monad. A collection voucher authorizes 1 MON
//! from the registrar. The wallet approves a specific token or exact amount,
//! separately from the purpose-bound registration or resale signature.
use super::*;
use crate::json::Json;
use crate::money::chain::read_hash;
use crate::money::stardust::{deployment::ACTIVE, signed::whole};
use crate::money::tx::{Tx, hexed, keccak};

mod market;
#[cfg(test)]
mod tests;

const COLLECTION: &str = "0x914c2cc6966be297b95217a4eac0799e6896afbf";
const DIRECTORY: &str = "0xc7d1a734ebe3dfffa1327dcfaa1df4558a13d8ea";
const BATCH: &str = "0x3706ba2996fb2e59e2c2c86136d9a6d2d3a525e1";
const TREASURY: &str = "0xbeb2836305ef8a5d8968200e344c8cc709252a45";
const PURCHASE: &str = "Purchase(bytes32 registration,address token,address treasury,uint256 amount,address buyer,uint256 nonce,uint64 deadline)";
const COST: i64 = 5000;
const REGISTRATION: &str = "Registration(bytes32 checkout,uint8 mode,address buyer,uint256 nonce)";
const REGISTER: &str = "register((bytes32,bytes16,uint8,address,uint64,uint256),bytes,bytes,bytes,bytes)";
const DELIVERY_WORDS: &[u8] = b"uplink-stardust-delivery v1\n";

wire! {
    /// One sponsored registration. The host pins the router address and runtime, verifies
    /// its exact allowance, and reads all state independently of the issuer and plugins.
    pub struct SponsoredRegistration {
        pub checkout: CollectibleCheckout,
        pub helper: String,
        pub buyer: String,
        /// The issuer's 65-byte signature binding this checkout to the final wallet.
        pub delivery: String,
        /// Current registration router nonce in canonical decimal, distinct from the collection nonce.
        pub nonce: String,
        pub key: Vec<u8>,
        /// Empty before approval. For upgrade, both 64-byte identity signatures in order.
        pub proof: Vec<u8>,
    }
    pub struct SponsoredReview {
        pub name: String,
        pub helper: String,
        pub buyer: String,
        pub nonce: String,
        pub purchase: String,
        pub deadline: i64,
        /// Whole, spendable Stardust. The buyer pays no MON.
        pub count: i64,
        pub mode: String,
        pub checkout: String,
    }
    /// Host pins the router. Amount is an exact base-unit amount, or zero for a seller's per-token ERC-721 approval.
    pub struct StardustApproval {
        pub helper: String,
        pub owner: String,
        pub name: String,
        pub purpose: String,
        pub amount: String,
        pub fees: BatchFees,
    }
    /// Host checks the current owner, ownership epoch, revision and router listing nonce.
    pub struct StardustListing {
        pub helper: String,
        pub name: String,
        pub seller: String,
        /// Zero address for an open offer.
        pub buyer: String,
        pub price: String,
        pub epoch: String,
        pub revision: String,
        pub nonce: String,
        pub deadline: i64,
    }
    pub struct StardustSaleQuote {
        pub price: String,
        pub fee: String,
        pub proceeds: String,
        /// Full EIP-712 listing digest.
        pub listing: String,
    }
    pub struct StardustTrade {
        pub listing: StardustListing,
        pub buyer: String,
        pub nonce: String,
        pub deadline: i64,
        pub seller_signature: String,
    }
    pub struct StardustCancel {
        pub helper: String,
        pub name: String,
        pub seller: String,
        pub epoch: String,
        pub nonce: String,
        pub deadline: i64,
    }
    pub struct SponsoredData {
        pub data: String,
        pub signature: String,
        pub proof: String,
    }
}

calls! {
    now {
        /// Review an authenticated registration for 5,000 SDUST, with the token going to the signing wallet.
        pub fn collectible_sponsored_review(request: SponsoredRegistration) -> Option<SponsoredReview> {
            self::review(request)
        }
        /// For a directory upgrade only, the second identity message binds the delivery wallet.
        pub fn collectible_sponsored_words(request: SponsoredRegistration) -> Option<Vec<u8>> {
            self::words(request)
        }
        /// Rebuild the exact Stardust purchase after approval. No arbitrary typed data or transaction is accepted.
        pub fn collectible_sponsored_hash(request: SponsoredRegistration, review: SponsoredReview, approved: bool, now: i64) -> Option<Vec<u8>> {
            self::hash(request, review, approved, now)
        }
        /// Verify the payer's signature and recover the only allowed registration call and proof.
        pub fn collectible_sponsored_data(request: SponsoredRegistration, review: SponsoredReview, approved: bool, now: i64, signature: &[u8]) -> Option<SponsoredData> {
            self::data(request, review, approved, now, signature)
        }
        /// A finalized successful receipt must prove payment to the treasury and delivery of the original NFT.
        pub fn collectible_sponsored_settled(review: SponsoredReview, hash: &str, receipt: &str, sponsor: &str) -> bool {
            self::settled(review, hash, receipt, sponsor).is_some()
        }
        /// Issue only exact ERC-20 or per-name ERC-721 approvals on chain 143. Never set operator approval.
        pub fn stardust_approval_hash(approval: StardustApproval, approved: bool) -> Option<Vec<u8>> {
            Some(keccak(&market::approval(&approval, approved)?.unsigned()).to_vec())
        }
        /// Return only a signature matching the exact reviewed approval and account.
        pub fn stardust_approval_signed(approval: StardustApproval, approved: bool, signature: &[u8]) -> Option<CollectibleSent> {
            market::approval_signed(approval, approved, signature)
        }
        /// The contract floors the 3% fee in base units. All remaining units go to the seller.
        pub fn stardust_sale_quote(listing: StardustListing, now: i64) -> Option<StardustSaleQuote> {
            market::quote(&listing, now)
        }
        /// Sign the seller’s offer for this exact ownership epoch, revision and listing nonce.
        pub fn stardust_listing_hash(listing: StardustListing, approved: bool, now: i64) -> Option<Vec<u8>> {
            approved.then_some(market::listing(&listing, now)?.to_vec())
        }
        /// Check the owner’s listing signature before sending it to the marketplace.
        pub fn stardust_listing_signed(listing: StardustListing, approved: bool, now: i64, signature: &[u8]) -> Option<String> {
            let hash = market::listing(&listing, now)?;
            approved.then_some(hexed(&checked_signature(&hash, signature, &listing.seller)?))
        }
        /// A buyer’s purchase binds the verified listing, buyer nonce and checkout deadline.
        pub fn stardust_buy_hash(trade: StardustTrade, approved: bool, now: i64) -> Option<Vec<u8>> {
            approved.then_some(market::buy(&trade, now)?.to_vec())
        }
        pub fn stardust_buy_data(trade: StardustTrade, approved: bool, now: i64, signature: &[u8]) -> Option<String> {
            market::buy_data(&trade, approved, now, signature)
        }
        pub fn stardust_buy_settled(trade: StardustTrade, hash: &str, receipt: &str, sponsor: &str) -> bool {
            market::buy_settled(&trade, hash, receipt, sponsor).is_some()
        }
        /// Cancel this seller’s listing nonce without transferring or approving the NFT.
        pub fn stardust_cancel_hash(cancel: StardustCancel, approved: bool, now: i64) -> Option<Vec<u8>> {
            approved.then_some(market::cancel(&cancel, now)?.to_vec())
        }
        pub fn stardust_cancel_data(cancel: StardustCancel, approved: bool, now: i64, signature: &[u8]) -> Option<String> {
            market::cancel_data(&cancel, approved, now, signature)
        }
        pub fn stardust_cancel_settled(cancel: StardustCancel, hash: &str, receipt: &str, sponsor: &str) -> bool {
            market::cancel_settled(&cancel, hash, receipt, sponsor).is_some()
        }
    }
}

fn nonce(text: &str) -> Option<Word> {
    Amount::read(text).filter(|n| n.digits() == text).map(|n| n.word())
}

pub(super) fn registration(helper: &str, checkout: Word, mode: Word, buyer: &str, nonce: Word) -> Word {
    domain(helper).hash_to_sign(REGISTRATION, &[checkout, mode, word(buyer), nonce])
}

fn domain(helper: &str) -> Domain<'_> {
    Domain { name: "Uplink Stardust Registrar", version: "1", chain: MONAD.id, contract: helper }
}

fn purchase(helper: &str, registration: Word, buyer: Word, nonce: Word, deadline: Word) -> Option<Word> {
    Some(domain(helper).hash_to_sign(PURCHASE, &[registration, word(ACTIVE.token), word(TREASURY), whole(COST)?.word(), buyer, nonce, deadline]))
}

fn checked_signature(digest: &Word, signature: &[u8], owner: &str) -> Option<Signature> {
    let signature: Signature = signature.try_into().ok()?;
    (matches!(signature[64], 27 | 28) && signer(digest, &signature)? == read_payee(owner)?).then_some(signature)
}

fn checked_wallet(raw: &str) -> Option<String> {
    if raw.len() != 42 {
        return None;
    }
    let addr = read_payee(raw)?;
    (![COLLECTION, DIRECTORY, BATCH, ACTIVE.token, ACTIVE.bridge, USDC.token?, TREASURY].iter().any(|a| a.eq_ignore_ascii_case(&addr)))
        .then_some(addr)
}

fn checked_name(raw: &str) -> Option<Word> {
    let name = tradable(raw)?;
    (name.name == raw).then(|| word(&name.key))
}

fn mode(name: &str) -> Option<Word> {
    uint(match name {
        "mint" => 0,
        "holderMint" => 1,
        "upgrade" => 2,
        _ => return None,
    })
}

struct Validated {
    review: SponsoredReview,
    fields: [Word; 6],
    voucher: Signature,
    delivery: Signature,
    proof: Vec<Word>,
    registration: Word,
}

impl Validated {
    fn read(request: SponsoredRegistration, signing: bool) -> Option<Self> {
        let SponsoredRegistration { checkout, helper, buyer, delivery, nonce: serial, key, proof } = request;
        let account = checkout::account(&key)?;
        let helper = checked_wallet(&helper)?;
        let buyer = checked_wallet(&buyer)?;
        let network = checkout.context.network.clone().checked()?;
        if !network.contract.eq_ignore_ascii_case(COLLECTION)
            || !checkout.directory.eq_ignore_ascii_case(DIRECTORY)
            || network.chain != MONAD.id
            || helper == buyer
            || read_payee(&checkout.context.wallet)? != helper
            || network.registrar == helper
            || network.registrar == buyer
        {
            return None;
        }

        let name = tradable(&checkout.context.alias.name)?;
        if name.name != checkout.context.alias.name {
            return None;
        }
        let deadline = checkout.deadline;
        let operation = checkout.mode.clone();
        let holder = if operation == "holderMint" { account } else { [0; 32] };
        let kind = mode(&operation)?;
        let nonce = nonce(&serial)?;
        let voucher = read_signature(&checkout.signature)?;
        let live = Live::verified(checkout, &key)?;
        let registration = registration(&helper, live.digest, kind, &buyer, nonce);
        let delivery = read_signature(&delivery)?;
        if !matches!(delivery[64], 27 | 28) || signer(&registration, &delivery)? != network.registrar {
            return None;
        }

        // Upgrades need both the directory release and an approval of the final
        // recipient. The collection's own upgrade is addressed to the helper.
        let mut payload = Vec::new();
        if operation == "upgrade" && (signing || !proof.is_empty()) {
            let (release, acceptance) = proof.split_at_checked(64)?;
            let words = [DELIVERY_WORDS, &registration].concat();
            if !verify(&key, &live.upgrade_words()?, release) || !verify(&key, &words, acceptance) {
                return None;
            }
            payload.push(public_point(&key)?[33..].try_into().ok()?);
            payload.extend_from_slice(proof.as_chunks::<32>().0);
        } else if !proof.is_empty() {
            return None;
        }
        let fields = [word(&name.key), holder, kind, word(&buyer), uint(deadline)?, nonce];
        let payment = purchase(&helper, registration, word(&buyer), nonce, uint(deadline)?)?;
        let review = SponsoredReview {
            name: name.name,
            helper,
            buyer,
            nonce: serial,
            purchase: hexed(&payment),
            deadline,
            count: COST,
            mode: operation,
            checkout: hexed(&live.digest),
        };
        Some(Self { review, fields, voucher, delivery, proof: payload, registration })
    }

    fn approved(request: SponsoredRegistration, review: SponsoredReview, yes: bool, now: i64) -> Option<Self> {
        let time = seconds(now)?;
        if !yes || review.deadline <= time + 4 || review.deadline > time + MAX_CHECKOUT {
            return None;
        }
        let validated = Self::read(request, true)?;
        (validated.review == review).then_some(validated)
    }

    fn digest(&self) -> Option<Word> {
        read_word(&self.review.purchase)
    }
}

fn review(request: SponsoredRegistration) -> Option<SponsoredReview> {
    Some(Validated::read(request, false)?.review)
}

fn words(request: SponsoredRegistration) -> Option<Vec<u8>> {
    let item = Validated::read(request, false)?;
    (item.review.mode == "upgrade").then(|| [DELIVERY_WORDS, &item.registration].concat())
}

fn hash(request: SponsoredRegistration, review: SponsoredReview, yes: bool, now: i64) -> Option<Vec<u8>> {
    Some(Validated::approved(request, review, yes, now)?.digest()?.to_vec())
}

fn data(request: SponsoredRegistration, review: SponsoredReview, yes: bool, now: i64, signature: &[u8]) -> Option<SponsoredData> {
    let item = Validated::approved(request, review, yes, now)?;
    let signature = checked_signature(&item.digest()?, signature, &item.review.buyer)?;
    // Six static tuple fields, four offsets, then three length-prefixed
    // signatures (65 bytes padded to 96) and the optional identity proof.
    let mut fields = item.fields.to_vec();
    fields.extend([uint(320)?, uint(448)?, uint(576)?, uint(704)?]);
    for signed in [item.voucher, item.delivery, signature] {
        batch::push_signature(&mut fields, signed);
    }
    fields.push(uint((item.proof.len() * 32) as i64)?);
    fields.extend_from_slice(&item.proof);
    Some(SponsoredData { data: call(REGISTER, &fields), signature: hexed(&signature), proof: hexed(&item.proof.concat()) })
}

// The host separately checks block finality and the transaction input.
// Require the treasury transfer, the native mint, the delivery and
// the registrar's final confirmation in contract order. Other logs such
// as directory releases and binding changes are not evidence of payment.
fn settled(review: SponsoredReview, hash: &str, receipt: &str, sponsor: &str) -> Option<()> {
    if review.count != COST {
        return None;
    }
    let receipt = checked_receipt(&review.helper, &review.buyer, hash, receipt, sponsor)?;
    let router = checked_wallet(&review.helper)?;
    let buyer = checked_wallet(&review.buyer)?;
    let nonce = nonce(&review.nonce)?;
    let digest = registration(&router, read_word(&review.checkout)?, mode(&review.mode)?, &buyer, nonce);
    let payment = purchase(&router, digest, word(&buyer), nonce, uint(review.deadline)?)?;
    let name = tradable(&review.name)?;
    if payment != read_word(&review.purchase)? || name.name != review.name {
        return None;
    }

    let zero = [0; 32];
    let key = word(&name.key);
    let owner = word(&buyer);
    let helper = word(&router);
    let cost = whole(COST)?.word();
    let mon = collectible_mint_quote(MONAD.id, "MON")?.word()?;
    let transfer = keccak(b"Transfer(address,address,uint256)");
    let minted = keccak(b"Minted(bytes32,address,address,uint256)");
    let registered = keccak(b"Registered(bytes32,address,bytes32,uint256)");
    let expected: [Event; 5] = [
        (ACTIVE.token, &[transfer, owner, word(TREASURY)], &[cost]),
        (COLLECTION, &[transfer, zero, helper, key], &[]),
        (COLLECTION, &[minted, key, helper], &[zero, mon]),
        (COLLECTION, &[transfer, helper, owner, key], &[]),
        (&router, &[registered, key, owner, payment], &[nonce]),
    ];
    evidence(&receipt, &router, &expected)
}

fn checked_receipt(helper: &str, wallet: &str, hash: &str, receipt: &str, sponsor: &str) -> Option<Json> {
    if receipt.len() > 524_288 {
        return None;
    }
    let receipt = Json::read(receipt)?;
    let router = read_payee(helper)?;
    let buyer = read_payee(wallet)?;
    let sponsor = read_payee(sponsor)?;
    if buyer == router
        || buyer == sponsor
        || router == sponsor
        || receipt.get_str("status")? != "0x1"
        || read_hash(receipt.get_str("transactionHash")?)? != read_hash(hash)?
        || read_payee(receipt.get_str("to")?)? != router
        || read_payee(receipt.get_str("from")?)? != sponsor
    {
        return None;
    }
    Some(receipt)
}

type Event<'a> = (&'a str, &'a [Word], &'a [Word]);

fn evidence(receipt: &Json, router: &str, expected: &[Event<'_>]) -> Option<()> {
    let transfer = keccak(b"Transfer(address,address,uint256)");
    let mut evidence = expected.iter();
    for event in receipt.get("logs")?.list()? {
        let emitter = event.get_str("address")?;
        if ![ACTIVE.token, COLLECTION, router].iter().any(|a| a.eq_ignore_ascii_case(emitter)) {
            continue;
        }
        if event.get("removed").is_some_and(|v| v.bool() != Some(false)) {
            return None;
        }
        let topics = event.get("topics")?.list()?;
        let kind = read_word(topics.first()?.str()?)?;
        if kind != transfer && !expected.iter().any(|(_, topics, _)| topics[0] == kind) {
            continue;
        }
        let (address, expected_topics, data) = evidence.next()?;
        if !address.eq_ignore_ascii_case(emitter)
            || topics.len() != expected_topics.len()
            || !topics.iter().zip(*expected_topics).all(|(a, b)| a.str().and_then(read_word).as_ref() == Some(b))
            || !event.get_str("data")?.eq_ignore_ascii_case(&hexed(&data.concat()))
        {
            return None;
        }
    }
    evidence.next().is_none().then_some(())
}
