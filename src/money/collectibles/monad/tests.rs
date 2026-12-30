use super::*;
use crate::crypto::{chain_sign, public_key, sha256, sign};
use crate::money::tx::hexed;

const OWNER: &str = "0x7E5F4552091A69125d5DfCb7b8C2659029395Bdf";
const OTHER: &str = "0x70997970C51812dc3A010C7d01b50e0d17dc79C8";
const CONTRACT: &str = "0x5FbDB2315678afecb367f032d93F642f64180aa3";
const TEST_REGISTRAR: &str = "59c6995e998f97a5a0044966f0945389dc9e86dae88c7a8412f4603b6b78690d";
const UNTIL: i64 = 1_767_225_600;
const NOW: i64 = (UNTIL - 600) * 1000;

fn network() -> CollectibleNetwork {
    CollectibleNetwork { chain: 10143, contract: CONTRACT.into(), registrar: OTHER.into(), usdc: Some(TEST_USDC.into()) }
}

fn raw(owner: &str, id: Option<&str>, epoch: i64, revision: i64) -> [Word; 8] {
    let mut identity = [0; 32];
    if let Some(id) = id {
        identity[..16].copy_from_slice(&unhex(id).unwrap());
    }
    [word(owner), identity, uint(epoch).unwrap(), uint(revision).unwrap(), [0; 32], [0; 32], [0; 32], [0; 32]]
}

fn alias(name: &str, reply: [Word; 8]) -> CollectibleAlias {
    CollectibleAlias { name: name.into(), reply: hexed(&reply.concat()) }
}

fn context(wallet: &str, reply: [Word; 8]) -> CollectibleContext {
    CollectibleContext { network: network(), wallet: wallet.into(), alias: alias("ALICE", reply), now: NOW }
}

fn nonce(value: i64) -> String {
    hexed(&uint(value).unwrap())
}

fn authorize(context: CollectibleContext, symbol: &str) -> String {
    let state = Current::read(context).unwrap();
    // Build even a disallowed issuer quote so checkout must reject a valid signature on it.
    let price = collectible_price(symbol, "1").unwrap();
    let digest = state.mint_digest(&state.network.currency(symbol).unwrap(), &price, &nonce(0), UNTIL).unwrap();
    hexed(&chain_sign(&unhex(TEST_REGISTRAR).unwrap(), &digest).unwrap())
}

#[test]
fn foundry_vectors_for_the_name_mint_and_identity_message() {
    let state = Current::read(context(OWNER, [[0; 32]; 8])).unwrap();
    assert_eq!(hex(&state.key), "7424c70d1e57abcbec308bfb95f77ffecad755e0ab10acc47f0f881404982a4c");
    let domain = Domain { name: "Uplink Collectibles", version: "1", chain: 10143, contract: CONTRACT };
    assert_eq!(hex(&domain.hash()), "9ac6969a548275e8aadfc5c3a440063ff6040eb359fb8abe09895257540c9d92");
    // Encoding-only token from Foundry. A real review must use the pinned testnet token.
    let token = "0x1111111111111111111111111111111111111111";
    let digest = state.mint_digest(token, &collectible_mint_quote(10143, "USDC").unwrap(), &nonce(0), UNTIL).unwrap();
    assert_eq!(hex(&digest), "39fd8d28e11779b616a0f101a4efd81ece7a060fa98d4dfbb078ed99ae52dec0");
    let words = collectible_binding_words(context(OWNER, raw(OWNER, None, 1, 1)), &nonce(0), UNTIL).unwrap();
    assert_eq!(hex(&sha256(&words)), "e23db02ec1a12959ded6ee17b74bd6f43050b418f35d563ee86fae23a956e829");
}

#[test]
fn lookup_rejects_untrusted_networks_bad_padding_and_inconsistent_records() {
    let unminted = alias("alice", [[0; 32]; 8]);
    assert!(collectible_view(network(), unminted.clone(), NOW).unwrap().owner.is_none());
    for config in [
        CollectibleNetwork { chain: 143, ..network() },
        CollectibleNetwork { contract: NOWHERE.into(), ..network() },
        CollectibleNetwork { usdc: Some(OWNER.into()), ..network() },
    ] {
        assert!(collectible_view(config, unminted.clone(), NOW).is_none());
    }
    for bad in [raw(OWNER, None, 0, 1), raw(NOWHERE, None, 1, 1), raw(OWNER, None, 2, 1)] {
        assert!(collectible_view(network(), alias("alice", bad), NOW).is_none());
    }
    let mut bad = raw(OWNER, None, 1, 1);
    bad[1][16] = 1;
    assert!(collectible_view(network(), alias("alice", bad), NOW).is_none());
    assert!(collectible_view(network(), CollectibleAlias { name: "alice".into(), reply: "0x".into() }, NOW).is_none());
    assert!(collectible_read("admin", "lookup").is_none());
    assert!(collectible_read("alice", "safeTransferFrom").is_none());
    for field in ["lookup", "mintNonce", "bindingNonce"] {
        assert_eq!(collectible_read("@Alice", field).unwrap().len(), 74);
    }
}

#[test]
fn selecting_a_primary_requires_a_live_binding_for_this_key_and_epoch() {
    let key = public_key(&[4; 32]).unwrap();
    let id = name_of(&key).unwrap();
    let other = alias("maya", raw(OWNER, Some(&id), 1, 1));
    let alice = alias("alice", raw(OWNER, Some(&id), 2, 4));
    let primary = |aliases, epoch| collectible_primary(network(), aliases, "@Alice", &key, epoch, NOW);
    let chosen = primary(vec![other.clone(), alice.clone()], None).unwrap();
    assert_eq!(chosen.name, "alice");
    assert_eq!(chosen.epoch, "2");
    assert!(primary(vec![alice.clone()], Some("2")).is_some());
    assert!(primary(vec![other.clone()], Some("2")).is_none());
    assert!(primary(vec![alice.clone(), alice.clone()], None).is_none());
    let other_key = public_key(&[5; 32]).unwrap();
    assert!(collectible_primary(network(), vec![alice], "alice", &other_key, None, NOW).is_none());
    // After a gift and even after the same account buys back the alias.
    assert!(primary(vec![other, alias("alice", raw(OTHER, None, 3, 5))], Some("2")).is_none());
    assert!(primary(vec![alias("alice", raw(OWNER, Some(&id), 4, 6))], Some("2")).is_none());
}

