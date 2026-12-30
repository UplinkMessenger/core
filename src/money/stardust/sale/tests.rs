use super::*;
use crate::crypto::chain_sign;
use crate::json;
use crate::money::tx::hexed;

const BUYER: &str = "0x7e5f4552091a69125d5dfcb7b8c2659029395bdf"; // public fixture, scalar 1
const HASH: &str = "0xeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee";
const AT: i64 = 1_800_000_000_000;
const PRICE: u128 = 1_250_000;
const DELIVERY: u128 = 2_500 * 10u128.pow(18);

fn uint(n: u128) -> String {
    format!("0x{n:064x}")
}

fn snapshot(allowance: u128) -> StardustSaleSnapshot {
    StardustSaleSnapshot {
        chain: 143,
        buyer: BUYER.into(),
        typed: "1.2500".into(),
        code_hash: stardust_sale().unwrap().code_hash,
        recipient: hexed(&word(SAFE)),
        rate: uint(2_000),
        available: uint(DELIVERY),
        quote: uint(DELIVERY),
        balance: uint(PRICE),
        allowance: uint(allowance),
        deadline: AT / 1000 + 300,
        now: AT,
    }
}

fn fees() -> BatchFees {
    BatchFees { nonce: "7".into(), gas: "85000".into(), tip: "2000000000".into(), most: "120000000000".into() }
}

#[test]
fn preview_is_exact_for_both_decimal_scales_and_rejects_fractional_stardust() {
    let price = stardust_sale_preview("1.250000", 1000).unwrap();
    assert_eq!(price, StardustSalePrice { usdc: "1.25".into(), units: "1250000".into(), stardust: 1250, rate: 1000 });
    assert_eq!(stardust_sale_preview("1,25", 1000).unwrap(), price);
    assert_eq!(stardust_sale_preview("0.000001", 1_000_000).unwrap().stardust, 1);
    assert_eq!(stardust_sale_preview("1000", 1_000_000).unwrap().stardust, MAX_SUPPLY);
    for text in ["", "NaN", "1e2", "0", "0.000001", "0.0000001", "1000.000001", "1.2345", "1.2.3", "-1", "+1"] {
        assert!(stardust_sale_preview(text, 1000).is_none(), "{text}");
    }
    for rate in [0, -1, 1_000_001, i64::MAX] {
        assert!(stardust_sale_preview("1", rate).is_none());
    }
    assert_eq!(stardust_sale_rate(&uint(1_000)), Some(1_000));
    assert_eq!(stardust_sale_inventory(&uint(DELIVERY)), Some(2_500));
    assert_eq!(stardust_sale_inventory(&uint(0)), Some(0));
    assert_eq!(stardust_sale_inventory(&uint(DELIVERY - 1)), None);
    assert_eq!(stardust_sale_inventory(&uint((MAX_SUPPLY as u128 + 1) * 10u128.pow(18))), None);
    assert!(stardust_sale_funds(&uint(PRICE), "1.25"));
    assert!(!stardust_sale_funds(&uint(PRICE - 1), "1.25"));
    assert!(!stardust_sale_funds("0x1312d0", "1.25"));
}

