use super::sponsored::*;
use super::*;
use crate::json::Json;
use crate::money::tx::keccak;

const VECTOR: &str = include_str!("../../../../../vectors/sponsored_username_v1.json");

fn request(mode: &str) -> SponsoredRegistration {
    let vector = Json::read(VECTOR).unwrap();
    let key = public_key(&uint(1).unwrap()).unwrap();
    let mut checkout = public_checkout();
    checkout.context.network.contract = vector.get_str("collection").unwrap().into();
    checkout.context.wallet = HELPER.into();
    checkout.context.alias.name = "alice".into();
    checkout.directory = vector.get_str("directory").unwrap().into();
    checkout.mode = mode.into();
    let index = match mode {
        "mint" => 0,
        "holderMint" => {
            checkout.priority_ends_at += 60;
            1
        }
        "upgrade" => {
            checkout.legacy = old_claim(&key, NOW / 1000 - 1);
            2
        }
        _ => panic!(),
    };
    let (checkout, digest) = issued(checkout, &key);
    let delivery = registration(HELPER, word(&digest), uint(index).unwrap(), OWNER, uint(7).unwrap());
    let issuer = unhex(TEST_REGISTRAR).unwrap();
    SponsoredRegistration {
        checkout,
        helper: HELPER.into(),
        buyer: OWNER.into(),
        nonce: "7".into(),
        delivery: hexed(&chain_sign(&issuer, &delivery).unwrap()),
        key,
        proof: vec![],
    }
}

#[test]
fn sponsored_holding_matches_independent_foundry_typed_data_and_calldata() {
    let vector = Json::read(VECTOR).unwrap();
    let v = |field| vector.get_str(field).unwrap();
    let req = request("holderMint");
    assert_eq!(req.delivery, v("delivery"));
    assert_eq!(req.checkout.signature, v("voucher"));
    let review = collectible_sponsored_review(req.clone()).unwrap();
    assert_eq!(review.count, 5000);
    assert_eq!(review.checkout, v("checkout"));
    assert_eq!(review.purchase, v("purchase"));
    assert_eq!(hexed(&registration(HELPER, word(&review.checkout), uint(1).unwrap(), OWNER, uint(7).unwrap())), v("registration"));
    let hash = collectible_sponsored_hash(req.clone(), review.clone(), true, NOW).unwrap();
    assert_eq!(hexed(&hash), v("purchase"));
    let signature = chain_sign(&uint(1).unwrap(), &hash).unwrap();
    let data = collectible_sponsored_data(req, review, true, NOW, &signature).unwrap();
    assert_eq!(data.signature, v("signature"));
    assert_eq!(data.proof, v("proof"));
    assert_eq!(data.data, v("data"));
}

#[test]
fn sponsored_mint_is_bound_to_approved_price_deadline_wallet_and_nonce() {
    let req = request("mint");
    let review = collectible_sponsored_review(req.clone()).unwrap();
    let hash = collectible_sponsored_hash(req.clone(), review.clone(), true, NOW).unwrap();
    let valid = chain_sign(&uint(1).unwrap(), &hash).unwrap();
    assert!(collectible_sponsored_data(req.clone(), review.clone(), true, NOW, &valid).is_some());
    let wrong = chain_sign(&uint(2).unwrap(), &hash).unwrap();
    assert!(collectible_sponsored_data(req.clone(), review.clone(), true, NOW, &wrong).is_none());
    assert!(collectible_sponsored_data(req.clone(), review.clone(), false, NOW, &valid).is_none());
    assert!(collectible_sponsored_hash(req.clone(), review.clone(), true, (UNTIL - 4) * 1000).is_none());
    assert!(collectible_sponsored_hash(req.clone(), review.clone(), true, NOW - 1000).is_none());
    for altered in [
        SponsoredReview { count: 1, ..review.clone() },
        SponsoredReview { deadline: UNTIL + 1, ..review.clone() },
        SponsoredReview { name: "bob".into(), ..review.clone() },
        SponsoredReview { buyer: FRIEND.into(), ..review.clone() },
        SponsoredReview { nonce: "8".into(), ..review.clone() },
        SponsoredReview { purchase: nonce(1), ..review.clone() },
    ] {
        assert!(collectible_sponsored_hash(req.clone(), altered, true, NOW).is_none());
    }
    for i in 0..17 {
        let mut altered = req.clone();
        match i {
            0 => altered.checkout.context.wallet = FRIEND.into(),
            1 => altered.buyer = FRIEND.into(),
            2 => altered.helper = FRIEND.into(),
            3 => altered.checkout.context.network.chain = 10143,
            4 => altered.checkout.directory = FRIEND.into(),
            5 => altered.checkout.context.network.contract = CONTRACT.into(),
            6 => altered.checkout.context.network.registrar = OWNER.into(),
            7 => altered.checkout.context.alias.name = "ALICE".into(),
            8 => altered.checkout.nonce = nonce(1),
            9 => altered.nonce = "8".into(),
            10 => altered.nonce = "07".into(),
            11 => altered.checkout.deadline += 1,
            12 => altered.checkout.signature = altered.delivery.clone(),
            13 => altered.delivery = altered.checkout.signature.clone(),
            14 => altered.proof = vec![0; 128],
            15 => altered.checkout.mode = "holderMint".into(),
            _ => altered.checkout.context.alias.reply = hexed(&raw(OWNER, None, 1, 1).concat()),
        }
        assert!(collectible_sponsored_review(altered).is_none(), "accepted mutation {i}");
    }
    let mut held = request("holderMint");
    held.key = public_key(&uint(2).unwrap()).unwrap();
    assert!(collectible_sponsored_review(held).is_none());
}