#[test]
fn binding_requires_the_owner_and_an_unexpired_identity_signature_from_this_epoch() {
    let owned = context(OWNER, raw(OWNER, None, 1, 1));
    let words = collectible_binding_words(owned.clone(), &nonce(0), UNTIL).unwrap();
    let key = public_key(&[3; 32]).unwrap();
    let sig = sign(&[3; 32], &words).unwrap();
    let plan = collectible_bind(owned.clone(), &nonce(0), UNTIL, &key, &sig).unwrap();
    assert_eq!(plan.identity, name_of(&key));
    assert_eq!(plan.data.len(), 10 + 6 * 64);
    assert_eq!(plan.value, "0");
    assert!(collectible_bind(owned.clone(), &nonce(1), UNTIL, &key, &sig).is_none());
    assert!(collectible_bind(context(OWNER, raw(OWNER, None, 3, 3)), &nonce(0), UNTIL, &key, &sig).is_none());
    assert!(collectible_binding_words(owned.clone(), &nonce(0), UNTIL + 301).is_none());
    assert!(collectible_binding_words(context(OTHER, raw(OWNER, None, 1, 1)), &nonce(0), UNTIL).is_none());
    assert!(collectible_unbind(owned).unwrap().clears_binding);
}

#[test]
fn checkout_only_uses_the_right_registrar_voucher_nonce_buyer_price_and_deadline() {
    let free = context(OWNER, [[0; 32]; 8]);
    for symbol in ["MON", "USDC"] {
        let voucher = authorize(free.clone(), symbol);
        let request = |ctx, nonce: &str, deadline| collectible_mint(ctx, symbol, nonce, deadline, &voucher);
        let review = request(free.clone(), &nonce(0), UNTIL).unwrap();
        assert_eq!(review.value, if symbol == "MON" { "1000000000000000000" } else { "0" });
        assert_eq!(review.data.len(), 10 + 9 * 64);
        assert_eq!(review.approval_data.is_some(), symbol == "USDC");
        if symbol == "USDC" {
            assert_eq!(review.approval_data.unwrap(), call("approve(address,uint256)", &[word(CONTRACT), uint(1_000_000).unwrap()]));
        }
        assert!(request(free.clone(), &nonce(1), UNTIL).is_none());
        assert!(request(free.clone(), &nonce(0), UNTIL + 1).is_none());
        assert!(request(CollectibleContext { now: UNTIL * 1000, ..free.clone() }, &nonce(0), UNTIL).is_none());
        assert!(request(CollectibleContext { wallet: OTHER.into(), ..free.clone() }, &nonce(0), UNTIL).is_none());
        assert!(request(context(OWNER, raw(OTHER, None, 1, 1)), &nonce(0), UNTIL).is_none());
        assert!(collectible_mint(free.clone(), "SDUST", &nonce(0), UNTIL, &voucher).is_none());
    }
}

#[test]
fn upgrading_a_registered_name_checks_the_legacy_identity_release_and_checkout() {
    let free = context(OWNER, [[0; 32]; 8]);
    let key = public_key(&[7; 32]).unwrap();
    let holder = format!("0x{:064x}{:0<64}{:064x}{:064x}{:0<128}", 96, name_of(&key).unwrap(), 10, 33, hex(&key));
    let legacy = CollectibleLegacy { holder, nonce: 6 };
    let words = collectible_release_words(free.clone(), legacy.clone(), UNTIL).unwrap();
    let release = sign(&[7; 32], &words).unwrap();
    let voucher = authorize(free.clone(), "MON");
    let plan = collectible_upgrade(free.clone(), "MON", &nonce(0), UNTIL, &voucher, legacy.clone(), &release).unwrap();
    assert_eq!(plan.data.len(), 10 + 13 * 64);
    assert_eq!(plan.identity, name_of(&key));
    assert_eq!(plan.value, "1000000000000000000");
    assert!(collectible_upgrade(free.clone(), "MON", &nonce(0), UNTIL, &voucher, legacy.clone(), &sign(&[8; 32], &words).unwrap()).is_none());
    assert!(collectible_upgrade(free, "MON", &nonce(0), UNTIL, &voucher, CollectibleLegacy { nonce: 7, ..legacy }, &release).is_none());
}

#[test]
fn gifts_and_listings_belong_to_the_owner_and_never_send_money() {
    let owned = context(OWNER, raw(OWNER, None, 1, 1));
    let stranger = context(OTHER, raw(OWNER, None, 1, 1));
    let gift = collectible_gift(owned.clone(), OTHER).unwrap();
    assert!(gift.clears_binding);
    assert_eq!(gift.value, "0");
    assert!(gift.data.starts_with("0x42842e0e"));
    assert!(collectible_gift(stranger.clone(), OTHER).is_none());
    for bad in [OWNER, NOWHERE, CONTRACT, ""] {
        assert!(collectible_gift(owned.clone(), bad).is_none());
        assert!(collectible_list(owned.clone(), Some(bad), "USDC", "1", UNTIL).is_none());
    }
    let plan = collectible_list(owned.clone(), Some(OTHER), "MON", "1234.5", UNTIL).unwrap();
    assert_eq!(plan.value, "0");
    assert_eq!(plan.other.as_deref(), Some(OTHER));
    assert!(collectible_list(owned.clone(), None, "USDC", "0.000001", UNTIL).is_some());
    assert!(collectible_list(owned.clone(), None, "USDC", "0", UNTIL).is_none());
    assert!(collectible_list(owned.clone(), None, "USDC", "1", NOW / 1000).is_none());
    assert!(collectible_list(stranger, None, "USDC", "1", UNTIL).is_none());
    assert!(collectible_cancel(owned).is_none());
}