#[test]
fn selectors_match_foundry_and_only_an_exact_allowance_can_buy() {
    let pin = stardust_sale().unwrap();
    assert_eq!(pin.chain, 143);
    let reads = stardust_sale_reads(SALE, BUYER, "1.25").unwrap();
    let owner = &BUYER[2..];
    let contract = pin.sale[2..].to_ascii_lowercase();
    assert_eq!(reads.rate, "0x2c4e722e");
    assert_eq!(reads.available, "0x48a0d754");
    assert_eq!(reads.quote, format!("0xed1bd76c{PRICE:064x}"));
    assert_eq!(reads.balance, format!("0x70a08231{owner:0>64}"));
    assert_eq!(reads.allowance, format!("0xdd62ed3e{owner:0>64}{contract:0>64}"));
    for (allowance, action) in [(0, "approve"), (PRICE - 1, "reset"), (PRICE + 1, "reset"), (u128::MAX, "reset"), (PRICE, "buy")] {
        let o = stardust_sale_order(snapshot(allowance)).unwrap();
        assert_eq!(o.action, action);
        if action == "buy" {
            assert_eq!(o.to, pin.sale);
            assert_eq!(o.data, format!("0x40993b26{PRICE:064x}{DELIVERY:064x}{:064x}", o.deadline));
        } else {
            let units = if action == "reset" { 0 } else { PRICE };
            assert_eq!(o.to, pin.usdc);
            assert_eq!(o.data, format!("0x095ea7b3{contract:0>64}{units:064x}"));
        }
        assert_eq!(stardust_sale_replay(SALE, BUYER, "1.25", 2000, o.deadline, action).unwrap(), o);
    }
    assert!(stardust_sale_replay(SALE, BUYER, "1.25", 1000, AT, "approveAll").is_none());
}

#[test]
fn reject_wrong_chain_runtime_spender_wallet_inventory_quote_balance_and_clock() {
    let pin = stardust_sale().unwrap();
    let s = snapshot(PRICE);
    for i in 0..22 {
        let mut bad = s.clone();
        match i {
            0 => bad.chain = 10143,
            1 => bad.code_hash = HASH.into(),
            2 => bad.rate = uint(1001),
            3 => bad.available = uint(DELIVERY - 10u128.pow(18)),
            4 => bad.quote = uint(DELIVERY - 1),
            5 => bad.balance = uint(PRICE - 1),
            6 => bad.allowance = "0x0".into(),
            7 => bad.deadline = AT / 1000 + 4,
            8 => bad.deadline = AT / 1000 + 601,
            9 => bad.buyer = pin.sale.clone(),
            10 => bad.buyer = pin.usdc.clone(),
            11 => bad.buyer = pin.sdust.clone(),
            12 => bad.buyer = pin.treasury.clone(),
            13 => bad.buyer = crate::money::chain::NOWHERE.into(),
            14 => bad.now = -1,
            15 => bad.typed = "1.251".into(),
            16 => bad.rate = "0x3e8".into(),
            17 => bad.recipient = hexed(&word(BUYER)),
            18 => bad.recipient = uint(0),
            19 => bad.available = uint(50_001 * 10u128.pow(18)),
            20 => {
                bad.rate = uint(1000);
                bad.quote = uint(DELIVERY / 2);
            }
            _ => bad.quote.push('0'),
        }
        assert!(stardust_sale_order(bad.clone()).is_none(), "field {i}");
        assert!(stardust_sale_review(bad, fees()).is_none());
    }
}

#[test]
fn sign_only_the_rebuilt_zero_value_transaction_after_an_explicit_review() {
    let mut key = [0u8; 32];
    key[31] = 1;
    for allowance in [0, 1, PRICE] {
        let s = snapshot(allowance);
        let shown = stardust_sale_review(s.clone(), fees()).unwrap();
        assert_eq!(shown.maximum_fee, "10200000000000000");
        let tx = transaction(&s, &shown, true).unwrap();
        assert!(tx.value.is_zero());
        assert_eq!(tx.chain, 143);
        let digest = stardust_sale_hash(s.clone(), shown.clone(), true).unwrap();
        assert_eq!(digest, keccak(&tx.unsigned()));
        let signature = chain_sign(&key, &digest).unwrap();
        let signed = stardust_sale_signed(s.clone(), shown.clone(), true, &signature).unwrap();
        assert_eq!(read_word(&signed.hash).unwrap(), keccak(&crate::files::unhex(&signed.raw[2..]).unwrap()));
        assert!(stardust_sale_signed(s.clone(), shown.clone(), false, &signature).is_none());
        assert!(stardust_sale_signed(s.clone(), shown.clone(), true, &chain_sign(&[2; 32], &digest).unwrap()).is_none());
        let mut stale = s.clone();
        stale.now = s.deadline * 1000;
        assert!(stardust_sale_signed(stale, shown.clone(), true, &signature).is_none());
        let mut changed = s.clone();
        changed.allowance = uint(if allowance == 0 { PRICE } else { 0 });
        assert!(stardust_sale_hash(changed, shown.clone(), true).is_none());
        for i in 0..6 {
            let mut altered = shown.clone();
            match i {
                0 => altered.order.data.push_str("00"),
                1 => altered.order.to = pin_other(),
                2 => altered.maximum_fee = "0".into(),
                3 => altered.order.price.stardust += 1,
                4 => altered.order.price.usdc = "0.01".into(),
                _ => altered.order.deadline += 1,
            }
            assert!(stardust_sale_hash(s.clone(), altered, true).is_none());
        }
    }
}

