//! Fixed-price USDC checkout for prefunded Stardust. No caller selects a
//! spender, token, recipient or chain. Each approval and the purchase require
//! separate reviews, rebuilt from fresh agreed reads before signing.
use super::{
    deployment::ACTIVE,
    signed::{count_of, whole},
};
use crate::json::Json;
use crate::money::amount::{Amount, coins, parse_coins};
use crate::money::chain::{MONAD, USDC, read_payee, same_address};
use crate::money::collectibles::monad::{BatchFees, CollectibleSent};
use crate::money::tx::{Signature, Tx, Word, call, keccak, read_word, signer, word};
use crate::running::Core;
use crate::{calls, wire};

#[cfg(test)]
mod tests;

const MICRO: i64 = 1_000_000;
const MAX_USDC: i64 = 1_000;
const MAX_RATE: i64 = 1_000_000;
const MAX_SUPPLY: i64 = 1_000_000_000;

// Both Monad deployments are fixed. The reserve sale's activated flag
// latches at its first Safe unpause. Never roll back on a pause or sellout.
const NEXT_SALE: &str = "0xe85c7ff317ef84f08645d4160209b540d5649e7f";
const NEXT_RUNTIME: &str = "0x5227160636d016d03850b33b92a4d76ddc8a59f04b81501221d1117a08c8da56";
const DAILY_CAP: i64 = 1_500_000;
const SALE: &str = "0x692b0ff75a7583e01c758421850aa4f7e9583d5b";
const RUNTIME: &str = "0x0f64201c247c3baecd7329ecf6c052ade3e738fe61bfd7d0eba63515c3dc2229";
const PROCEEDS: &str = "0xbeb2836305ef8a5d8968200e344c8cc709252a45";
const SAFE: &str = "0x39fe23cbfab7df7df07940749596dc210bae6d06";
const SALE_RATE: i64 = 2_000;
const PILOT_CAP: i64 = 50_000;

wire! {
    pub struct StardustSale {
        pub chain: i64,
        pub sale: String,
        pub code_hash: String,
        pub usdc: String,
        pub sdust: String,
        pub treasury: String,
    }
    pub struct StardustSalePrice {
        /// Exact USDC display amount and decimal base units.
        pub usdc: String,
        pub units: String,
        /// Whole SDUST received and whole SDUST per USDC.
        pub stardust: i64,
        pub rate: i64,
    }
    pub struct StardustSaleReads {
        /// Verify the pilot Safe or recurring sale treasury at the agreed block.
        pub recipient: String,
        pub rate: String,
        pub available: String,
        pub quote: String,
        pub balance: String,
        pub allowance: String,
    }
    /// Read at one agreed block. The runtime hash and six read replies are
    /// 0x-prefixed words. The host supplies the clock and the selected wallet.
    pub struct StardustSaleSnapshot {
        pub chain: i64,
        pub buyer: String,
        pub typed: String,
        pub code_hash: String,
        pub recipient: String,
        pub rate: String,
        pub available: String,
        pub quote: String,
        pub balance: String,
        pub allowance: String,
        /// Unix seconds, kept across reviews of the same purchase.
        pub deadline: i64,
        /// Current Unix milliseconds.
        pub now: i64,
    }
    pub struct StardustSaleOrder {
        /// Binds approvals, payments and receipt recovery to one exact spender.
        pub sale: String,
        pub buyer: String,
        pub to: String,
        pub data: String,
        /// reset, approve or buy. Native value is always zero.
        pub action: String,
        pub price: StardustSalePrice,
        pub deadline: i64,
    }
    pub struct StardustSaleReview {
        pub order: StardustSaleOrder,
        pub fees: BatchFees,
        /// Maximum network fee in wei, separate from the USDC price.
        pub maximum_fee: String,
    }
}