#[test]
fn a_sale_pins_the_seller_buyer_revision_token_units_and_deadline() {
    for (symbol, token) in [("MON", NOWHERE), ("USDC", TEST_USDC)] {
        let mut listed = raw(OWNER, None, 1, 4);
        listed[4] = word(OTHER);
        listed[5] = word(token);
        listed[6] = uint(999).unwrap();
        listed[7] = uint(UNTIL).unwrap();
        let buy = |wallet, listed| collectible_buy(context(wallet, listed), OWNER, "4", symbol, "999");
        let plan = buy(OTHER, listed).unwrap();
        let split = plan.sale.unwrap();
        assert_eq!(split.fee.units, "0");
        assert_eq!(split.proceeds.units, "999");
        assert_eq!(plan.value, if symbol == "MON" { "999" } else { "0" });
        assert_eq!(plan.approval_data.is_some(), symbol == "USDC");
        assert!(plan.clears_binding);
        assert!(collectible_cancel(context(OWNER, listed)).is_some());
        assert!(collectible_cancel(context(OTHER, listed)).is_none());
        assert!(buy(OWNER, listed).is_none());
        let stranger = "0x3333333333333333333333333333333333333333";
        assert!(buy(stranger, listed).is_none());
        assert!(collectible_buy(context(OTHER, listed), stranger, "4", symbol, "999").is_none());
        assert!(collectible_buy(context(OTHER, listed), OWNER, "3", symbol, "999").is_none());
        assert!(collectible_buy(context(OTHER, listed), OWNER, "4", symbol, "998").is_none());
        assert!(collectible_buy(context(OTHER, listed), OWNER, "4", "SDUST", "999").is_none());
        listed[4] = word(NOWHERE);
        assert!(buy(stranger, listed).is_some());
        listed[7] = uint(NOW / 1000).unwrap();
        assert!(buy(OTHER, listed).is_none());
        listed[5] = word(stranger);
        assert!(collectible_view(network(), alias("alice", listed), NOW).is_none());
    }
}

// Keep the two fixtures on the same fake address and registrar to exercise
// chain separation in isolation. No deployment address is assumed by the core.
fn mainnet(wallet: &str, reply: [Word; 8]) -> CollectibleContext {
    let network = CollectibleNetwork { chain: 143, usdc: Some("0x754704Bc059F8C67012fEd69BC8A327a5aafb603".into()), ..network() };
    CollectibleContext { network, ..context(wallet, reply) }
}

#[test]
fn an_individual_mainnet_check_needs_the_exact_identity_key_alias_and_epoch() {
    let net = mainnet(OWNER, [[0; 32]; 8]).network;
    let key = public_key(&[4; 32]).unwrap();
    let id = name_of(&key).unwrap();
    let proof = |typed: &str, displayed: &str, public: &[u8], reply: [Word; 8]| {
        let record = alias("maya", reply);
        collectible_view(net.clone(), record.clone(), NOW).and_then(|it| it.identity).as_deref() == Some(displayed)
            && collectible_primary(net.clone(), vec![record], typed, public, Some("1"), NOW).is_some()
    };
    let current = raw(OWNER, Some(&id), 1, 1);
    assert!(proof("maya", &id, &key, current));
    assert!(!proof("maya", "", &key, current));
    assert!(!proof("maya", &id, &public_key(&[6; 32]).unwrap(), current));
    assert!(!proof("maya", &id, &key, raw(OTHER, None, 2, 2)));
    assert!(!proof("maya", &id, &key, raw(OWNER, Some(&id), 3, 3)));
    for name in ["maya#1023", "support", "other"] {
        assert!(!proof(name, &id, &key, current));
    }
}

#[test]
fn mainnet_domains_match_foundry_and_cannot_use_testnet_approvals() {
    let live = mainnet(OWNER, [[0; 32]; 8]);
    let test = context(OWNER, [[0; 32]; 8]);
    let state = Current::read(live.clone()).unwrap();
    let domain = Domain { name: "Uplink Collectibles", version: "1", chain: state.network.chain, contract: CONTRACT };
    assert_eq!(hex(&domain.hash()), "e2c93fa3d9eac97996425e4788deb7ee74fa3bee88484fcf28f328b6a26aa28c");
    let digest = state.mint_digest(NOWHERE, &collectible_price("MON", "1").unwrap(), &nonce(0), UNTIL).unwrap();
    assert_eq!(hex(&digest), "8226e35339193ac38032d1fba751f11e47dbcf578c2ccdfd5b3d5e537505f9f5");
    let test_voucher = authorize(test.clone(), "MON");
    let live_voucher = authorize(live.clone(), "MON");
    assert!(collectible_mint(test, "MON", &nonce(0), UNTIL, &live_voucher).is_none());
    assert!(collectible_mint(live, "MON", &nonce(0), UNTIL, &test_voucher).is_none());

    let record = raw(OWNER, None, 1, 1);
    let words = collectible_binding_words(mainnet(OWNER, record), &nonce(0), UNTIL).unwrap();
    assert_eq!(hex(&sha256(&words)), "76c964b5638a22589b717b0dc70751bc07e6b0ccbf4eaeede455195b88c8d5a1");
    let key = public_key(&[12; 32]).unwrap();
    let signature = sign(&[12; 32], &words).unwrap();
    assert!(collectible_bind(mainnet(OWNER, record), &nonce(0), UNTIL, &key, &signature).is_some());
    assert!(collectible_bind(context(OWNER, record), &nonce(0), UNTIL, &key, &signature).is_none());
}

#[test]
fn mainnet_issuance_requires_exactly_one_mon_and_never_authorizes_a_testnet_release() {
    let free = mainnet(OWNER, [[0; 32]; 8]);
    let mint = |voucher: &str| collectible_checkout(CollectibleCheckout { signature: voucher.into(), ..public_checkout() }, &[], &[]);
    let voucher = authorize(free.clone(), "MON");
    assert!(collectible_mint(free.clone(), "MON", &nonce(0), UNTIL, &voucher).is_none());
    let plan = mint(&voucher).unwrap();
    assert_eq!(plan.chain, 143);
    assert!(plan.sale.is_none());
    assert_eq!(plan.value, "1000000000000000000");
    assert_eq!(plan.currency.as_deref(), Some(NOWHERE));
    assert!(plan.approval_data.is_none());
    assert!(mint(&authorize(free.clone(), "USDC")).is_none());
    let state = Current::read(free.clone()).unwrap();
    let different = collectible_price("MON", "1.000000000000000001").unwrap();
    let digest = state.mint_digest(NOWHERE, &different, &nonce(0), UNTIL).unwrap();
    let changed = hexed(&chain_sign(&unhex(TEST_REGISTRAR).unwrap(), &digest).unwrap());
    assert!(mint(&changed).is_none());

    let key = public_key(&[7; 32]).unwrap();
    let holder = format!("0x{:064x}{:0<64}{:064x}{:064x}{:0<128}", 96, name_of(&key).unwrap(), 10, 33, hex(&key));
    let legacy = CollectibleLegacy { holder, nonce: 6 };
    let test_words = collectible_release_words(context(OWNER, [[0; 32]; 8]), legacy.clone(), UNTIL).unwrap();
    let release = sign(&[7; 32], &test_words).unwrap();
    assert!(collectible_release_words(free.clone(), legacy.clone(), UNTIL).is_none());
    assert!(collectible_upgrade(free, "MON", &nonce(0), UNTIL, &voucher, legacy, &release).is_none());
}

