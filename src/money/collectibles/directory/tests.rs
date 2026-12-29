use super::*;
use crate::crypto::public_key;

#[test]
fn suffixes_are_exact_and_never_fold_into_the_reserved_or_legacy_name() {
    for suffix in ["0001", "0010", "1023", "9999"] {
        let name = format!("maya#{suffix}");
        let parsed = directory_name(&format!("  @Maya#{suffix}  ")).unwrap();
        assert_eq!(parsed.base, "maya");
        assert_eq!(parsed.name, name);
        assert_eq!(parsed.suffix.as_deref(), Some(suffix));
        assert!(crate::signed::is_username("maya"));
        assert!(!crate::signed::is_username(&name));
        assert!(collectible_name(&name).is_none());
    }
    for bad in [
        "maya#",
        "maya#0",
        "maya#123",
        "maya#0000",
        "maya#00001",
        "maya#１２３４",
        "maya#1234@relay.example",
        "maya #1234",
        "maya# 1234",
        "maya#12 3",
        "maya##1234",
        "maya#1234#9999",
        "maya#12a4",
        "ma#0001",
        "@#1234",
    ] {
        assert!(directory_name(bad).is_none(), "{bad}");
        assert!(directory_request(bad, "lookup").is_none());
    }
    for base in super::super::PROTECTED {
        let full = format!("{base}#0123");
        assert!(directory_name(&full).unwrap().protected);
        assert!(directory_request(base, "claim").is_none());
        assert!(directory_request(&full, "lookup").is_none());
        assert!(directory_display(base, Some("0123"), true, false).is_none());
        assert!(directory_display(base, None, true, true).is_none());
    }
}

#[test]
fn legacy_display_stays_intact_and_a_tag_never_matches_a_different_identity() {
    assert_eq!(directory_display("@Maya", None, false, false).as_deref(), Some("maya"));
    assert!(directory_match("@Maya", "maya", false, false));
    assert!(!directory_match("maya#0123", "maya#0123", false, false));
    assert!(directory_display("maya", Some("0123"), false, false).is_none());
    assert!(directory_display("maya", None, true, false).is_none());
    assert!(directory_display("maya", Some("0123"), true, true).is_none());
    assert_eq!(directory_display("Maya", Some("0123"), true, false).as_deref(), Some("maya#0123"));
    assert_eq!(directory_display("Maya", None, true, true).as_deref(), Some("maya"));
    assert!(directory_match("@Maya#0123", "maya#0123", true, false));
    assert!(!directory_match("maya#0123", "maya#0124", true, false));
    assert!(!directory_match("maya#0123", "maya", true, true));
    assert!(!directory_match("maya", "maya#0123", true, false));
    assert!(!directory_match("maya", "maya", true, false));
    assert!(directory_match("maya", "maya", true, true));
}

#[test]
fn claims_only_request_a_base_and_self_replies_never_construct_a_new_account() {
    assert_eq!(directory_request("@Maya", "claim").unwrap(), r#"{"dir":"tagged","op":"claim","name":"maya"}"#);
    assert_eq!(directory_request("", "mine").unwrap(), r#"{"dir":"tagged","op":"mine","name":""}"#);
    assert_eq!(directory_request("Maya#0123", "lookup").unwrap(), r#"{"dir":"tagged","op":"lookup","name":"maya#0123"}"#);
    for (name, op) in [("maya#0123", "claim"), ("maya", "lookup"), ("maya", "mine"), ("", "lookup"), ("maya", "take")] {
        assert!(directory_request(name, op).is_none());
    }
    let claimed = r#"{"dir":"tagged","op":"claim","ok":true,"name":"maya#0123"}"#;
    let accepted = TaggedReply { name: "maya#0123".into(), id: None, key: None };
    assert_eq!(directory_reply("Maya", "claim", claimed), Some(accepted.clone()));
    assert_eq!(directory_reply("", "mine", &claimed.replace("claim", "mine")), Some(accepted));
    for bad in [
        claimed.replace("tagged", "whois"),
        claimed.replace("claim", "mine"),
        claimed.replace("true", "false"),
        claimed.replace("maya#0123", "maya"),
        claimed.replace("maya", "bob"),
        claimed.replace("maya", "Maya"),
        claimed.replace("maya", "@maya"),
        claimed.replace("0123", "0000"),
        claimed.replace("true", r#"true,"err":"none""#),
        claimed.replace("true", r#"true,"id":"other""#),
        claimed.replace("true", r#"false,"ok":true"#),
    ] {
        assert!(directory_reply("maya", "claim", &bad).is_none(), "{bad}");
    }
}

#[test]
fn an_exact_lookup_requires_the_matching_real_key_and_canonical_handle() {
    let key = public_key(&[5; 32]).unwrap();
    let encoded = base64::encode(&key);
    let id = name_of(&key).unwrap();
    let good = json!({"dir":"tagged","op":"lookup","ok":true,"name":"maya#0123","id":id.as_str(),"key":encoded.as_str()}).to_string();
    let lookup = |answer: &str| directory_reply("@Maya#0123", "lookup", answer);
    assert_eq!(lookup(&good), Some(TaggedReply { name: "maya#0123".into(), id: Some(id.clone()), key: Some(encoded.clone()) }));
    let invalid = [0; 33];
    for bad in [
        good.replace("maya#0123", "maya"),
        good.replace("maya#0123", "maya#0124"),
        good.replace("maya#0123", "bob#0123"),
        good.replace("lookup", "claim"),
        good.replace("true", "false"),
        good.replace(&id, &"0".repeat(32)),
        good.replace(&encoded, "not-a-key"),
        good.replace(&encoded, &base64::encode(&invalid)).replace(&id, &name_of(&invalid).unwrap()),
        good.replace(&encoded, &base64::encode(&public_key(&[6; 32]).unwrap())),
    ] {
        assert!(lookup(&bad).is_none(), "{bad}");
    }
}

#[test]
fn priority_expires_exactly_ninety_days_after_activation_but_never_takes_a_name() {
    let start = 1_800_000_000_000;
    let until = start + 90 * DAY;
    let review = |now, prior, mine, other| collectible_priority(start, now, prior, mine, other);
    assert!(!review(start - 1, true, true, false).eligible);
    assert!(review(start, true, true, false).eligible);
    for now in [start, until - 1] {
        assert_eq!(review(now, false, false, false), CollectiblePriority { eligible: false, until: Some(until) });
        assert!(!review(now, false, true, false).eligible);
        assert!(review(now, true, true, false).eligible);
    }
    assert!(review(until, false, false, false).eligible);
    assert!(review(until + DAY, false, false, false).eligible);
    assert_eq!(review(until - 1, true, false, false), CollectiblePriority { eligible: false, until: Some(until) });
    assert!(review(until, true, false, false).eligible);
    for now in [start, until, until + 365 * DAY] {
        for mine in [false, true] {
            assert!(!review(now, true, mine, true).eligible);
            assert!(!review(now, false, mine, true).eligible);
        }
    }
    assert!(!collectible_priority(0, start, false, false, false).eligible);
    assert!(!collectible_priority(i64::MAX, i64::MAX, false, false, false).eligible);
}