calls! {
    now {
        /// Absent until a deployment has been pinned in this version.
        pub fn stardust_sale() -> Option<StardustSale> {
            self::pins(SALE)
        }
        pub fn stardust_reserve_sale() -> Option<StardustSale> {
            self::pins(NEXT_SALE)
        }
        pub fn stardust_sale_activation() -> String {
            call("activated()", &[])
        }
        pub fn stardust_sale_select(activated: &str) -> Option<StardustSale> {
            match self::decode(activated)?.int()? {
                0 => self::pins(SALE),
                1 => self::pins(NEXT_SALE),
                _ => None,
            }
        }
        /// Pure display preview. Neither this rate nor this result authorizes an order.
        pub fn stardust_sale_preview(typed: &str, rate: i64) -> Option<StardustSalePrice> {
            self::preview(typed, rate)
        }
        /// A nonzero available() comes only from an unpaused, funded sale.
        pub fn stardust_sale_open(code_hash: &str, recipient: &str, rate: &str, available: &str) -> bool {
            self::sale_open(code_hash, recipient, rate, available)
        }
        pub fn stardust_sale_rate(rate: &str) -> Option<i64> {
            self::rate_of(rate)
        }
        pub fn stardust_sale_inventory(available: &str) -> Option<i64> {
            self::inventory(available)
        }
        /// A display hint only. An invalid balance or price may never enable a payment.
        pub fn stardust_sale_funds(balance: &str, typed: &str) -> bool {
            self::decode(balance).zip(self::micro(typed)).is_some_and(|(have, units)| have >= Amount::from(units as u64))
        }
        /// Restore only expected receipt fields after an interruption. A past order
        /// cannot be signed without a separate live snapshot and explicit review.
        pub fn stardust_sale_replay(sale: &str, buyer: &str, typed: &str, rate: i64, deadline: i64, action: &str) -> Option<StardustSaleOrder> {
            self::replay(sale, buyer, typed, rate, deadline, action)
        }
        pub fn stardust_sale_reads(sale: &str, buyer: &str, typed: &str) -> Option<StardustSaleReads> {
            self::reads(sale, buyer, typed)
        }
        /// Only a current exact allowance permits the atomic buy. Restore a
        /// different allowance to zero before requesting the intended amount.
        pub fn stardust_sale_order(snapshot: StardustSaleSnapshot) -> Option<StardustSaleOrder> {
            self::order(&snapshot)
        }
        pub fn stardust_sale_review(snapshot: StardustSaleSnapshot, fees: BatchFees) -> Option<StardustSaleReview> {
            self::review(&snapshot, fees)
        }
        /// Recheck the reviewed transaction before calling either wallet.
        pub fn stardust_sale_hash(snapshot: StardustSaleSnapshot, review: StardustSaleReview, approved: bool) -> Option<Vec<u8>> {
            Some(keccak(&self::transaction(&snapshot, &review, approved)?.unsigned()).to_vec())
        }
        pub fn stardust_sale_signed(snapshot: StardustSaleSnapshot, review: StardustSaleReview, approved: bool, signature: &[u8]) -> Option<CollectibleSent> {
            self::signed(&snapshot, &review, approved, signature)
        }
        /// Check each provider's finalized receipt independently. A successful
        /// approval does not establish delivery of any SDUST.
        pub fn stardust_sale_receipt(order: StardustSaleOrder, hash: &str, receipt: &str) -> bool {
            self::settled(&order, hash, receipt).is_some()
        }
    }
    turn {
        /// Ask only the connected account named in the reviewed sale.
        pub fn wallet_stardust_sale(core: &mut Core, number: u32, topic: &str, snapshot: StardustSaleSnapshot, review: StardustSaleReview, approved: bool) {
            crate::money::wallet::submit_checkout(core, number, |it, now| it.stardust_sale(topic, snapshot, review, approved, now));
        }
    }
}

