//! Native approval and secondary-market signatures. The app supplies the
//! pinned router and fresh collection and router reads. Never sign a contract
//! address, approval method or calldata taken from a marketplace plugin.
use super::*;

const LISTING: &str =
    "Listing(bytes32 nameKey,address seller,address buyer,uint256 price,uint256 epoch,uint256 revision,uint256 nonce,uint64 deadline)";
const BUY: &str = "Buy(bytes32 listing,address buyer,uint256 nonce,uint64 deadline)";
const CANCEL: &str = "Cancel(bytes32 nameKey,address seller,uint256 epoch,uint256 nonce,uint64 deadline)";
const BUY_CALL: &str = "buy((bytes32,address,address,uint256,uint256,uint256,uint256,uint64),address,uint256,uint64,bytes,bytes)";
const CANCEL_CALL: &str = "cancelWithSig(bytes32,address,uint256,uint256,uint64,bytes)";

fn number(value: &str) -> Option<Amount> {
    Amount::read(value).filter(|n| n.digits() == value)
}

// The live router requires at least the same 5,000 SDUST as a new registration.
// The token cap is also an upper bound, including for the initial approval.
fn price(value: &str) -> Option<Amount> {
    let amount = number(value)?;
    (amount >= whole(COST)? && amount <= whole(1_000_000_000)?).then_some(amount)
}

fn parties(helper: &str, owner: &str) -> Option<(String, String)> {
    let router = checked_wallet(helper)?;
    let wallet = checked_wallet(owner)?;
    (wallet != router).then_some((router, wallet))
}

pub(super) fn approval(a: &StardustApproval, approved: bool) -> Option<Tx> {
    if !approved {
        return None;
    }
    let (router, _) = parties(&a.helper, &a.owner)?;
    let key = checked_name(&a.name)?;
    let (token, unit) = match a.purpose.as_str() {
        "sell" if a.amount == "0" => (COLLECTION, key),
        "mint" if number(&a.amount)? == whole(COST)? => (ACTIVE.token, whole(COST)?.word()),
        "buy" => (ACTIVE.token, price(&a.amount)?.word()),
        _ => return None,
    };
    let tx = Tx {
        chain: MONAD.id,
        nonce: number(&a.fees.nonce)?,
        tip: number(&a.fees.tip)?,
        most: number(&a.fees.most)?,
        gas: number(&a.fees.gas)?,
        to: token.into(),
        value: Amount::default(),
        data: call("approve(address,uint256)", &[word(&router), unit]),
    };
    if !(21_000..=90_000).contains(&tx.gas.int()?)
        || tx.nonce.int().is_none()
        || tx.tip > tx.most
        || !(1..=200_000_000_000).contains(&tx.most.int()?)
        || tx.tip.int()? > 5_000_000_000
    {
        return None;
    }
    Some(tx)
}

pub(super) fn approval_signed(a: StardustApproval, approved: bool, signature: &[u8]) -> Option<CollectibleSent> {
    let tx = approval(&a, approved)?;
    let signed = checked_signature(&keccak(&tx.unsigned()), signature, &a.owner)?;
    let (raw, hash) = tx.signed(&signed);
    Some(CollectibleSent { raw, hash })
}

fn list_fields(s: &StardustListing) -> Option<[Word; 8]> {
    let (router, seller) = parties(&s.helper, &s.seller)?;
    let buyer = if s.buyer == NOWHERE { NOWHERE.into() } else { checked_wallet(&s.buyer)? };
    let epoch = number(&s.epoch)?;
    let revision = number(&s.revision)?;
    if epoch.is_zero() || revision < epoch || buyer == seller || buyer == router || !(1..=MAX_SECONDS).contains(&s.deadline) {
        return None;
    }
    Some([
        checked_name(&s.name)?,
        word(&seller),
        word(&buyer),
        price(&s.price)?.word(),
        epoch.word(),
        revision.word(),
        nonce(&s.nonce)?,
        uint(s.deadline)?,
    ])
}

pub(super) fn listing(s: &StardustListing, now: i64) -> Option<Word> {
    if s.deadline <= seconds(now)? + 4 {
        return None;
    }
    Some(domain(&s.helper).hash_to_sign(LISTING, &list_fields(s)?))
}

pub(super) fn quote(s: &StardustListing, now: i64) -> Option<StardustSaleQuote> {
    let digest = listing(s, now)?;
    let (fee, proceeds) = split_sale(MONAD.id, price(&s.price)?)?;
    Some(StardustSaleQuote { price: s.price.clone(), fee: fee.digits(), proceeds: proceeds.digits(), listing: hexed(&digest) })
}

