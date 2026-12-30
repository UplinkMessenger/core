//! Native batch checkout. The only caller allowed to supply deployment pins
//! and chain reads is Uplink. Never decode a plugin's proposed transaction.
use super::*;
use crate::json::Json;
use crate::money::chain::read_hash;
use crate::money::tx::{Tx, hexed, keccak};
use std::collections::HashSet;

const MAX: usize = 50;
const MON_WEI: u64 = 1_000_000_000_000_000_000;
const REGISTER: &str = "register((bytes32,bytes16,address,uint64,bytes,bytes)[])";
const DELIVERY: &str = "Delivery(bytes32 checkout,address payer,address recipient)";

pub(super) fn delivery(helper: &str, checkout: Word, payer: &str, recipient: &str) -> Word {
    let domain = Domain { name: "Uplink Batch Registrar", version: "1", chain: MONAD.id, contract: helper };
    domain.hash_to_sign(DELIVERY, &[checkout, word(payer), word(recipient)])
}

fn units(count: usize) -> Option<Amount> {
    Amount::from(MON_WEI).times(Amount::from(count as u64))
}

pub(super) fn push_signature(out: &mut Vec<Word>, signature: Signature) {
    out.push(Amount::from(65).word());
    let mut padded = [0; 96];
    padded[..65].copy_from_slice(&signature);
    out.extend_from_slice(padded.as_chunks::<32>().0);
}

pub(super) fn order(request: BatchRegistration) -> Option<BatchOrder> {
    let BatchRegistration { helper, payer, key, items } = request;
    let count = items.len();
    if !(1..=MAX).contains(&count) {
        return None;
    }
    let account = checkout::account(&key)?;
    let helper = read_payee(&helper)?;
    let payer = read_payee(&payer)?;
    let first = &items.first()?.checkout;
    let network = first.context.network.clone().checked()?;
    let directory = read_payee(&first.directory)?;
    let end = first.priority_ends_at;
    let blocked = [&network.contract, &directory, &network.registrar];
    if blocked.contains(&&helper)
        || blocked.contains(&&payer)
        || payer == helper
        || [Some(helper.as_str()), Some(payer.as_str())].contains(&USDC.token)
    {
        return None;
    }
    let mut seen = HashSet::new();
    let mut rows = Vec::with_capacity(count);
    let mut deadline = i64::MAX;
    // Dynamic tuple offsets are relative to the word after the array length.
    // Six head words, followed by two padded 65-byte signatures per tuple.
    let mut data = vec![uint(32)?, uint(count as i64)?];
    for i in 0..count {
        data.push(uint(((count + 14 * i) * 32) as i64)?);
    }
    for item in items {
        let checkout = item.checkout;
        let recipient = read_payee(&item.recipient)?;
        let name = tradable(&checkout.context.alias.name)?;
        if !seen.insert(name.key.clone())
            || name.name != checkout.context.alias.name
            || checkout.context.network.clone().checked()? != network
            || read_payee(&checkout.directory)? != directory
            || checkout.priority_ends_at != end
            || read_payee(&checkout.context.wallet)? != helper
            || recipient == helper
            || blocked.contains(&&recipient)
            || Some(recipient.as_str()) == USDC.token
        {
            return None;
        }
        let holder = match checkout.mode.as_str() {
            "mint" => [0; 32],
            "holderMint" => account,
            _ => return None,
        };
        let expiry = checkout.deadline;
        let voucher = read_signature(&checkout.signature)?;
        let live = Live::verified(checkout, &key)?;
        let digest = delivery(&helper, live.digest, &payer, &recipient);
        let proof = read_signature(&item.delivery)?;
        if !matches!(proof[64], 27 | 28) || signer(&digest, &proof)? != network.registrar {
            return None;
        }
        deadline = deadline.min(expiry);
        data.extend([word(&name.key), holder, word(&recipient), uint(expiry)?, uint(6 * 32)?, uint(10 * 32)?]);
        push_signature(&mut data, voucher);
        push_signature(&mut data, proof);
        rows.push(BatchRecipient { name: name.name, recipient });
    }
    Some(BatchOrder { helper, payer, collection: network.contract, rows, deadline, value: units(count)?.digits(), data: call(REGISTER, &data) })
}

fn transaction(order: &BatchOrder, fees: &BatchFees) -> Option<Tx> {
    let number = |s: &str| Amount::read(s).filter(|n| n.digits() == s);
    let tx = Tx {
        chain: MONAD.id,
        nonce: number(&fees.nonce)?,
        gas: number(&fees.gas)?,
        tip: number(&fees.tip)?,
        most: number(&fees.most)?,
        to: order.helper.clone(),
        value: number(&order.value)?,
        data: order.data.clone(),
    };
    let rows = order.rows.len() as i64;
    if !(100_000 + rows * 465_000..=300_000 + rows * 580_000).contains(&tx.gas.int()?)
        || tx.nonce.int().is_none()
        || tx.tip > tx.most
        || !(1..=250_000_000_000).contains(&tx.most.int()?)
    {
        return None;
    }
    Some(tx)
}

pub(super) fn approval(request: BatchRegistration, fees: BatchFees) -> Option<BatchApproval> {
    let order = order(request)?;
    let tx = transaction(&order, &fees)?;
    let fee = tx.most_fee()?;
    Some(BatchApproval { order, fees, maximum_fee: fee.digits(), maximum_total: tx.value.plus(fee)?.digits() })
}

fn approved(request: BatchRegistration, review: &BatchApproval, yes: bool, now: i64) -> Option<Tx> {
    let until = review.order.deadline;
    let time = seconds(now)?;
    if !yes || until <= time + 4 || until > time + MAX_CHECKOUT || approval(request, review.fees.clone())?.ne(review) {
        return None;
    }
    transaction(&review.order, &review.fees)
}