#[test]
fn mainnet_sales_use_native_usdc_or_mon_and_never_another_chain_token() {
    let owned = mainnet(OWNER, raw(OWNER, None, 1, 1));
    let usdc = USDC.token.unwrap();
    for (symbol, token, typed) in [("USDC", usdc, "0.000999"), ("MON", NOWHERE, "0.000000000000000999")] {
        let listing = collectible_list(owned.clone(), Some(OTHER), symbol, typed, UNTIL).unwrap();
        assert_eq!(listing.chain, 143);
        assert_eq!(listing.currency.as_deref(), Some(token));
        assert_eq!(listing.value, "0");
        let mut sale = raw(OWNER, None, 1, 2);
        sale[4] = word(OTHER);
        sale[5] = word(token);
        sale[6] = uint(999).unwrap();
        sale[7] = uint(UNTIL).unwrap();
        let review = collectible_buy(mainnet(OTHER, sale), OWNER, "2", symbol, "999").unwrap();
        assert_eq!(review.sale, listing.sale);
        let split = review.sale.unwrap();
        assert_eq!(split.price.units, "999");
        assert_eq!(split.fee.units, "29");
        assert_eq!(split.proceeds.units, "970");
        assert_eq!(review.chain, 143);
        assert_eq!(review.currency.as_deref(), Some(token));
        assert_eq!(review.value, if token == NOWHERE { "999" } else { "0" });
        assert_eq!(review.approval_data.is_some(), token == usdc);
        sale[5] = word(TEST_USDC);
        assert!(collectible_buy(mainnet(OTHER, sale), OWNER, "2", "USDC", "999").is_none());
    }
    let gift = collectible_gift(owned.clone(), OTHER).unwrap();
    assert_eq!(gift.chain, 143);
    assert!(gift.sale.is_none());
    assert_eq!(gift.value, "0");
    assert!(gift.clears_binding);
    let mut no_token = owned.clone();
    no_token.network.usdc = None;
    assert!(collectible_list(no_token.clone(), None, "MON", "1", UNTIL).is_some());
    assert!(collectible_list(no_token, None, "USDC", "1", UNTIL).is_none());
    for unsupported in [
        CollectibleNetwork { chain: 1, usdc: None, ..network() },
        CollectibleNetwork { chain: 143, ..network() },
        CollectibleNetwork { usdc: Some(usdc.into()), ..network() },
        CollectibleNetwork { chain: 143, usdc: Some(OTHER.into()), ..network() },
    ] {
        assert!(collectible_view(unsupported, owned.alias.clone(), NOW).is_none());
    }
}

#[test]
fn sale_fee_is_deducted_once_and_rounded_down_even_at_the_uint256_limit() {
    for (gross, fee, proceeds) in [
        ("34", "1", "33"),
        ("66", "1", "65"),
        ("67", "2", "65"),
        ("99", "2", "97"),
        ("100", "3", "97"),
        ("101", "3", "98"),
        ("123456789", "3703703", "119753086"),
        ("9007199254740993000000000000000001", "270215977642229790000000000000000", "8736983277098763210000000000000001"),
        (
            "115792089237316195423570985008687907853269984665640564039457584007913129639935",
            "3473762677119485862707129550260637235598099539969216921183727520237393889198",
            "112318326560196709560863855458427270617671885125671347118273856487675735750737",
        ),
    ] {
        for symbol in ["MON", "USDC"] {
            let quote = collectible_sale_quote(143, symbol, gross).unwrap();
            assert_eq!(quote.price.units, gross);
            assert_eq!(quote.fee.units, fee);
            assert_eq!(quote.proceeds.units, proceeds);
            assert_eq!(quote.proceeds.symbol, symbol);
            assert_eq!(quote.fee.symbol, symbol);
        }
    }
    let usdc = collectible_sale_quote(143, "USDC", "123456789").unwrap();
    assert_eq!(usdc.fee.display, "3.703703");
    assert_eq!(usdc.proceeds.display, "119.753086");
    let preview = collectible_sale_quote(10143, "USDC", "1").unwrap();
    assert_eq!(preview.fee.units, "0");
    assert_eq!(preview.proceeds.units, "1");
    assert!(collectible_sale_quote(143, "SDUST", "100").is_none());
    assert!(collectible_sale_quote(10143, "MON", "0").is_none());
    assert!(collectible_sale_quote(1, "MON", "34").is_none());
    for invalid in ["0", "33", "1.0", "-1", "1e6", "115792089237316195423570985008687907853269984665640564039457584007913129639936"] {
        assert!(collectible_sale_quote(143, "MON", invalid).is_none());
    }
}

#[test]
fn listing_and_checkout_enforce_mainnet_minimum_and_currency_rules() {
    assert_eq!(collectible_mint_quote(143, "MON").unwrap().display, "1");
    assert!(collectible_mint_quote(143, "USDC").is_none());
    assert!(collectible_mint_quote(1, "MON").is_none());
    assert!(collectible_mint_quote(10143, "USDC").is_some());
    assert!(collectible_mint_price("USDC").is_none());
    assert_eq!(collectible_mint_price("MON"), collectible_mint_quote(143, "MON"));
    let owned = mainnet(OWNER, raw(OWNER, None, 1, 1));
    assert!(collectible_list(owned.clone(), Some(OTHER), "USDC", "0.000033", UNTIL).is_none());
    assert!(collectible_list(owned, None, "USDC", "0.000034", UNTIL).is_some());
    let mut sale = raw(OWNER, None, 1, 2);
    sale[5] = word(USDC.token.unwrap());
    sale[6] = uint(33).unwrap();
    sale[7] = uint(UNTIL).unwrap();
    assert!(collectible_buy(mainnet(OTHER, sale), OWNER, "2", "USDC", "33").is_none());
    sale[6] = uint(34).unwrap();
    let review = collectible_buy(mainnet(OTHER, sale), OWNER, "2", "USDC", "34").unwrap();
    assert_eq!(review.value, "0");
    assert_eq!(review.approval_data.unwrap(), call("approve(address,uint256)", &[word(CONTRACT), uint(34).unwrap()]));
    assert_eq!(review.sale.unwrap().fee.display, "0.000001");
}