fn pin_other() -> String {
    "0x5555555555555555555555555555555555555555".into()
}

#[test]
fn fee_bounds_reject_overpriced_or_noncanonical_requests() {
    for i in 0..7 {
        let mut f = fees();
        match i {
            0 => f.gas = "160001".into(),
            1 => f.nonce = "007".into(),
            2 => f.tip = "5000000001".into(),
            3 => f.most = "250000000001".into(),
            4 => f.most = "1".into(),
            5 => f.gas = "20999".into(),
            _ => f.nonce = "18446744073709551616".into(),
        }
        assert!(stardust_sale_review(snapshot(0), f).is_none());
    }
    for (allowance, gas) in [(0, "140731"), (0, "160000"), (PRICE, "343393"), (PRICE, "400000")] {
        let review = stardust_sale_review(snapshot(allowance), BatchFees { gas: gas.into(), ..fees() }).unwrap();
        assert_eq!(review.fees.gas, gas);
    }
    assert!(stardust_sale_review(snapshot(PRICE), BatchFees { gas: "400001".into(), ..fees() }).is_none());
}

fn receipt(order: &StardustSaleOrder, events: Vec<Json>) -> String {
    json!({"transactionHash": HASH, "from": BUYER, "to": order.to.to_ascii_lowercase(), "status": "0x1", "logs": events}).to_string()
}

fn erc20(event: &str, token: &str, from: &str, to: &str, value: u128) -> Json {
    let topics = json!([hexed(&keccak(event.as_bytes())), hexed(&word(from)), hexed(&word(to))]);
    json!({"address":token.to_ascii_lowercase(), "topics":topics, "data":uint(value)})
}

#[test]
fn approval_or_reset_proves_the_exact_reviewed_allowance_without_a_purchase() {
    let pin = stardust_sale().unwrap();
    for (prior, amount) in [(1, 0), (0, PRICE)] {
        let o = stardust_sale_order(snapshot(prior)).unwrap();
        let approve = |address: &str, units| erc20("Approval(address,address,uint256)", &pin.usdc, BUYER, address, units);
        let event = approve(&pin.sale, amount);
        assert!(stardust_sale_receipt(o.clone(), HASH, &receipt(&o, vec![event.clone()])));
        for events in [vec![], vec![event.clone(), event], vec![approve(&pin.sale, amount + 1)], vec![approve(&pin.treasury, amount)]] {
            assert!(!stardust_sale_receipt(o.clone(), HASH, &receipt(&o, events)));
        }
    }
}