fn within(deadline: i64, now: i64) -> Option<()> {
    let time = seconds(now)?;
    (deadline > time + 4 && deadline <= time + MAX_CHECKOUT && deadline <= MAX_SECONDS).then_some(())
}

fn authorized_listing(trade: &StardustTrade) -> Option<(Word, Signature)> {
    let s = &trade.listing;
    let fields = list_fields(s)?;
    let buyer = word(&parties(&s.helper, &trade.buyer)?.1);
    if trade.deadline > s.deadline || trade.deadline <= 0 || fields[1] == buyer || (fields[2] != [0; 32] && fields[2] != buyer) {
        return None;
    }
    let digest = domain(&s.helper).hash_to_sign(LISTING, &fields);
    let signature = checked_signature(&digest, &read_signature(&trade.seller_signature)?, &s.seller)?;
    Some((digest, signature))
}

pub(super) fn buy(t: &StardustTrade, now: i64) -> Option<Word> {
    within(t.deadline, now)?;
    let (digest, _) = authorized_listing(t)?;
    Some(domain(&t.listing.helper).hash_to_sign(BUY, &[digest, word(&t.buyer), nonce(&t.nonce)?, uint(t.deadline)?]))
}

pub(super) fn buy_data(t: &StardustTrade, approved: bool, now: i64, signature: &[u8]) -> Option<String> {
    if !approved {
        return None;
    }
    let signed = checked_signature(&buy(t, now)?, signature, &t.buyer)?;
    let mut data = list_fields(&t.listing)?.to_vec();
    data.extend([word(&t.buyer), nonce(&t.nonce)?, uint(t.deadline)?, uint(13 * 32)?, uint(17 * 32)?]);
    batch::push_signature(&mut data, read_signature(&t.seller_signature)?);
    batch::push_signature(&mut data, signed);
    Some(call(BUY_CALL, &data))
}

pub(super) fn buy_settled(t: &StardustTrade, hash: &str, raw: &str, sponsor: &str) -> Option<()> {
    let s = &t.listing;
    let receipt = checked_receipt(&s.helper, &t.buyer, hash, raw, sponsor)?;
    let (listing, _) = authorized_listing(t)?;
    let price = price(&s.price)?;
    let (fee, net) = split_sale(MONAD.id, price)?;
    let name = checked_name(&s.name)?;
    let buyer = word(&t.buyer);
    let seller = word(&s.seller);
    let transfer = keccak(b"Transfer(address,address,uint256)");
    let sold = keccak(b"Sold(bytes32,address,address,uint256,uint256,bytes32,uint256)");
    let expected: [Event; 4] = [
        (ACTIVE.token, &[transfer, buyer, word(TREASURY)], &[fee.word()]),
        (ACTIVE.token, &[transfer, buyer, seller], &[net.word()]),
        (COLLECTION, &[transfer, seller, buyer, name], &[]),
        (&s.helper, &[sold, name, seller, buyer], &[price.word(), fee.word(), listing, nonce(&t.nonce)?]),
    ];
    evidence(&receipt, &s.helper, &expected)
}

fn cancel_fields(c: &StardustCancel) -> Option<[Word; 5]> {
    let (_, seller) = parties(&c.helper, &c.seller)?;
    let epoch = number(&c.epoch)?;
    if epoch.is_zero() {
        return None;
    }
    Some([checked_name(&c.name)?, word(&seller), epoch.word(), nonce(&c.nonce)?, uint(c.deadline)?])
}

pub(super) fn cancel(c: &StardustCancel, now: i64) -> Option<Word> {
    within(c.deadline, now)?;
    Some(domain(&c.helper).hash_to_sign(CANCEL, &cancel_fields(c)?))
}

pub(super) fn cancel_data(c: &StardustCancel, approved: bool, now: i64, signature: &[u8]) -> Option<String> {
    if !approved {
        return None;
    }
    let signed = checked_signature(&cancel(c, now)?, signature, &c.seller)?;
    let mut data = cancel_fields(c)?.to_vec();
    data.push(uint(6 * 32)?);
    batch::push_signature(&mut data, signed);
    Some(call(CANCEL_CALL, &data))
}

pub(super) fn cancel_settled(c: &StardustCancel, hash: &str, raw: &str, sponsor: &str) -> Option<()> {
    let receipt = checked_receipt(&c.helper, &c.seller, hash, raw, sponsor)?;
    let [key, seller, _, serial, _] = cancel_fields(c)?;
    let cancelled = keccak(b"Cancelled(bytes32,address,uint256)");
    evidence(&receipt, &c.helper, &[(&c.helper, &[cancelled, key, seller], &[serial])])
}