#[test]
fn mint_approval_is_explicit_and_only_for_the_exact_fresh_checkout() {
    let free = mainnet(OWNER, [[0; 32]; 8]);
    let checkout = public_checkout();
    let review = collectible_checkout(checkout.clone(), &[], &[]).unwrap();
    let confirm = |ctx, shown, yes| collectible_confirm_checkout(CollectibleCheckout { context: ctx, ..checkout.clone() }, &[], &[], shown, yes);
    assert_eq!(confirm(free.clone(), review.clone(), true), Some(review.clone()));
    assert!(confirm(free.clone(), review.clone(), false).is_none());
    assert!(confirm(CollectibleContext { wallet: OTHER.into(), ..free.clone() }, review.clone(), true).is_none());
    assert!(confirm(CollectibleContext { now: UNTIL * 1000, ..free.clone() }, review.clone(), true).is_none());
    assert!(confirm(mainnet(OWNER, raw(OTHER, None, 1, 1)), review.clone(), true).is_none());
    for changed in [
        CollectibleReview { value: "0".into(), ..review.clone() },
        CollectibleReview { data: "0x".into(), ..review.clone() },
        CollectibleReview { contract: OTHER.into(), ..review.clone() },
        CollectibleReview { price: collectible_price("MON", "2"), ..review.clone() },
        CollectibleReview { approval_data: Some("0x".into()), ..review.clone() },
        CollectibleReview { name: "other".into(), ..review.clone() },
    ] {
        assert!(confirm(free.clone(), changed, true).is_none());
    }
}

fn public_checkout() -> CollectibleCheckout {
    let context = mainnet(OWNER, [[0; 32]; 8]);
    CollectibleCheckout {
        signature: authorize(context.clone(), "MON"),
        context,
        directory: "0x1111111111111111111111111111111111111111".into(),
        priority_ends_at: NOW / 1000,
        nonce: nonce(0),
        deadline: UNTIL,
        legacy: CollectibleLegacy { holder: format!("0x{:064x}{:0192x}", 96, 0), nonce: 0 },
        mode: "mint".into(),
    }
}

fn issued(mut request: CollectibleCheckout, key: &[u8]) -> (CollectibleCheckout, String) {
    request.signature.clear();
    let digest = collectible_checkout_digest(request.clone(), key).unwrap();
    request.signature = hexed(&chain_sign(&unhex(TEST_REGISTRAR).unwrap(), &digest).unwrap());
    (request, hex(&digest))
}

fn old_claim(key: &[u8], since: i64) -> CollectibleLegacy {
    let holder = format!("0x{:064x}{:0<64}{:064x}{:064x}{:0<128}", 96, name_of(key).unwrap(), since, 33, hex(key));
    CollectibleLegacy { holder, nonce: 1 }
}

#[test]
fn mainnet_requires_active_directory_and_exactly_ninety_days_before_a_public_mint() {
    let request = public_checkout();
    assert!(collectible_checkout(request.clone(), &[], &[]).is_some());
    let key = public_key(&uint(1).unwrap()).unwrap();
    assert_eq!(collectible_nonce_read(&key).unwrap(), format!("0xfdf545a4{:0<64}", name_of(&key).unwrap()));
    assert!(collectible_read("alice", "holder").unwrap().starts_with("0xfe6a9a8c"));
    for changed in [
        CollectibleCheckout { context: context(OWNER, [[0; 32]; 8]), ..request.clone() },
        CollectibleCheckout { priority_ends_at: 0, ..request.clone() },
        CollectibleCheckout { priority_ends_at: NOW / 1000 + 1, ..request.clone() },
        CollectibleCheckout { priority_ends_at: NOW / 1000 + 90 * 86400 + 1, ..request.clone() },
        CollectibleCheckout { directory: names::CONTRACT.into(), ..request.clone() },
        CollectibleCheckout { directory: CONTRACT.into(), ..request.clone() },
        CollectibleCheckout { directory: NOWHERE.into(), ..request.clone() },
        CollectibleCheckout { directory: String::new(), ..request.clone() },
        CollectibleCheckout { legacy: old_claim(&key, 10), ..request.clone() },
        CollectibleCheckout { legacy: CollectibleLegacy { holder: "0x".into(), nonce: 0 }, ..request.clone() },
        CollectibleCheckout { legacy: CollectibleLegacy { holder: format!("{}00", request.legacy.holder), nonce: 0 }, ..request.clone() },
        CollectibleCheckout { nonce: nonce(1), ..request.clone() },
    ] {
        assert!(collectible_checkout(changed, &[], &[]).is_none());
    }
}

#[test]
fn holder_voucher_matches_foundry_and_cannot_change_the_claimant_or_turn_into_a_public_mint() {
    let key = public_key(&uint(1).unwrap()).unwrap();
    let id = name_of(&key).unwrap();
    assert_eq!(id, "5baff89de7de5c1d7b6193a1567ceeeb");
    let request = CollectibleCheckout { mode: "holderMint".into(), priority_ends_at: NOW / 1000 + 1, ..public_checkout() };
    assert!(collectible_checkout(request.clone(), &key, &[]).is_none());
    let (checkout, digest) = issued(request, &key);
    assert_eq!(digest, "6339ca383362635a13f231a27f5149c01b63f360af5c7b623bdf0351460cc3e1");
    let review = collectible_checkout(checkout.clone(), &key, &[]).unwrap();
    assert_eq!(review.action, "holderMint");
    assert_eq!(review.identity, Some(id));
    assert_eq!(review.data.len(), 10 + 10 * 64);
    assert_eq!(review.value, "1000000000000000000");
    assert!(collectible_upgrade_words(checkout.clone(), &key).is_none());
    assert!(collectible_checkout(checkout.clone(), &public_key(&[2; 32]).unwrap(), &[]).is_none());
    assert!(collectible_checkout(checkout.clone(), &[], &[]).is_none());
    assert!(collectible_checkout(CollectibleCheckout { legacy: old_claim(&key, 10), ..checkout.clone() }, &key, &[]).is_none());
    assert!(collectible_checkout(CollectibleCheckout { signature: checkout.signature, ..public_checkout() }, &key, &[]).is_none());
}

#[test]
fn secondary_checkout_on_activation_day_is_bound_to_the_account_and_wallet() {
    let key = public_key(&uint(3).unwrap()).unwrap();
    let priority_ends_at = NOW / 1000 + 90 * 86400;
    let request = CollectibleCheckout { priority_ends_at, ..public_checkout() };
    assert!(collectible_checkout(request.clone(), &key, &[]).is_none());
    let (checkout, _) = issued(CollectibleCheckout { mode: "holderMint".into(), ..request }, &key);
    let review = collectible_checkout(checkout.clone(), &key, &[]).unwrap();
    assert_eq!(review.identity, name_of(&key));
    assert_eq!(review.value, "1000000000000000000");
    assert!(collectible_checkout(checkout.clone(), &public_key(&uint(4).unwrap()).unwrap(), &[]).is_none());
    let context = CollectibleContext { wallet: OTHER.into(), ..checkout.context.clone() };
    assert!(collectible_checkout(CollectibleCheckout { context, ..checkout.clone() }, &key, &[]).is_none());
    assert!(collectible_checkout(CollectibleCheckout { mode: "mint".into(), ..checkout }, &key, &[]).is_none());
}

