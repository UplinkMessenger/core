use super::super::amount::Amount;
use super::super::chain::Asset;
use super::super::names::{Act, signed_bytes};
use super::super::tx::{Domain, call, keccak, read_signature, record_hash, rlp, rlp_list, signer, text_hash, word};
use super::*;
use crate::crypto::verify;
use crate::signed::read_wallet;
use crate::text::base64;

/// The examples of the RLP specification.
#[test]
fn bytes_are_laid_out_as_the_standard_shows() {
    let number = |it: u64| rlp(&Amount::from(it).bytes());
    assert_eq!(rlp(b"dog"), b"\x83dog");
    assert_eq!(rlp_list(&[rlp(b"cat"), rlp(b"dog")].concat()), b"\xc8\x83cat\x83dog");
    assert_eq!((rlp(b""), rlp_list(&[]), number(0)), (vec![0x80], vec![0xc0], vec![0x80]));
    assert_eq!((rlp(&[0]), number(15), number(1024)), (vec![0], vec![0x0f], vec![0x82, 4, 0]));
    let long = b"Lorem ipsum dolor sit amet, consectetur adipisicing elit";
    assert_eq!(rlp(long), [&[0xb8, 0x38][..], long].concat());
    let nothing = rlp_list(&[]);
    let one = rlp_list(&nothing);
    assert_eq!(
        rlp_list(&[nothing.clone(), one.clone(), rlp_list(&[nothing, one].concat())].concat()),
        [0xc7, 0xc0, 0xc1, 0xc0, 0xc3, 0xc0, 0xc1, 0xc0]
    );
}

/// EIP-155's example.
#[test]
fn a_transaction_is_signed_as_the_standard_shows() {
    let number = |it: u64| rlp(&Amount::from(it).bytes());
    let to = rlp(&[0x35; 20]);
    let fields = [number(9), number(20_000_000_000), number(21_000), to, number(1_000_000_000_000_000_000), rlp(&[])].concat();
    let hash = keccak(&rlp_list(&[fields, number(1), number(0), number(0)].concat()));
    assert_eq!(hex(&hash), "daf5a779ae972f972197303d7b574746c7ef83eadac0f2791ad23db92e4c8e53");
    // It ends in 0 there: 35, twice the chain and which of the two it is come to 37.
    let made = [
        "0x28ef61340bd939bc2195fe537567866003e1a15d3c71ff63e1590620aa636276",
        "67cbe9d8997f761aecb703304b3800ccf555c9f3dc64214b297fb1966a3b6d83",
        "1b",
    ];
    assert_eq!(text(&signed_by(&"46".repeat(32), &hash)), made.concat());
}

/// EIP-712's example, the letter from Cow to Bob.
#[test]
fn a_record_is_signed_as_the_standard_shows() {
    const PERSON: &str = "Person(string name,address wallet)";
    let person = |name: &str, wallet: &str| record_hash(PERSON, &[keccak(name.as_bytes()), word(wallet)]);
    let domain = Domain { name: "Ether Mail", version: "1", chain: 1, contract: "0xCcCCccccCCCCcCCCCCCcCcCccCcCCCcCcccccccC" };
    assert_eq!(hex(&domain.hash()), "f2cee375fa42b42143804025fc449deafd50cc031ca257e0b194a650a912090f");
    let fields = [
        person("Cow", "0xCD2a3d9F938E13CD947Ec05AbC7FE734Df8DD826"),
        person("Bob", "0xbBbBBBBbbBBBbbbBbbBbbbbBBbBbbbbBbBbbBBbB"),
        keccak(b"Hello, Bob!"),
    ];
    let hash = domain.hash_to_sign(&format!("Mail(Person from,Person to,string contents){PERSON}"), &fields);
    assert_eq!(hex(&hash), "be609aee343fb3c4b28e1df9e632fca64fcfaede20f02e86244efddf30957bd2");
    let signature = signed_by(&hex(&keccak(b"cow")), &hash);
    let made = [
        "0x4355c47d63924e8a72e509b65029052eb6c299d53a04e167c5775fd466751c9d",
        "07299936d304c153f6443dfa05f40ff007d72911b6f72307f996231605b91562",
        "1c",
    ];
    assert_eq!(text(&signature), made.concat());
    assert_eq!(signer(&hash, &read_signature(&made.concat()).unwrap()).unwrap(), "0xCD2a3d9F938E13CD947Ec05AbC7FE734Df8DD826");
}

