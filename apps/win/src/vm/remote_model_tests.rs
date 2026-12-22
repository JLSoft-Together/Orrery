use super::*;

#[test]
fn role_raise_and_lower_are_ordered_view_chat_full() {
    assert_eq!(role_change(Role::View, Role::Full), RoleChange::Raise);
    assert_eq!(role_change(Role::Chat, Role::Full), RoleChange::Raise);
    assert_eq!(role_change(Role::Full, Role::View), RoleChange::Lower);
    assert_eq!(role_change(Role::Full, Role::Chat), RoleChange::Lower);
    assert_eq!(role_change(Role::Chat, Role::Chat), RoleChange::Same);
    assert_eq!(Role::parse("bogus"), Role::View);
    assert_eq!(Role::parse("full"), Role::Full);
    assert_eq!(role_args("p1", Role::View), vec![json!({ "deviceId": "p1", "role": "view" })]);
}

#[test]
fn phones_read_role_push_and_alias() {
    let v = json!({ "devices": [
        { "deviceId": "p1", "name": "Pixel", "alias": "Mine", "state": "connected", "role": "chat", "push": "fcm", "pushOn": false, "pushContent": false },
        { "deviceId": "m2", "name": "Mac", "state": "idle" },
        { "name": "no id" }
    ] });
    let list = phones(&v);
    assert_eq!(list.len(), 2);
    assert_eq!((list[0].name.as_str(), list[0].role, list[0].connected), ("Mine", Role::Chat, true));
    assert!(list[0].has_push() && !list[0].push_on && !list[0].push_content);
    assert_eq!((list[1].role, list[1].push_on, list[1].push_content, list[1].has_push()), (Role::Full, true, true, false));
}

#[test]
fn access_log_sorted_newest_first_and_capped() {
    let v = json!({ "ok": true, "state": { "log": [
        { "at": 10, "ip": "1.2.3.4", "via": "relay", "result": "fail", "why": "noise" },
        { "at": 30, "ip": "10.0.0.2", "via": "lan", "dev": "p1", "device": "Pixel", "result": "ok", "why": "session", "n": 3 },
        { "at": 20, "ip": "5.6.7.8", "via": "relay", "result": "denied", "why": "role", "dev": "p2" },
        { "ip": "no time" }
    ], "blocked": [] } });
    let rows = access_rows(&v, 2);
    assert_eq!(rows.len(), 2);
    assert_eq!((rows[0].at, rows[0].who(), rows[0].n, rows[0].result), (30, "Pixel", 3, AccessResult::Ok));
    assert_eq!((rows[1].who(), rows[1].result.status()), ("p2", Status::Waiting));
    assert_eq!(AccessResult::parse("blocked").status(), Status::Error);
}

#[test]
fn not_me_targets_device_and_ip() {
    let row = AccessRow { at: 1, ip: "1.2.3.4".into(), via: "relay".into(), country: None, device: None, dev: Some("p1".into()), result: AccessResult::Ok, why: String::new(), n: 1 };
    assert_eq!(row.not_me_args(), Some(vec![json!({ "op": "not-me", "device": "p1", "ip": "1.2.3.4" })]));
    let empty = AccessRow { ip: String::new(), dev: None, ..row };
    assert_eq!(empty.not_me_args(), None);
}

#[test]
fn blocks_parse_and_unblock_args() {
    let v = json!({ "state": { "blocked": [{ "key": "1.2.3.4", "source": "relay", "why": "rate", "count": 5, "at": 1, "until": null, "level": 1 }, { "key": "" }] } });
    let b = blocks(&v);
    assert_eq!(b.len(), 1);
    assert_eq!((b[0].key.as_str(), b[0].count, b[0].until), ("1.2.3.4", 5, None));
    assert_eq!(unblock_args("1.2.3.4"), vec![json!({ "op": "unblock", "key": "1.2.3.4" })]);
    assert_eq!(guard_get(), vec![json!({ "op": "get" })]);
}

#[test]
fn age_buckets() {
    assert_eq!(age(100, 90), ("remote.ago.now", 0));
    assert_eq!(age(1000, 100), ("remote.ago.min", 15));
    assert_eq!(age(10_000, 0), ("remote.ago.hour", 2));
    assert_eq!(age(200_000, 0), ("remote.ago.day", 2));
    assert_eq!(age(0, 50), ("remote.ago.now", 0));
}

#[test]
fn why_and_via_map_to_catalog_keys_and_unknown_is_other() {
    assert_eq!(why_key("rate"), "remote.why.rate");
    assert_eq!(why_key("weird"), "remote.why.other");
    assert_eq!(via_key("relay"), "remote.via.relay");
    assert_eq!(via_key("x"), "remote.via.other");
    let en = include_str!("../../i18n/w10/en.json");
    let vi = include_str!("../../i18n/w10/vi.json");
    let keys = WHYS.iter().map(|w| why_key(w)).chain(VIAS.iter().map(|v| via_key(v))).chain(["remote.why.other".to_owned(), "remote.via.other".to_owned()]);
    for k in keys {
        let q = format!("\"{k}\":");
        assert!(en.contains(&q) && vi.contains(&q), "{k}");
    }
}

#[test]
fn reply_seq_keeps_only_the_latest_request() {
    let mut s = ReplySeq::default();
    let a = s.issue(STATUS);
    let b = s.issue(STATUS);
    assert!(!s.fresh(STATUS, a));
    assert!(s.fresh(STATUS, b));
    s.issue(STATUS);
    assert!(!s.fresh(STATUS, b));
    assert!(!s.fresh(GUARD, 1));
}

#[test]
fn the_desktop_switch_follows_the_phone_and_two_phones_with_one_name_stay_apart() {
    let list = phones(&json!({ "devices": [
        { "deviceId": "dev-aaaa1111", "name": "Pixel", "model": "Pixel 8", "pushContent": false, "pushContentPhone": false, "pushContentBlocked": false, "pushContentReady": true },
        { "deviceId": "dev-bbbb2222", "name": "Pixel", "model": "Pixel 8", "pushContent": false, "pushContentPhone": true, "pushContentBlocked": true, "pushContentReady": true },
        { "deviceId": "dev-cccc3333", "name": "Pixel", "pushContent": true, "pushContentPhone": true, "pushContentBlocked": false, "pushContentReady": false }
    ] }));
    let seen: Vec<_> = list.iter().map(|p| (p.content_shown(), p.content_switchable(), p.content_note())).collect();
    assert_eq!(seen, [(false, false, "remote.push.includePhoneOff"), (false, true, "remote.push.includeHint"), (true, false, "remote.push.includeOld")]);
    assert_eq!(list.iter().map(Phone::confirm_name).collect::<Vec<_>>(), ["Pixel (Pixel 8, 1111)", "Pixel (Pixel 8, 2222)", "Pixel (3333)"]);
}