#[test]
fn atomic_upgrade_matches_foundry_and_cannot_release_a_name_separately() {
    let own = uint(1).unwrap();
    let key = public_key(&own).unwrap();
    let start = NOW / 1000 - 1;
    let request = CollectibleCheckout {
        mode: "upgrade".into(),
        priority_ends_at: start + 90 * 86400,
        nonce: nonce(1),
        legacy: old_claim(&key, start),
        ..public_checkout()
    };
    assert!(collectible_upgrade_words(request.clone(), &key).is_none());
    let (checkout, digest) = issued(request, &key);
    assert_eq!(digest, "bb5a0dd69e33651ce1dce99a06a63c84210c7db47424abd38c8761ea1c4dcac9");
    let words = collectible_upgrade_words(checkout.clone(), &key).unwrap();
    assert_eq!(words.len(), 235);
    assert_eq!(hex(&sha256(&words)), "5386db4d9b6afee32265aef33413cc6bd95822577aaec7708d52b91daf69c5ab");
    let proof = sign(&own, &words).unwrap();
    let review = collectible_checkout(checkout.clone(), &key, &proof).unwrap();
    assert_eq!(review.action, "upgrade");
    assert_eq!(review.value, "1000000000000000000");
    assert_eq!(review.data.len(), 10 + 13 * 64);
    assert_eq!(review.identity, name_of(&key));
    assert!(collectible_checkout(checkout.clone(), &key, &[]).is_none());
    assert!(collectible_upgrade_words(checkout.clone(), &public_key(&[2; 32]).unwrap()).is_none());
    assert!(collectible_release_words(checkout.context.clone(), checkout.legacy.clone(), UNTIL).is_none());
    for changed in [
        CollectibleCheckout { directory: "0x2222222222222222222222222222222222222222".into(), ..checkout.clone() },
        CollectibleCheckout { nonce: nonce(2), ..checkout.clone() },
        CollectibleCheckout { deadline: UNTIL - 1, ..checkout.clone() },
        CollectibleCheckout { legacy: old_claim(&key, start + 1), ..checkout.clone() },
        CollectibleCheckout { legacy: CollectibleLegacy { nonce: 2, ..checkout.legacy.clone() }, ..checkout.clone() },
        CollectibleCheckout { legacy: CollectibleLegacy { nonce: -1, ..checkout.legacy.clone() }, ..checkout.clone() },
        CollectibleCheckout { context: CollectibleContext { wallet: OTHER.into(), ..checkout.context.clone() }, ..checkout.clone() },
    ] {
        assert!(collectible_confirm_checkout(changed, &key, &proof, review.clone(), true).is_none());
    }
}

#[test]
fn connected_wallet_accepts_the_reviews_canonical_mainnet_address_only() {
    use crate::money::payments::is_username_contract;
    let deployed = read_payee("0x914c2cc6966be297b95217a4eac0799e6896afbf").unwrap();
    assert!(is_username_contract(&deployed));
    assert!(!is_username_contract(OWNER));
}

#[test]
fn connected_wallet_gets_only_an_approved_current_username_call() {
    let pay = payment();
    let now = pay.reviewed.deadline.unwrap() * 1000 - 180_000;
    let wallet = pay.reviewed.wallet.clone();
    let params = peer_params(pay.clone(), &wallet, now).unwrap();
    let tx = &params.list().unwrap()[0];
    assert_eq!(tx.get_str("from"), Some(wallet.as_str()));
    assert_eq!(tx.get_str("value"), Some("0xde0b6b3a7640000"));
    assert_eq!(tx.get_str("to"), Some(pay.reviewed.contract.as_str()));
    assert_eq!(tx.get_str("data"), Some(pay.reviewed.data.as_str()));
    assert_eq!(tx.get_str("nonce"), Some("0x7"));
    assert!(peer_params(pay.clone(), &wallet, now + 180_000).is_none());
    assert!(peer_params(pay.clone(), "another wallet", now).is_none());
    assert!(peer_params(CollectiblePayment { approved: false, ..pay.clone() }, &wallet, now).is_none());
    let mut forged = pay;
    forged.reviewed.data.push_str("00");
    assert!(peer_params(forged, &wallet, now).is_none());
}

fn payment() -> CollectiblePayment {
    let checkout = public_checkout();
    CollectiblePayment {
        reviewed: collectible_checkout(checkout.clone(), &[], &[]).unwrap(),
        approved: true,
        checkout: Some(checkout),
        binding: None,
        gift: None,
        key: vec![],
        signature: vec![],
        nonce: "7".into(),
        gas: "345678".into(),
        tip: "2000000000".into(),
        most: "50000000000".into(),
    }
}