#[test]
fn sponsored_upgrades_require_both_identity_approvals_for_the_reviewed_wallet() {
    let mut req = request("upgrade");
    let review = collectible_sponsored_review(req.clone()).unwrap();
    let sign_for = |msg: &[u8]| sign(&uint(1).unwrap(), msg).unwrap();
    let upgrade = collectible_upgrade_words(req.checkout.clone(), &req.key).unwrap();
    let delivery = collectible_sponsored_words(req.clone()).unwrap();
    assert_eq!(&delivery[..delivery.len() - 32], b"uplink-stardust-delivery v1\n");
    let approve = |r| collectible_sponsored_hash(r, review.clone(), true, NOW);
    assert!(approve(req.clone()).is_none());
    req.proof = sign_for(&upgrade);
    assert!(approve(req.clone()).is_none());
    req.proof.extend(sign_for(&delivery));
    let signature = chain_sign(&uint(1).unwrap(), &approve(req.clone()).unwrap()).unwrap();
    let data = collectible_sponsored_data(req.clone(), review, true, NOW, &signature).unwrap();
    let proof = [&public_point(&req.key).unwrap()[33..], &req.proof].concat();
    assert_eq!(data.proof, hexed(&proof));
    assert!(data.data.ends_with(&hex(&proof)));
    for i in [0, 64, 127] {
        let mut altered = req.clone();
        altered.proof[i] ^= 1;
        assert!(collectible_sponsored_review(altered).is_none());
    }
    // A second signed delivery for a different buyer cannot reuse the
    // original holder's approval even when the checkout voucher is identical.
    let digest = read_word(&collectible_sponsored_review(req.clone()).unwrap().checkout).unwrap();
    let other = registration(HELPER, digest, uint(2).unwrap(), FRIEND, uint(7).unwrap());
    req.delivery = hexed(&chain_sign(&unhex(TEST_REGISTRAR).unwrap(), &other).unwrap());
    req.buyer = FRIEND.into();
    assert!(collectible_sponsored_review(req.clone()).is_none());
    req.proof.clear();
    assert!(collectible_sponsored_review(req).is_some());
}

#[test]
fn sponsored_receipt_requires_a_matching_treasury_payment_and_delivery_in_order() {
    use serde_json::{Value, json};
    let vector = Json::read(VECTOR).unwrap();
    let v = |key| vector.get_str(key).unwrap();
    let review = collectible_sponsored_review(request("holderMint")).unwrap();
    let transfer = hexed(&keccak(b"Transfer(address,address,uint256)"));
    let key = v("nameKey");
    let purchase = v("purchase");
    let who = hexed(&word(OWNER));
    let helper = hexed(&word(HELPER));
    let amount = hexed(&Amount::read(v("amount")).unwrap().word());
    let logs = vec![
        json!({"address":v("token"),"topics":[transfer,who,hexed(&word(v("treasury")))],"data":amount}),
        json!({"address":v("collection"),"topics":[transfer,nonce(0),helper,key],"data":"0x"}),
        json!({"address":v("collection"),"topics":[hexed(&keccak(b"Minted(bytes32,address,address,uint256)")),key,helper],"data":format!("{}{:064x}",nonce(0),1_000_000_000_000_000_000u64)}),
        json!({"address":v("collection"),"topics":[transfer,helper,who,key],"data":"0x"}),
        json!({"address":HELPER,"topics":[hexed(&keccak(b"Registered(bytes32,address,bytes32,uint256)")),key,who,purchase],"data":nonce(7)}),
    ];
    let tx = nonce(9);
    let receipt = |events: Vec<Value>| json!({"status":"0x1","transactionHash":tx,"from":FRIEND,"to":HELPER,"logs":events});
    let ok = |receipt: Value| collectible_sponsored_settled(review.clone(), &tx, &receipt.to_string(), FRIEND);
    assert!(ok(receipt(logs.clone())));
    for i in 0..logs.len() {
        let mut missing = logs.clone();
        missing.remove(i);
        assert!(!ok(receipt(missing)));
        for (field, value) in [("address", json!(FRIEND)), ("data", json!(nonce(99))), ("removed", json!(true))] {
            let mut altered = logs.clone();
            altered[i][field] = value;
            assert!(!ok(receipt(altered)));
        }
    }
    let mut reversed = logs.clone();
    reversed.swap(3, 4);
    assert!(!ok(receipt(reversed)));
    for (k, value) in [("status", "0x0"), ("from", OWNER), ("to", OWNER), ("transactionHash", &nonce(2))] {
        let mut altered = receipt(logs.clone());
        altered[k] = json!(value);
        assert!(!ok(altered));
    }
}