fn pins(contract: &str) -> Option<StardustSale> {
    let (contract, hash, recipient) = if same_address(contract, SALE) {
        (SALE, RUNTIME.to_owned(), PROCEEDS)
    } else if same_address(contract, NEXT_SALE) {
        (NEXT_SALE, NEXT_RUNTIME.to_owned(), PROCEEDS)
    } else {
        return None;
    };
    let sale = read_payee(contract)?;
    let treasury = read_payee(recipient)?;
    let usdc = read_payee(&USDC.token?.to_ascii_lowercase())?;
    let sdust = read_payee(&ACTIVE.token.to_ascii_lowercase())?;
    if ACTIVE.chain != MONAD.id
        || USDC.chain.id != MONAD.id
        || read_word(&hash)? == [0; 32]
        || usdc == sdust
        || [usdc.as_str(), sdust.as_str(), &treasury].contains(&sale.as_str())
        || treasury == usdc
        || treasury == sdust
    {
        return None;
    }
    Some(StardustSale { chain: MONAD.id, sale, code_hash: hash, usdc, sdust, treasury })
}

fn buyer(pin: &StardustSale, address: &str) -> Option<String> {
    let wallet = read_payee(address)?;
    (![&pin.sale, &pin.usdc, &pin.sdust, &pin.treasury].contains(&&wallet)).then_some(wallet)
}

fn micro(typed: &str) -> Option<i64> {
    if typed.len() > 64 {
        return None;
    }
    let amount = parse_coins(typed, USDC.places)?.int()?;
    (1..=MAX_USDC * MICRO).contains(&amount).then_some(amount)
}

fn preview(typed: &str, rate: i64) -> Option<StardustSalePrice> {
    let units = micro(typed)?;
    if !(1..=MAX_RATE).contains(&rate) {
        return None;
    }
    let scaled = units.checked_mul(rate)?;
    if scaled % MICRO != 0 {
        return None;
    }
    Some(StardustSalePrice { usdc: coins(Amount::from(units as u64), USDC.places), units: units.to_string(), stardust: scaled / MICRO, rate })
}

fn decode(raw: &str) -> Option<Amount> {
    Some(Amount::from_word(&read_word(raw)?))
}

fn rate_of(raw: &str) -> Option<i64> {
    decode(raw)?.int().filter(|rate| (1..=MAX_RATE).contains(rate))
}

fn inventory(raw: &str) -> Option<i64> {
    count_of(decode(raw)?).filter(|n| (0..=MAX_SUPPLY).contains(n))
}

fn reads(sale: &str, address: &str, typed: &str) -> Option<StardustSaleReads> {
    let pin = pins(sale)?;
    let payer = word(&buyer(&pin, address)?);
    Some(StardustSaleReads {
        recipient: call(if pin.code_hash == RUNTIME { "pilotRecipient()" } else { "treasury()" }, &[]),
        rate: call("rate()", &[]),
        available: call("available()", &[]),
        quote: call("quote(uint256)", &[Amount::from(micro(typed)? as u64).word()]),
        balance: call("balanceOf(address)", &[payer]),
        allowance: call("allowance(address,address)", &[payer, word(&pin.sale)]),
    })
}

fn cost(price: &StardustSalePrice) -> Option<Amount> {
    Amount::read(&price.units)
}

fn order_for(pin: &StardustSale, buyer: String, price: StardustSalePrice, deadline: i64, action: &str) -> Option<StardustSaleOrder> {
    let amount = cost(&price)?.word();
    let (to, data) = match action {
        "reset" | "approve" => {
            let unit = if action == "approve" { amount } else { [0; 32] };
            (pin.usdc.clone(), call("approve(address,uint256)", &[word(&pin.sale), unit]))
        }
        "buy" => (
            pin.sale.clone(),
            call("buy(uint256,uint256,uint256)", &[amount, whole(price.stardust)?.word(), Amount::from(u64::try_from(deadline).ok()?).word()]),
        ),
        _ => return None,
    };
    Some(StardustSaleOrder { sale: pin.sale.clone(), buyer, price, deadline, action: action.into(), to, data })
}