#[test]
fn a_wallet_can_only_sign_a_reconstructed_confirmed_mainnet_registration_or_binding() {
    use crate::money::tx::{Tx, keccak};
    let pay = payment();
    let own = uint(1).unwrap();
    let key = public_key(&own).unwrap();
    let context = mainnet(OWNER, raw(OWNER, None, 1, 1));
    let words = collectible_binding_words(context.clone(), &nonce(0), UNTIL).unwrap();
    let signature = sign(&own, &words).unwrap();
    let binding = CollectibleBinding { context: context.clone(), nonce: nonce(0), deadline: UNTIL };
    let review = collectible_bind(context, &nonce(0), UNTIL, &key, &signature).unwrap();
    let bind = CollectiblePayment { checkout: None, binding: Some(binding.clone()), reviewed: review, key, signature, ..pay.clone() };
    for request in [pay.clone(), bind.clone()] {
        let digest = collectible_tx_hash(request.clone()).unwrap();
        let expected = Tx {
            chain: 143,
            nonce: 7.into(),
            tip: 2_000_000_000.into(),
            most: 50_000_000_000.into(),
            gas: 345_678.into(),
            to: CONTRACT.into(),
            data: request.reviewed.data.clone(),
            value: Amount::read(&request.reviewed.value).unwrap(),
        };
        assert_eq!(digest, keccak(&expected.unsigned()));
        let wrong = chain_sign(&[4; 32], &digest).unwrap();
        assert!(collectible_signed_tx(request.clone(), &wrong).is_none());
        let wallet = chain_sign(&own, &digest).unwrap();
        let signed = collectible_signed_tx(request.clone(), &wallet).unwrap();
        assert_eq!((signed.raw, signed.hash), expected.signed(wallet.as_slice().try_into().unwrap()));
        let changed = CollectiblePayment { gas: "345679".into(), ..request.clone() };
        assert!(collectible_signed_tx(changed, &wallet).is_none());
    }
    for changed in [
        CollectiblePayment { approved: false, ..pay.clone() },
        CollectiblePayment { binding: Some(binding), ..pay.clone() },
        CollectiblePayment { checkout: None, ..pay.clone() },
        CollectiblePayment { reviewed: CollectibleReview { contract: OTHER.into(), ..pay.reviewed.clone() }, ..pay.clone() },
        CollectiblePayment { reviewed: CollectibleReview { data: "0xdeadbeef".into(), ..pay.reviewed.clone() }, ..pay.clone() },
        CollectiblePayment { reviewed: CollectibleReview { value: "1".into(), ..pay.reviewed.clone() }, ..pay.clone() },
        CollectiblePayment { reviewed: CollectibleReview { chain: 10143, ..pay.reviewed.clone() }, ..pay.clone() },
        CollectiblePayment { nonce: "01".into(), ..pay.clone() },
        CollectiblePayment { tip: "50000000001".into(), ..pay.clone() },
        CollectiblePayment { gas: "0".into(), ..pay.clone() },
        CollectiblePayment { most: "0".into(), ..pay.clone() },
        CollectiblePayment { signature: vec![], ..bind.clone() },
    ] {
        assert!(collectible_tx_hash(changed).is_none());
    }
}

#[test]
fn gifts_rebuild_one_safe_transfer_and_reject_changed_ownership_or_recipient() {
    let mut context = mainnet(OWNER, raw(OWNER, None, 2, 3));
    context.network.contract = "0x914c2cc6966be297b95217a4eac0799e6896afbf".into();
    let reviewed = collectible_gift(context.clone(), OTHER).unwrap();
    assert_eq!(reviewed.value, "0");
    assert!(reviewed.data.starts_with("0x42842e0e"));
    let gift = CollectibleGift { original: context.alias.clone(), context, recipient: OTHER.into(), until: UNTIL };
    let pay = CollectiblePayment { checkout: None, gift: Some(gift.clone()), reviewed, ..payment() };
    let digest = collectible_tx_hash(pay.clone()).unwrap();
    let sig = chain_sign(&uint(1).unwrap(), &digest).unwrap();
    assert!(collectible_signed_tx(pay.clone(), &sig).is_some());
    assert!(peer_params(pay.clone(), OWNER, NOW).is_some());
    assert!(peer_params(pay.clone(), OWNER, UNTIL * 1000).is_none());
    assert!(peer_params(pay.clone(), OTHER, NOW).is_none());
    let mut changed = gift.clone();
    changed.context.alias.reply = alias("ALICE", raw(OWNER, None, 3, 4)).reply;
    for bad in [
        CollectiblePayment { gift: Some(changed), ..pay.clone() },
        CollectiblePayment { gift: Some(CollectibleGift { recipient: OWNER.into(), ..gift.clone() }), ..pay.clone() },
        CollectiblePayment { gift: Some(CollectibleGift { until: NOW / 1000, ..gift }), ..pay.clone() },
        CollectiblePayment { approved: false, ..pay.clone() },
        CollectiblePayment { checkout: payment().checkout, ..pay.clone() },
        CollectiblePayment { reviewed: CollectibleReview { value: "1".into(), ..pay.reviewed.clone() }, ..pay.clone() },
        CollectiblePayment { reviewed: CollectibleReview { data: "0x1234".into(), ..pay.reviewed.clone() }, ..pay },
    ] {
        assert!(collectible_tx_hash(bad).is_none());
    }
}

const HELPER: &str = "0x2222222222222222222222222222222222222222";
const FRIEND: &str = "0x4444444444444444444444444444444444444444";

fn batch_request() -> BatchRegistration {
    let key = public_key(&uint(1).unwrap()).unwrap();
    let mut items = Vec::new();
    for (name, recipient, mode) in [("maya", OWNER, "mint"), ("749", FRIEND, "holderMint")] {
        let mut checkout = public_checkout();
        checkout.context.wallet = HELPER.into();
        checkout.context.alias.name = name.into();
        checkout.mode = mode.into();
        let (checkout, digest) = issued(checkout, &key);
        let delivery = batch::delivery(HELPER, word(&digest), OWNER, recipient);
        items.push(BatchAuthorization {
            checkout,
            recipient: recipient.into(),
            delivery: hexed(&chain_sign(&unhex(TEST_REGISTRAR).unwrap(), &delivery).unwrap()),
        });
    }
    BatchRegistration { helper: HELPER.into(), payer: OWNER.into(), key: key.to_vec(), items }
}

#[test]
fn batch_abi_and_issuer_signatures_bind_both_destinations() {
    let digest = batch::delivery(HELPER, [0x11; 32], "0x3333333333333333333333333333333333333333", FRIEND);
    assert_eq!(hex(&digest), "819bc5a98ebfbf9e22953a596ea429fcb3a03f2ab993a29f1d52557f7d824aed");
    let request = batch_request();
    let order = collectible_batch_order(request.clone()).unwrap();
    assert_eq!(order.value, "2000000000000000000");
    assert_eq!(order.rows[1].name, "749");
    let bytes = unhex(&order.data[2..]).unwrap();
    assert_eq!(&order.data[..10], "0x60e9c5d4");
    let (words, tail) = bytes[4..].as_chunks::<32>();
    assert!(tail.is_empty());
    assert_eq!(words.len(), 32);
    assert_eq!(words[2], uint(64).unwrap());
    assert_eq!(words[3], uint(512).unwrap());
    for i in 0..2 {
        let tuple = &words[4 + 14 * i..];
        assert_eq!(tuple[0], word(&tradable(&order.rows[i].name).unwrap().key));
        assert_eq!(tuple[1], if i == 0 { [0; 32] } else { checkout::account(&request.key).unwrap() });
        assert_eq!(tuple[2], word(&order.rows[i].recipient));
        assert_eq!(tuple[3], uint(UNTIL).unwrap());
        assert_eq!(tuple[4], uint(192).unwrap());
        assert_eq!(tuple[5], uint(320).unwrap());
        for (start, sig) in [(6, &request.items[i].checkout.signature), (10, &request.items[i].delivery)] {
            assert_eq!(tuple[start], uint(65).unwrap());
            assert_eq!(&hexed(&tuple[start + 1..start + 4].concat()[..65]), sig);
        }
    }
    for change in 0..10 {
        let mut broken = request.clone();
        match change {
            0 => broken.payer = FRIEND.into(),
            1 => broken.helper = FRIEND.into(),
            2 => broken.items[1].recipient = OWNER.into(),
            3 => broken.items[0].checkout.mode = "upgrade".into(),
            4 => broken.items[1].delivery = request.items[0].delivery.clone(),
            5 => broken.items[0].checkout.nonce = nonce(2),
            6 => broken.items.push(request.items[0].clone()),
            7 => broken.key.clear(),
            8 => broken.items.clear(),
            _ => broken.items[0].checkout.signature.clear(),
        }
        assert!(collectible_batch_order(broken).is_none(), "{change}");
    }
}

