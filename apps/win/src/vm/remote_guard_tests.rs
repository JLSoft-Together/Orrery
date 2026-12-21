use super::*;
use serde_json::json;

#[test]
fn cidr_normalizes_and_rejects_bad_input() {
    assert_eq!(cidr(" 10.1.2.3/8 "), Ok("10.0.0.0/8".to_owned()));
    assert_eq!(cidr("192.168.1.9"), Ok("192.168.1.9".to_owned()));
    assert_eq!(cidr("192.168.1.9/32"), Ok("192.168.1.9".to_owned()));
    assert_eq!(cidr("fd00::1/16"), Ok("fd00::/16".to_owned()));
    assert_eq!(cidr("::ffff:10.0.0.1"), Ok("10.0.0.1".to_owned()));
    assert_eq!(cidr(""), Err(CidrError::Empty));
    assert_eq!(cidr("10.0.0.0/7"), Err(CidrError::TooWide));
    assert_eq!(cidr("0.0.0.0/0"), Err(CidrError::TooWide));
    assert_eq!(cidr("fd00::/8"), Err(CidrError::TooWide));
    assert_eq!(cidr("10.0.0.0/33"), Err(CidrError::Invalid));
    assert_eq!(cidr("10.0.0.0/"), Err(CidrError::Invalid));
    assert_eq!(cidr("10.0.0.0/+8"), Err(CidrError::Invalid));
    assert_eq!(cidr("host.example"), Err(CidrError::Invalid));
    assert_eq!(cidr("10.0.0.256"), Err(CidrError::Invalid));
}

#[test]
fn trust_list_add_and_remove() {
    let cur = trusted(&json!({ "ok": true, "state": { "trusted": ["10.0.0.0/8"] } }));
    assert_eq!(cur, vec!["10.0.0.0/8".to_owned()]);
    assert_eq!(trust_add(&cur, "192.168.7.9/16"), Ok(("192.168.0.0/16".to_owned(), vec![json!({ "op": "trust-add", "cidr": "192.168.0.0/16" })])));
    assert_eq!(trust_add(&cur, "10.9.9.9/8"), Err(CidrError::Duplicate));
    assert_eq!(trust_add(&cur, "bad"), Err(CidrError::Invalid));
    let full: Vec<String> = (0..RULES_MAX).map(|i| format!("10.{i}.0.0/16")).collect();
    assert_eq!(trust_add(&full, "192.168.0.0/16"), Err(CidrError::Full));
    assert_eq!(trust_remove("10.0.0.0/8"), vec![json!({ "op": "trust-remove", "cidr": "10.0.0.0/8" })]);
}

#[test]
fn block_args_carry_ttl_or_null() {
    let (c, a) = block_args("203.0.113.7/24", Some(3600)).expect("ok");
    assert_eq!(c, "203.0.113.0/24");
    assert_eq!(a, vec![json!({ "op": "block", "cidr": "203.0.113.0/24", "ttl": 3600 })]);
    let (_, a) = block_args("203.0.113.7", None).expect("ok");
    assert_eq!(a, vec![json!({ "op": "block", "cidr": "203.0.113.7", "ttl": null })]);
    assert_eq!(block_args("1.0.0.0/4", None).err(), Some(CidrError::TooWide));
    assert_eq!(ttl_key(None), "remote.block.ttl.forever");
    for ttl in BLOCK_TTLS.into_iter().flatten() {
        assert!((60..=365 * 86_400).contains(&ttl));
    }
}

#[test]
fn alias_strips_control_chars_and_caps_length() {
    assert_eq!(alias("  My\u{7}Phone \n"), "MyPhone");
    assert_eq!(alias(&"x".repeat(80)).chars().count(), ALIAS_MAX);
    assert_eq!(rename_args("p1", " Pixel "), vec![json!({ "deviceId": "p1", "name": "Pixel" })]);
    assert_eq!(rename_args("p1", "   "), vec![json!({ "deviceId": "p1", "name": "" })]);
}

#[test]
fn check_reply_maps_each_link() {
    let c = parse_check(&json!({ "lan": { "ok": true, "ms": 12 }, "relay": { "state": "off" }, "push": { "ok": true } })).expect("check");
    assert_eq!((c.lan.status, c.lan.ms), (Status::Done, Some(12)));
    assert_eq!(c.relay.key, "remote.check.off");
    assert_eq!(c.push.key, "remote.check.sent");
    let c = parse_check(&json!({ "lan": { "ok": true }, "relay": { "state": "online" }, "push": { "ok": false, "error": "rate" } })).expect("check");
    assert_eq!(c.lan.key, "remote.check.noReply");
    assert_eq!(c.relay.status, Status::Error);
    assert_eq!(c.push.key, "remote.check.rate");
    let c = parse_check(&json!({ "lan": { "ok": false }, "relay": { "state": "weird" }, "push": { "ok": false, "error": "fcm_401" } })).expect("check");
    assert_eq!(c.lan.key, "remote.check.notLinked");
    assert_eq!(c.relay.key, "remote.check.error");
    assert_eq!(c.push.code.as_deref(), Some("fcm_401"));
    assert_eq!(parse_check(&Value::Null), None);
}

#[test]
fn push_files_are_read_capped_and_json_checked() {
    let dir = std::env::temp_dir().join(format!("orrery-push-{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("dir");
    let gs = dir.join("google-services.json");
    let sa = dir.join("sa.json");
    let big = dir.join("big.json");
    let bad = dir.join("bad.json");
    std::fs::write(&gs, r#"{"project_info":{}}"#).expect("w");
    std::fs::write(&sa, r#"{"type":"service_account"}"#).expect("w");
    std::fs::write(&big, vec![b' '; (PUSH_FILE_MAX + 1) as usize]).expect("w");
    std::fs::write(&bad, "[1]").expect("w");
    let args = push_files(&gs, &sa).expect("args");
    assert_eq!(args, vec![json!({ "googleServices": r#"{"project_info":{}}"#, "serviceAccount": r#"{"type":"service_account"}"# })]);
    assert_eq!(push_files(&gs, &big), Err(PushFileError::TooBig));
    assert_eq!(push_files(&bad, &sa), Err(PushFileError::NotJson));
    assert_eq!(push_files(&dir.join("none.json"), &sa), Err(PushFileError::Missing));
    assert_eq!(push_files(&dir, &sa), Err(PushFileError::Missing));
    let _ = std::fs::remove_dir_all(&dir);
}
