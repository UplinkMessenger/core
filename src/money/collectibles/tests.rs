use super::*;

#[test]
fn uses_free_name_spelling_and_blocks_protected_names_before_a_request() {
    let alice = collectible_name("  @@AlIce.0_ ").unwrap();
    assert_eq!(alice.name, "alice.0_");
    assert_eq!(alice.key, name_key("alice.0_"));
    assert!(!alice.protected);
    for invalid in ["ab", ".bob", "bob..smith", "ann@example.org", "аlice", "bob!", "123456789012345678901"] {
        assert!(collectible_name(invalid).is_none(), "{invalid}");
        assert_eq!(collectible_status(invalid, "lookup", "", 0).status, "invalid");
    }
    for reserved in PROTECTED {
        let name = format!("@{}", reserved.to_uppercase());
        assert!(collectible_request(&name, "reserve").is_none());
        assert_eq!(collectible_status(&name, "lookup", "", 0).status, "protected");
    }
    assert_eq!(collectible_request("@Alice", "reserve").unwrap(), r#"{"dir":"collectible","op":"reserve","name":"alice"}"#);
    assert!(collectible_request("alice", "claim").is_none());
}

#[test]
fn holds_are_tied_to_the_reply_and_expire_without_implying_availability() {
    let held = r#"{"dir":"collectible","op":"reserve","ok":true,"name":"alice","status":"held","expires":1100}"#;
    assert_eq!(collectible_status("ALICE", "reserve", held, 1099), status("alice".into(), "held", Some(1100)));
    assert_eq!(collectible_status("alice", "reserve", held, 1100), status("alice".into(), "expired", None));
    for bad in [
        String::new(),
        held.replace("alice", "bobby"),
        held.replace("reserve", "lookup"),
        held.replace("1100", "1e20"),
        held.replace("collectible", "claim"),
        held.replace("held", "available"),
    ] {
        assert_eq!(collectible_status("alice", "reserve", &bad, 1000).status, "down");
    }
    for state in ["owned", "available", "taken", "busy", "protected"] {
        let said = json!({"dir":"collectible","op":"lookup","ok":true,"name":"alice","status":state}).to_string();
        let got = collectible_status("alice", "lookup", &said, 1000);
        assert_eq!(got.status, state);
        assert_eq!(got.can_reserve, matches!(state, "owned" | "available"));
        assert_eq!(got.expires, None);
    }
    for error in ["conflict", "unavailable", "limit", "invalid", "disabled", "down"] {
        let said = json!({"dir":"collectible","op":"cancel","ok":false,"name":"alice","err":error}).to_string();
        let got = collectible_status("alice", "cancel", &said, 1000);
        assert_eq!(got.status, error);
        assert!(!got.can_reserve);
    }
}

#[test]
fn no_rounding_currency_guessing_or_truncation() {
    assert_eq!(collectible_price("USDC", "0.000001").unwrap().units, "1");
    assert_eq!(collectible_price("MON", "9007199254740993.000000000000000001").unwrap().units, "9007199254740993000000000000000001");
    assert_eq!(collectible_price("MON", "1.0100").unwrap().display, "1.01");
    assert!(collectible_price("SDUST", "1").is_none());
    for bad in ["-1", "0", "0.0000001", "1e6", "inf", "1,000.2"] {
        assert!(collectible_price("USDC", bad).is_none());
    }
    assert!(collectible_price("USD", "1").is_none());
}

#[test]
fn priority_cannot_be_reported_as_an_available_name_or_returned_for_the_wrong_operation() {
    let lookup = r#"{"dir":"collectible","op":"lookup","ok":true,"name":"maya","status":"priority"}"#;
    let reserve = r#"{"dir":"collectible","op":"reserve","ok":false,"name":"maya","err":"priority"}"#;
    for (op, answer) in [("lookup", lookup), ("reserve", reserve)] {
        let result = collectible_status("maya", op, answer, 100);
        assert_eq!(result.status, "priority");
        assert!(!result.can_reserve);
        assert_eq!(result.expires, None);
    }
    assert_eq!(collectible_status("maya", "cancel", &lookup.replace("lookup", "cancel"), 100).status, "down");
    assert_eq!(collectible_status("maya", "lookup", &reserve.replace("reserve", "lookup"), 100).status, "down");
}

#[test]
fn pasted_names_are_distinct_valid_and_never_silently_truncated() {
    let set = collectible_batch("@Alice, BOB\nalice; @matt bad!").unwrap();
    assert_eq!(set.names, ["alice", "bob"]);
    assert_eq!(set.rejected, ["@matt", "bad!"]);
    assert_eq!(set.duplicates, 1);
    assert_eq!(set.total.units, "2000000000000000000");
    assert!(collectible_batch(&(0..33).map(|i| format!("user{i} ")).collect::<String>()).is_none());
    assert!(collectible_batch(&"a".repeat(4097)).is_none());
}

#[test]
fn registration_arguments_are_atomic_and_bounded_before_deduplication() {
    let plan = collectible_registration(vec!["@Maya".into(), "maya".into(), "luna".into()]).unwrap();
    assert_eq!(plan.names, ["maya", "luna"]);
    assert_eq!(plan.duplicates, 1);
    assert_eq!(plan.total.units, "2000000000000000000");
    for bad in ["", "luna,alice", "luna alice", "luna\nalice", "luna#1234", "admin", "@matt"] {
        assert!(collectible_registration(vec!["maya".into(), bad.into()]).is_none());
    }
    assert!(collectible_registration(vec![]).is_none());
    assert!(collectible_registration(vec!["maya".into(); 33]).is_none());
}