#[test]
fn batch_signing_needs_an_exact_unexpired_review_and_the_expected_wallet() {
    let request = batch_request();
    let fees = BatchFees { gas: "1200000".into(), nonce: "2".into(), tip: "2000000000".into(), most: "110000000000".into() };
    let approved = collectible_batch_approval(request.clone(), fees.clone()).unwrap();
    assert_eq!(approved.maximum_total, "2132000000000000000");
    let hash = collectible_batch_hash(request.clone(), approved.clone(), true, NOW).unwrap();
    let sig = chain_sign(&uint(1).unwrap(), &hash).unwrap();
    assert!(collectible_batch_signed(request.clone(), approved.clone(), true, NOW, &sig).is_some());
    assert!(
        collectible_batch_signed(request.clone(), approved.clone(), true, NOW, &chain_sign(&unhex(TEST_REGISTRAR).unwrap(), &hash).unwrap())
            .is_none()
    );
    assert!(collectible_batch_hash(request.clone(), approved.clone(), false, NOW).is_none());
    assert!(collectible_batch_hash(request.clone(), approved.clone(), true, UNTIL * 1000).is_none());
    let mut altered = approved;
    altered.order.rows.swap(0, 1);
    assert!(collectible_batch_hash(request.clone(), altered, true, NOW).is_none());
    for gas in ["0", "1000", "100000000", "01200000"] {
        assert!(collectible_batch_approval(request.clone(), BatchFees { gas: gas.into(), ..fees.clone() }).is_none());
    }
}

#[test]
fn batch_receipts_require_final_helper_events_in_order_and_an_exact_refund() {
    use crate::json;
    use crate::money::tx::keccak;
    let order = collectible_batch_order(batch_request()).unwrap();
    let event = |index: usize, registered: bool| {
        let row = &order.rows[index];
        let kind = if registered { "Registered(bytes32,address,address,uint256)" } else { "Skipped(bytes32,address,address,uint256)" };
        let topics =
            vec![hexed(&keccak(kind.as_bytes())), hexed(&word(&tradable(&row.name).unwrap().key)), hexed(&word(OWNER)), hexed(&word(&row.recipient))];
        json!({"address":HELPER,"topics":topics,"data":nonce(index as i64)})
    };
    let summary = |amount: i64| {
        let topics = vec![hexed(&keccak(b"BatchSettled(address,uint256,uint256)")), hexed(&word(OWNER))];
        json!({"address":HELPER,"topics":topics,"data":hexed(&[uint(1).unwrap(),uint(amount).unwrap()].concat())})
    };
    let receipt = |logs: Vec<crate::json::Json>| json!({"status":"0x1","from":OWNER,"to":HELPER,"logs":logs,"transactionHash":nonce(9)}).to_string();
    let row = &order.rows[1];
    let token = word(&tradable(&row.name).unwrap().key);
    let transfer = |from: &str, to: &str| {
        let topics = vec![hexed(&keccak(b"Transfer(address,address,uint256)")), hexed(&word(from)), hexed(&word(to)), hexed(&token)];
        json!({"address":order.collection.clone(),"topics":topics,"data":"0x"})
    };
    let minted = |price: i64| {
        let topics = vec![hexed(&keccak(b"Minted(bytes32,address,address,uint256)")), hexed(&token), hexed(&word(HELPER))];
        json!({"address":order.collection.clone(),"topics":topics,"data":hexed(&[[0;32],uint(price).unwrap()].concat())})
    };
    const ONE_MON: i64 = 1_000_000_000_000_000_000;
    let logs = vec![event(0, false), transfer(NOWHERE, HELPER), minted(ONE_MON), transfer(HELPER, FRIEND), event(1, true), summary(ONE_MON)];
    let valid = receipt(logs.clone());
    let check = |s: &str| collectible_batch_settlement(order.clone(), &nonce(9), s);
    let result = check(&valid).unwrap();
    assert_eq!(result.outcomes, ["skipped", "gifted"]);
    assert_eq!(result.refunded, "1000000000000000000");
    assert!(check(&valid.replace(&hexed(&word(FRIEND)), &hexed(&word(HELPER)))).is_none());
    assert!(check(&valid.replace(HELPER, FRIEND)).is_none());
    for missing in 0..logs.len() {
        let mut altered = logs.clone();
        altered.remove(missing);
        assert!(check(&receipt(altered)).is_none());
    }
    for (index, wrong) in
        [(1, transfer(OWNER, HELPER)), (2, minted(1)), (3, transfer(HELPER, OWNER)), (4, event(1, false)), (4, event(0, false)), (5, summary(1))]
    {
        let mut altered = logs.clone();
        altered[index] = wrong;
        assert!(check(&receipt(altered)).is_none());
    }
    let mut changed = logs.clone();
    changed.swap(1, 2);
    assert!(check(&receipt(changed)).is_none());
    let mut changed = logs.clone();
    changed.insert(3, minted(ONE_MON));
    assert!(check(&receipt(changed)).is_none());
    assert!(check(&valid.replace(&order.collection, FRIEND)).is_none());
    // An unrelated collection transfer is not evidence of a mint through the helper.
    let mut changed = logs;
    changed.insert(4, transfer(OWNER, FRIEND));
    assert_eq!(check(&receipt(changed)), Some(result));
    assert!(collectible_batch_settlement(order, &nonce(10), &valid).is_none());
}

mod sponsored_registration;