fn replay(sale: &str, address: &str, typed: &str, rate: i64, deadline: i64, action: &str) -> Option<StardustSaleOrder> {
    if deadline <= 0 {
        return None;
    }
    let pin = pins(sale)?;
    order_for(&pin, buyer(&pin, address)?, preview(typed, rate)?, deadline, action)
}

fn sale_open(code_hash: &str, recipient: &str, rate: &str, available: &str) -> bool {
    let (expected, cap) = match code_hash {
        RUNTIME => (SAFE, PILOT_CAP),
        NEXT_RUNTIME => (PROCEEDS, DAILY_CAP),
        _ => return false,
    };
    read_word(recipient) == Some(word(expected)) && rate_of(rate) == Some(SALE_RATE) && inventory(available).is_some_and(|n| (1..=cap).contains(&n))
}

fn order(s: &StardustSaleSnapshot) -> Option<StardustSaleOrder> {
    let pin = pins(if s.code_hash == NEXT_RUNTIME { NEXT_SALE } else { SALE })?;
    let payer = buyer(&pin, &s.buyer)?;
    let now = s.now / 1000;
    let price = preview(&s.typed, rate_of(&s.rate)?)?;
    let amount = cost(&price)?;
    if s.chain != pin.chain
        || !sale_open(&s.code_hash, &s.recipient, &s.rate, &s.available)
        || read_word(&s.code_hash)? != read_word(&pin.code_hash)?
        || now <= 0
        || s.deadline <= now + 4
        || s.deadline > now + 600
        || decode(&s.quote)? != whole(price.stardust)?
        || inventory(&s.available)? < price.stardust
        || decode(&s.balance)? < amount
    {
        return None;
    }
    let allowance = decode(&s.allowance)?;
    let action = if allowance == amount {
        "buy"
    } else if allowance.is_zero() {
        "approve"
    } else {
        "reset"
    };
    order_for(&pin, payer, price, s.deadline, action)
}

fn fees_for(order: &StardustSaleOrder, fees: &BatchFees) -> Option<Tx> {
    let number = |digits: &str| Amount::read(digits).filter(|amount| amount.digits() == digits);
    let tx = Tx {
        chain: MONAD.id,
        nonce: number(&fees.nonce)?,
        tip: number(&fees.tip)?,
        most: number(&fees.most)?,
        gas: number(&fees.gas)?,
        to: order.to.clone(),
        value: Amount::default(),
        data: order.data.clone(),
    };
    // Ceiling only. The host still quotes the observed estimate with 15% headroom.
    // A cold Monad fork with Circle's proxy exceeded 120k for approval and 300k for purchase.
    let cap = if order.action == "buy" { 400_000 } else { 160_000 };
    if !(21_000..=cap).contains(&tx.gas.int()?)
        || tx.nonce.int().is_none()
        || tx.tip > tx.most
        || !(1..=250_000_000_000).contains(&tx.most.int()?)
        || tx.tip.int()? > 5_000_000_000
    {
        return None;
    }
    Some(tx)
}

fn review(s: &StardustSaleSnapshot, fees: BatchFees) -> Option<StardustSaleReview> {
    let order = order(s)?;
    let maximum_fee = fees_for(&order, &fees)?.most_fee()?.digits();
    Some(StardustSaleReview { order, fees, maximum_fee })
}

fn transaction(s: &StardustSaleSnapshot, shown: &StardustSaleReview, approved: bool) -> Option<Tx> {
    if !approved || review(s, shown.fees.clone())?.ne(shown) {
        return None;
    }
    fees_for(&shown.order, &shown.fees)
}

fn signed(s: &StardustSaleSnapshot, shown: &StardustSaleReview, approved: bool, signature: &[u8]) -> Option<CollectibleSent> {
    let tx = transaction(s, shown, approved)?;
    let signature: &Signature = signature.try_into().ok()?;
    if !matches!(signature[64], 27 | 28) || signer(&keccak(&tx.unsigned()), signature)? != shown.order.buyer {
        return None;
    }
    let (raw, hash) = tx.signed(signature);
    Some(CollectibleSent { raw, hash })
}