pub(super) fn hash(request: BatchRegistration, review: BatchApproval, yes: bool, now: i64) -> Option<Vec<u8>> {
    Some(keccak(&approved(request, &review, yes, now)?.unsigned()).to_vec())
}

pub(super) fn signed(request: BatchRegistration, review: BatchApproval, yes: bool, now: i64, signature: &[u8]) -> Option<CollectibleSent> {
    let tx = approved(request, &review, yes, now)?;
    let signature: &Signature = signature.try_into().ok()?;
    if !matches!(signature[64], 27 | 28) || signer(&keccak(&tx.unsigned()), signature)? != review.order.payer {
        return None;
    }
    let (raw, hash) = tx.signed(signature);
    Some(CollectibleSent { raw, hash })
}

// A successful row emits the original NFT's mint transfer, the paid mint,
// delivery to the reviewed recipient and only then the helper's Registered.
// A skipped row rolls back all three collection events.
#[derive(PartialEq)]
enum Delivery {
    Empty,
    Received,
    Paid,
    Delivered,
}

// The host must first agree on finality, sender, transaction hash and block
// across its providers. Reject missing, extra, spoofed or reordered results.
pub(super) fn settlement(order: BatchOrder, hash: &str, receipt: &str) -> Option<BatchSettlement> {
    if receipt.len() > 524288 || !(1..=MAX).contains(&order.rows.len()) {
        return None;
    }
    let receipt = Json::read(receipt)?;
    if receipt.get_str("status")? != "0x1"
        || read_hash(receipt.get_str("transactionHash")?)? != read_hash(hash)?
        || read_payee(receipt.get_str("to")?)? != order.helper
        || read_payee(receipt.get_str("from")?)? != order.payer
        || read_payee(&order.collection)? == order.helper
        || order.value != units(order.rows.len())?.digits()
    {
        return None;
    }
    let events = receipt.get("logs")?.list()?;
    let registered = keccak(b"Registered(bytes32,address,address,uint256)");
    let skipped = keccak(b"Skipped(bytes32,address,address,uint256)");
    let settled = keccak(b"BatchSettled(address,uint256,uint256)");
    let transfer = keccak(b"Transfer(address,address,uint256)");
    let issuance = keccak(b"Minted(bytes32,address,address,uint256)");
    let payment = hexed(&[[0; 32], units(1)?.word()].concat());
    let helper = word(&order.helper);
    let mut delivery = Delivery::Empty;
    let mut outcomes = Vec::new();
    let mut minted = 0;
    let mut refund = None;
    for event in events {
        let emitter = event.get_str("address")?;
        let collection = emitter.eq_ignore_ascii_case(&order.collection);
        if !collection && !emitter.eq_ignore_ascii_case(&order.helper) {
            continue;
        }
        if refund.is_some() || event.get("removed").is_some_and(|v| v.bool() != Some(false)) {
            return None;
        }
        let topics = event.get("topics")?.list()?.iter().map(|t| read_word(t.str()?)).collect::<Option<Vec<_>>>()?;
        let data = event.get_str("data")?;
        if collection {
            // Receiver callbacks may cause unrelated activity on this same collection.
            // Only a mint to the helper and its matching delivery can prove our row.
            let (key, next) = match topics.as_slice() {
                [kind, from, to, key] if *kind == transfer && (*from == helper || *to == helper) && data == "0x" => {
                    let recipient = word(&order.rows.get(outcomes.len())?.recipient);
                    if delivery == Delivery::Empty && *from == [0; 32] && *to == helper {
                        (key, Delivery::Received)
                    } else if delivery == Delivery::Paid && *from == helper && *to == recipient {
                        (key, Delivery::Delivered)
                    } else {
                        return None;
                    }
                }
                [kind, key, buyer] if *kind == issuance && *buyer == helper => {
                    if delivery != Delivery::Received || !data.eq_ignore_ascii_case(&payment) {
                        return None;
                    }
                    (key, Delivery::Paid)
                }
                [kind, from, to, _] if *kind == transfer && *from != helper && *to != helper => continue,
                [kind, _, buyer] if *kind == issuance && *buyer != helper => continue,
                [kind, ..] if *kind != transfer && *kind != issuance => continue,
                _ => return None,
            };
            if *key != word(&tradable(&order.rows.get(outcomes.len())?.name)?.key) {
                return None;
            }
            delivery = next;
            continue;
        }
        match topics.as_slice() {
            [kind, key, payer, recipient] if (*kind == registered || *kind == skipped) && *payer == word(&order.payer) => {
                let row = order.rows.get(outcomes.len())?;
                if *key != word(&tradable(&row.name)?.key) || *recipient != word(&row.recipient) || read_word(data)? != uint(outcomes.len() as i64)? {
                    return None;
                }
                let status = if *kind == skipped {
                    if delivery != Delivery::Empty {
                        return None;
                    }
                    "skipped"
                } else {
                    if delivery != Delivery::Delivered {
                        return None;
                    }
                    minted += 1;
                    if *recipient == *payer { "minted" } else { "gifted" }
                };
                delivery = Delivery::Empty;
                outcomes.push(status.into());
            }
            [kind, payer] if *kind == settled && *payer == word(&order.payer) && outcomes.len() == order.rows.len() => {
                let amount = units(order.rows.len() - minted)?;
                if !data.eq_ignore_ascii_case(&hexed(&[uint(minted as i64)?, amount.word()].concat())) {
                    return None;
                }
                refund = Some(amount.digits());
            }
            _ => return None,
        }
    }
    Some(BatchSettlement { outcomes, refunded: refund? })
}