/// EIP-55's examples.
#[test]
fn an_address_mistyped_is_told_by_its_capitals() {
    for address in [
        "0x5aAeb6053F3E94C9b9A09f33669435E7Ef1BeAed",
        "0xfB6916095ca1df60bB79Ce92cE3Ea74c37c5d359",
        "0xdbF03B407c01E7cD3CBea99509d93f8DDDC8C6FB",
        "0xD1220A0cf47c7B9Be7A2E6BA89F429762e7b9aDb",
    ] {
        assert_eq!(read_wallet(&address.to_lowercase()).as_deref(), Some(address));
        assert_eq!(read_wallet(address).as_deref(), Some(address));
        assert_eq!(read_wallet(&address.replace('b', "B")), None, "{address}");
    }
}

/// A signature has two forms, and chains take the one with the lower s.
#[test]
fn a_signature_in_its_other_form_is_nobodys() {
    let hash = text_hash("hello");
    let good = read_signature(text(&signed(&hash))).unwrap();
    assert_eq!(signer(&hash, &good).as_deref(), Some(OWN));
    let mut other = good;
    // The curve's order less s, and the other way round.
    let order = unhex("fffffffffffffffffffffffffffffffebaaedce6af48a03bbfd25e8cd0364141").unwrap();
    let mut borrow = 0;
    for at in (0..32).rev() {
        let left = i16::from(order[at]) - i16::from(good[32 + at]) - borrow;
        borrow = i16::from(left < 0);
        other[32 + at] = left.rem_euclid(256) as u8;
    }
    other[64] = 55 - good[64];
    assert_eq!(signer(&hash, &other), None);
    let short = |way| signer(&hash, &[&good[..64], &[way]].concat().try_into().unwrap());
    assert_eq!((short(good[64] - 27).as_deref(), short(29), short(2)), (Some(OWN), None, None));
}

#[test]
fn a_name_is_claimed_and_let_go_in_the_contracts_own_bytes() {
    let file = Json::read(include_str!("../../../vectors/name_chain_v1.json")).unwrap();
    let words = |key: &str| unhex(&text(at(&file, key))[2..]).unwrap();
    let public = base64::decode(text(at(&file, "key"))).unwrap();
    let (name, public) = (words("nameKey").try_into().unwrap(), public.try_into().unwrap());
    for case in list(at(&file, "cases")) {
        let get = |key| number(at(case, key));
        let act = if get("op") == 1 { Act::Claim } else { Act::Release };
        let bytes = signed_bytes(get_chain(&file), text(at(&file, "contract")), act, &name, &public, get("nonce") as u64, get("deadline"));
        assert_eq!(hex(&bytes), text(at(case, "hex")));
        let signature = ["r", "s"].map(|key| unhex(&text(at(case, key))[2..]).unwrap()).concat();
        assert!(verify(&public, &bytes, &signature));
    }
}
fn get_chain(file: &Json) -> i64 {
    number(at(file, "chain"))
}

/// What the contracts' own calls begin with, as every chain's sites list them.
#[test]
fn calls_begin_as_they_are_known_to() {
    assert_eq!(call("transfer(address,uint256)", &[]), "0xa9059cbb");
    assert_eq!(call("balanceOf(address)", &[]), "0x70a08231");
    assert_eq!(Asset::all().map(Asset::id).collect::<Vec<_>>(), ["143", "143:usdc", "10143", "10143:sdust"]);
}