pub(in crate::money) fn peer_params(mut s: StardustSaleSnapshot, shown: &StardustSaleReview, approved: bool, wallet: &str, now: i64) -> Option<Json> {
    if !same_address(wallet, &shown.order.buyer) {
        return None;
    }
    s.now = now;
    let tx = transaction(&s, shown, approved)?;
    Some(crate::json!([crate::json!({
        "from": shown.order.buyer.as_str(), "to": tx.to.as_str(), "data": tx.data.as_str(),
        "value": tx.value.hex(), "gas": tx.gas.hex(), "nonce": tx.nonce.hex(),
        "maxFeePerGas": tx.most.hex(), "maxPriorityFeePerGas": tx.tip.hex()
    })]))
}

// A finalized successful buy must prove both transfers and the sale event,
// in that order, from exactly the reviewed contracts. No extra transfer or
// removed log can turn a partial fill into a receipt.
fn settled(order: &StardustSaleOrder, hash: &str, receipt: &str) -> Option<()> {
    if receipt.len() > 131_072 || read_word(hash)? == [0; 32] {
        return None;
    }
    let pin = pins(&order.sale)?;
    let canonical = replay(&order.sale, &order.buyer, &order.price.usdc, order.price.rate, order.deadline, &order.action)?;
    if &canonical != order {
        return None;
    }
    let receipt = Json::read(receipt)?;
    if receipt.get_str("status")? != "0x1"
        || read_word(receipt.get_str("transactionHash")?)? != read_word(hash)?
        || read_payee(receipt.get_str("from")?)? != order.buyer
        || read_payee(receipt.get_str("to")?)? != order.to
    {
        return None;
    }
    let paid = cost(&order.price)?.word();
    let delivered = whole(order.price.stardust)?.word();
    let buyer = word(&order.buyer);
    let sale = word(&pin.sale);
    let transfer = keccak(b"Transfer(address,address,uint256)");
    let approved = keccak(b"Approval(address,address,uint256)");
    let purchase = keccak(b"Purchased(address,uint256,uint256)");
    let buying = order.action == "buy";
    let mut step = 0;
    for log in receipt.get("logs")?.list()? {
        let address = log.get_str("address")?;
        let usdc = same_address(address, &pin.usdc);
        let sdust = same_address(address, &pin.sdust);
        let registrar = same_address(address, &pin.sale);
        if !usdc && !sdust && !registrar {
            continue;
        }
        if log.get("removed").is_some_and(|v| v.bool() != Some(false)) {
            return None;
        }
        let raw = log.get("topics")?.list()?;
        if raw.len() > 4 {
            return None;
        }
        let topics = raw.iter().map(|it| read_word(it.str()?)).collect::<Option<Vec<Word>>>()?;
        let data = log.get_str("data")?;
        match topics.as_slice() {
            [event, owner, spender] if *event == approved && usdc => {
                let expected = if order.action == "approve" { paid } else { [0; 32] };
                if *owner != buyer || *spender != sale || read_word(data)? != expected {
                    return None;
                }
                if !buying {
                    step += 1;
                }
            }
            [event, from, to] if *event == transfer && buying => {
                let expected = match step {
                    0 if usdc => (buyer, word(&pin.treasury), paid),
                    1 if sdust => (sale, buyer, delivered),
                    _ => return None,
                };
                if (*from, *to, read_word(data)?) != expected {
                    return None;
                }
                step += 1;
            }
            [event, payer] if *event == purchase && registrar && buying && step == 2 && *payer == buyer => {
                if !data.eq_ignore_ascii_case(&crate::money::tx::hexed(&[paid, delivered].concat())) {
                    return None;
                }
                step += 1;
            }
            [event, ..] if *event != approved && *event != transfer && *event != purchase => continue,
            _ => return None,
        }
    }
    (step == if buying { 3 } else { 1 }).then_some(())
}
