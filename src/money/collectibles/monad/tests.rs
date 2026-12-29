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
    let digest = state.mint_digest(&state.network.currency(symbol).unwrap(), &collectible_mint_price(symbol).unwrap(), &nonce(0), UNTIL).unwrap();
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
    let digest = state.mint_digest(token, &collectible_mint_price("USDC").unwrap(), &nonce(0), UNTIL).unwrap();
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
    let mint = |symbol, voucher: &str| collectible_mint(free.clone(), symbol, &nonce(0), UNTIL, voucher);
    let voucher = authorize(free.clone(), "MON");
    let plan = mint("MON", &voucher).unwrap();
    assert_eq!(plan.chain, 143);
    assert!(plan.sale.is_none());
    assert_eq!(plan.value, "1000000000000000000");
    assert_eq!(plan.currency.as_deref(), Some(NOWHERE));
    assert!(plan.approval_data.is_none());
    assert!(mint("USDC", &authorize(free.clone(), "USDC")).is_none());
    let state = Current::read(free.clone()).unwrap();
    let different = collectible_price("MON", "1.000000000000000001").unwrap();
    let digest = state.mint_digest(NOWHERE, &different, &nonce(0), UNTIL).unwrap();
    let changed = hexed(&chain_sign(&unhex(TEST_REGISTRAR).unwrap(), &digest).unwrap());
    assert!(mint("MON", &changed).is_none());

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
    assert_eq!(collectible_mint_quote(10143, "USDC"), collectible_mint_price("USDC"));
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
    let voucher = authorize(free.clone(), "MON");
    let review = collectible_mint(free.clone(), "MON", &nonce(0), UNTIL, &voucher).unwrap();
    let confirm = |ctx, shown, yes| collectible_confirm_mint(ctx, "MON", &nonce(0), UNTIL, &voucher, shown, yes);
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
