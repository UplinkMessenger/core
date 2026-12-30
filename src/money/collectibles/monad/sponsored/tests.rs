//! Reproduce the independently encoded synthetic Foundry vectors used by
//! the Solidity and relay suites. No chain access or funded keys.
use super::*;
use serde_json::{Value, json};

const SALE: &str = include_str!("../../../../../vectors/sponsored_sale_v1.json");
const APPROVALS: &str = include_str!("../../../../../vectors/sponsored_approval_v1.json");
const PAYER: &str = "0x4444444444444444444444444444444444444444";
const NOW: i64 = 1_767_225_000_000;
const MIN: &str = "5000000000000000000000";
const BELOW: &str = "4999999999999999999999";

fn orders() -> (StardustTrade, StardustCancel) {
    let f = Json::read(SALE).unwrap();
    let text = |key| f.get_str(key).unwrap().to_owned();
    let listing = StardustListing {
        helper: text("helper"),
        name: text("name"),
        seller: text("seller"),
        buyer: text("target"),
        price: text("price"),
        epoch: text("epoch"),
        revision: text("revision"),
        nonce: text("listingNonce"),
        deadline: f.get("listingDeadline").unwrap().int().unwrap(),
    };
    let deadline = f.get("deadline").unwrap().int().unwrap();
    let cancel = StardustCancel {
        helper: text("helper"),
        name: text("name"),
        seller: text("seller"),
        epoch: text("epoch"),
        nonce: text("listingNonce"),
        deadline,
    };
    (StardustTrade { listing, buyer: text("buyer"), nonce: text("nonce"), deadline, seller_signature: text("sellerSignature") }, cancel)
}

fn approval(row: &Json) -> StardustApproval {
    let text = |key| row.get_str(key).unwrap().to_owned();
    StardustApproval {
        helper: text("helper"),
        name: text("name"),
        purpose: text("purpose"),
        owner: text("owner"),
        amount: text("amount"),
        fees: BatchFees { nonce: text("nonce"), tip: text("tip"), most: text("most"), gas: text("gas") },
    }
}

#[test]
fn exact_approval_signatures_match_foundry_and_never_pay_native_value() {
    let rows = Json::read(APPROVALS).unwrap();
    for row in rows.list().unwrap() {
        let v = |key| row.get_str(key).unwrap();
        let a = approval(row);
        let tx = market::approval(&a, true).unwrap();
        assert_eq!(tx.data, v("data"));
        assert!(tx.value.is_zero());
        assert!(tx.to.eq_ignore_ascii_case(v("to")));
        assert_eq!(hexed(&stardust_approval_hash(a.clone(), true).unwrap()), v("digest"));
        let sig = read_signature(v("signature")).unwrap();
        let sent = stardust_approval_signed(a.clone(), true, &sig).unwrap();
        assert_eq!((sent.raw.as_str(), sent.hash.as_str()), (v("raw"), v("hash")));
        assert!(stardust_approval_signed(a.clone(), false, &sig).is_none());
        assert!(stardust_approval_signed(StardustApproval { owner: PAYER.into(), ..a }, true, &sig).is_none());
    }
}

#[test]
fn sponsored_approval_limits_price_gas_and_operator_scope() {
    let rows = Json::read(APPROVALS).unwrap();
    let a = approval(&rows.list().unwrap()[0]);
    for i in 0..16 {
        let mut bad = a.clone();
        match i {
            0 => bad.fees.most = "200000000001".into(),
            1 => bad.fees.tip = "5000000001".into(),
            2 => bad.fees.gas = "90001".into(),
            3 => bad.fees.gas = "20999".into(),
            4 => bad.fees.nonce = "00".into(),
            5 => bad.fees.most = "1".into(),
            6 => bad.amount = BELOW.into(),
            7 => bad.purpose = "sell".into(),
            8 => bad.purpose = "approveAll".into(),
            9 => bad.helper = ACTIVE.token.into(),
            10 => bad.helper = bad.owner.clone(),
            11 => bad.name = "admin".into(),
            12 => bad.helper.insert(0, ' '),
            13 => bad.amount = "5000000000000000000001".into(),
            14 => {
                bad.purpose = "buy".into();
                bad.amount = BELOW.into()
            }
            _ => {
                bad.purpose = "buy".into();
                bad.amount = Amount::from_word(&[255; 32]).digits()
            }
        }
        assert!(stardust_approval_hash(bad, true).is_none(), "accepted mutation {i}");
    }
    assert!(stardust_approval_hash(a, false).is_none());
}

#[test]
fn foundry_listing_buy_and_cancel_digests_and_calldata_match() {
    let f = Json::read(SALE).unwrap();
    let v = |key| f.get_str(key).unwrap();
    let sig = |key| read_signature(v(key)).unwrap();
    let (t, c) = orders();
    let s = t.listing.clone();
    let quote = stardust_sale_quote(s.clone(), NOW).unwrap();
    assert_eq!((quote.price.as_str(), quote.fee.as_str(), quote.proceeds.as_str()), (v("price"), v("fee"), v("proceeds")));
    assert_eq!(quote.listing, v("listing"));
    assert_eq!(hexed(&stardust_listing_hash(s.clone(), true, NOW).unwrap()), v("listing"));
    assert_eq!(stardust_listing_signed(s.clone(), true, NOW, &sig("sellerSignature")).unwrap(), v("sellerSignature"));
    assert_eq!(hexed(&stardust_buy_hash(t.clone(), true, NOW).unwrap()), v("buy"));
    assert_eq!(stardust_buy_data(t.clone(), true, NOW, &sig("buyerSignature")).unwrap(), v("buyData"));
    assert_eq!(hexed(&stardust_cancel_hash(c.clone(), true, NOW).unwrap()), v("cancel"));
    assert_eq!(stardust_cancel_data(c.clone(), true, NOW, &sig("cancelSignature")).unwrap(), v("cancelData"));
    assert!(stardust_listing_hash(s.clone(), false, NOW).is_none());
    assert!(stardust_buy_hash(t.clone(), false, NOW).is_none());
    assert!(stardust_cancel_hash(c.clone(), false, NOW).is_none());
    assert!(stardust_listing_signed(s, true, NOW, &sig("buyerSignature")).is_none());
    assert!(stardust_buy_data(t, true, NOW, &sig("cancelSignature")).is_none());
    assert!(stardust_cancel_data(c, true, NOW, &sig("sellerSignature")).is_none());
}