#[test]
fn purchase_needs_both_transfers_to_the_right_addresses_and_the_exact_final_event() {
    let pin = stardust_sale().unwrap();
    let o = stardust_sale_order(snapshot(PRICE)).unwrap();
    let transfer = |token: &str, from: &str, to: &str, amount| erc20("Transfer(address,address,uint256)", token, from, to, amount);
    let payment = transfer(&pin.usdc, BUYER, &pin.treasury, PRICE);
    let delivery = transfer(&pin.sdust, &pin.sale, BUYER, DELIVERY);
    let event = json!({
        "address":&*pin.sale, "data": format!("0x{PRICE:064x}{DELIVERY:064x}"),
        "topics":json!(["0xf761777482b4b40d2bcc0d050cfba6829900a2d8b3484bd0244ec0feeb3db504", hexed(&word(BUYER))])
    });
    let valid = vec![payment.clone(), delivery.clone(), event.clone()];
    let confirmed = receipt(&o, valid.clone());
    assert!(stardust_sale_receipt(o.clone(), HASH, &confirmed));
    let mut approval_and_transfer = valid.clone();
    approval_and_transfer.insert(0, erc20("Approval(address,address,uint256)", &pin.usdc, BUYER, &pin.sale, 0));
    assert!(stardust_sale_receipt(o.clone(), HASH, &receipt(&o, approval_and_transfer)));
    for i in 0..12 {
        let mut logs = valid.clone();
        match i {
            0..=2 => {
                logs.remove(i);
            }
            3 => logs.swap(0, 1),
            4 => logs[0] = transfer(&pin.usdc, BUYER, &pin.sale, PRICE),
            5 => logs[0] = transfer(&pin.usdc, BUYER, &pin.treasury, PRICE + 1),
            6 => logs[1] = transfer(&pin.sdust, &pin.sale, BUYER, DELIVERY - 1),
            7 => logs[1] = transfer(&pin.sdust, &pin.sale, &pin.treasury, DELIVERY),
            8 => logs.push(payment.clone()),
            9 => logs.push(event.clone()),
            10 => logs[1] = delivery.clone().and("removed", Some(true)),
            _ => logs[0] = transfer(&pin.sdust, BUYER, &pin.treasury, PRICE),
        }
        assert!(!stardust_sale_receipt(o.clone(), HASH, &receipt(&o, logs)), "{i}");
    }
    for wrong in [
        confirmed.replace(HASH, &uint(1)),
        confirmed.replace(BUYER, &pin_other()),
        confirmed.replace("\"0x1\"", "\"0x0\""),
        confirmed.replace(&format!("0x{PRICE:064x}{DELIVERY:064x}"), &uint(PRICE)),
    ] {
        assert!(!stardust_sale_receipt(o.clone(), HASH, &wrong));
    }
    let mut altered = o;
    altered.data.push('0');
    assert!(!stardust_sale_receipt(altered, HASH, &confirmed));
}

#[test]
fn reserve_activation_binds_the_spender_and_never_reuses_pilot_approval() {
    let pin = stardust_reserve_sale().unwrap();
    assert_eq!(stardust_sale_select(&uint(0)), stardust_sale());
    assert_eq!(stardust_sale_select(&uint(1)).unwrap(), pin);
    assert!(stardust_sale_select(&uint(2)).is_none());
    assert!(stardust_sale_select("0x1").is_none());
    assert!(stardust_sale_reads(BUYER, BUYER, "1").is_none());
    let reads = stardust_sale_reads(&pin.sale, BUYER, "1").unwrap();
    assert_eq!(reads.recipient, call("treasury()", &[]));
    assert_ne!(reads.allowance, stardust_sale_reads(SALE, BUYER, "1").unwrap().allowance);
    let mut s = snapshot(0);
    let old = stardust_sale_review(s.clone(), fees()).unwrap();
    s.code_hash = NEXT_RUNTIME.into();
    s.available = uint(1_500_000 * 10u128.pow(18));
    assert!(stardust_sale_order(s.clone()).is_none());
    s.recipient = hexed(&word(PROCEEDS));
    let approval = stardust_sale_order(s.clone()).unwrap();
    assert_eq!(approval.sale, pin.sale);
    assert_ne!(approval.data, old.order.data);
    assert!(stardust_sale_hash(s.clone(), old, true).is_none());
    s.allowance = uint(PRICE);
    let order = stardust_sale_order(s.clone()).unwrap();
    assert_eq!(order.to, pin.sale);
    assert_eq!(stardust_sale_replay(&pin.sale, BUYER, "1.25", 2000, order.deadline, "buy").unwrap(), order);
    for n in [0, 1_500_001] {
        s.available = uint(n * 10u128.pow(18));
        assert!(stardust_sale_order(s.clone()).is_none());
    }
}