#[test]
fn minimum_sale_is_five_thousand_and_fees_are_included() {
    let (t, _) = orders();
    let s = t.listing;
    let quote = stardust_sale_quote(StardustListing { price: MIN.into(), ..s.clone() }, NOW).unwrap();
    assert_eq!(quote.fee, "150000000000000000000");
    assert_eq!(quote.proceeds, "4850000000000000000000");
    for price in [BELOW, "0", "34", "05", "1.5", "1000000000000000000000000001"] {
        assert!(stardust_sale_quote(StardustListing { price: price.into(), ..s.clone() }, NOW).is_none());
    }
}

#[test]
fn sale_rejects_stale_replaced_or_unintended_orders() {
    let (t, c) = orders();
    for i in 0..16 {
        let mut bad = t.clone();
        match i {
            0 => bad.listing.epoch = "3".into(),
            1 => bad.listing.revision = "4".into(),
            2 => bad.listing.nonce = "5".into(),
            3 => bad.listing.buyer = PAYER.into(),
            4 => bad.buyer = bad.listing.seller.clone(),
            5 => bad.listing.price = MIN.into(),
            6 => bad.listing.helper = PAYER.into(),
            7 => bad.listing.deadline -= 1,
            8 => bad.deadline += 1,
            9 => bad.listing.name = "bob".into(),
            10 => bad.listing.seller = PAYER.into(),
            11 => bad.buyer = bad.listing.helper.clone(),
            12 => bad.seller_signature = "0x".into(),
            13 => bad.nonce = "07".into(),
            14 => bad.listing.helper.insert(0, ' '),
            _ => bad.buyer = TREASURY.into(),
        }
        assert!(stardust_buy_hash(bad, true, NOW).is_none(), "accepted mutation {i}");
    }
    assert!(stardust_buy_hash(t.clone(), true, t.deadline * 1000).is_none());
    assert!(stardust_cancel_hash(c.clone(), true, c.deadline * 1000).is_none());
    assert!(stardust_cancel_hash(c, true, NOW - 1000).is_none());
}

#[test]
fn require_both_payouts_delivery_and_sale_or_the_matching_cancellation() {
    let (t, c) = orders();
    let quote = stardust_sale_quote(t.listing.clone(), NOW).unwrap();
    let hash = hexed(&uint(9).unwrap());
    let transfer = hexed(&keccak(b"Transfer(address,address,uint256)"));
    let key = hexed(&checked_name(&c.name).unwrap());
    let buyer = hexed(&word(&t.buyer));
    let seller = hexed(&word(&c.seller));
    let fee = nonce(&quote.fee).unwrap();
    let gross = nonce(&quote.price).unwrap();
    let listing = read_word(&quote.listing).unwrap();
    let paid = hexed(&[gross, fee, listing, nonce(&t.nonce).unwrap()].concat());
    let logs = vec![
        json!({"address":ACTIVE.token,"topics":[transfer,buyer,hexed(&word(TREASURY))],"data":hexed(&fee)}),
        json!({"address":ACTIVE.token,"topics":[transfer,buyer,seller],"data":hexed(&nonce(&quote.proceeds).unwrap())}),
        json!({"address":COLLECTION,"topics":[transfer,seller,buyer,key],"data":"0x"}),
        json!({"address":c.helper,"topics":[hexed(&keccak(b"Sold(bytes32,address,address,uint256,uint256,bytes32,uint256)")),key,seller,buyer],"data":paid}),
    ];
    let receipt = |events: Vec<Value>| json!({"transactionHash":hash,"from":PAYER,"to":c.helper,"status":"0x1","logs":events}).to_string();
    let check = |events| stardust_buy_settled(t.clone(), &hash, &receipt(events), PAYER);
    assert!(check(logs.clone()));
    for i in 0..logs.len() {
        let mut missing = logs.clone();
        missing.remove(i);
        assert!(!check(missing));
        let mut changed = logs.clone();
        changed[i]["topics"][1] = json!(hexed(&word(PAYER)));
        assert!(!check(changed));
    }
    let cancelled = |n| {
        receipt(vec![
            json!({"address":c.helper,"topics":[hexed(&keccak(b"Cancelled(bytes32,address,uint256)")),key,seller],"data":hexed(&uint(n).unwrap())}),
        ])
    };
    assert!(stardust_cancel_settled(c.clone(), &hash, &cancelled(4), PAYER));
    assert!(!stardust_cancel_settled(c.clone(), &hash, &cancelled(5), PAYER));
    assert!(!stardust_cancel_settled(c.clone(), &hash, &receipt(logs), PAYER));
}
