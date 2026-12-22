use super::*;

#[test]
fn relay_state_maps_to_status_and_flags() {
    let off = Relay::parse(&json!({ "state": "none", "updateAvailable": false, "hasToken": false }));
    assert!(!off.on() && !off.busy());
    assert_eq!((off.status(), off.key()), (Status::Idle, "remote.relay.state.none"));
    let on = Relay::parse(&json!({ "state": "ready", "url": "https://r.example.dev", "account": "acc", "updateAvailable": true }));
    assert!(on.on() && on.update);
    assert_eq!(on.url.as_deref(), Some("https://r.example.dev"));
    assert_eq!(Relay::parse(&json!({ "state": "deploying" })).status(), Status::Working);
    assert_eq!(Relay::parse(&json!({ "state": "error", "error": "offline" })).error.as_deref(), Some("offline"));
    assert_eq!(Relay::parse(&Value::Null).state, "none");
}

#[test]
fn accounts_and_push_parse() {
    let a = accounts(&json!({ "ok": true, "accounts": [{ "id": "a1", "name": "Main" }, { "name": "no id" }] }));
    assert_eq!(a, vec![Account { id: "a1".into(), name: "Main".into() }]);
    let p = Push::parse(&json!({ "configured": true, "tokens": 2, "projectId": "demo" }));
    assert_eq!((p.configured, p.tokens, p.project.as_deref(), p.error), (true, 2, Some("demo"), None));
    assert_eq!(push_device_args("p1", false), vec![json!({ "deviceId": "p1", "on": false })]);
    assert_eq!(push_content_args("p1", true), vec![json!({ "deviceId": "p1", "content": true })]);
    assert_eq!(push_test_args("p1"), vec![json!({ "deviceId": "p1" })]);
}

#[test]
fn guest_link_state_and_create_limits() {
    let v = json!({ "ok": true, "links": [
        { "id": "guest-a", "panes": ["k1"], "exp": 100, "created": 1, "used": false, "live": false },
        { "id": "guest-b", "panes": ["k1", "k2"], "exp": 100, "created": 1, "used": true, "live": true },
        { "id": "guest-c", "panes": [], "exp": 100, "created": 1, "used": true, "live": false }
    ] });
    let l = guest_links(&v);
    assert_eq!(l.iter().map(|x| x.state(50)).collect::<Vec<_>>(), [LinkState::Waiting, LinkState::Open, LinkState::Used]);
    assert_eq!(l[0].state(100), LinkState::Expired);
    assert_eq!(l[1].panes, 2);
    let keys = vec!["k1".to_owned()];
    assert_eq!(guest_create(&keys, 1800), Some(vec![json!({ "op": "create", "panes": ["k1"], "ttl": 1800 })]));
    assert_eq!(guest_create(&keys, 60), None);
    assert_eq!(guest_create(&keys, 86_401), None);
    assert_eq!(guest_create(&[], 3600), None);
    let many: Vec<String> = (0..17).map(|i| format!("k{i}")).collect();
    assert_eq!(guest_create(&many, 3600), None);
    assert!(TTL_PRESETS.iter().all(|t| guest_create(&keys, *t).is_some()));
    assert_eq!(ttl_key(1800), ("remote.share.ttl.min", 30));
    assert_eq!(ttl_key(86_400), ("remote.share.ttl.hour", 24));
    assert_eq!(guest_revoke("guest-a"), vec![json!({ "op": "revoke", "id": "guest-a" })]);
}

#[test]
fn share_panes_keep_only_agent_terminals() {
    let s = json!({ "tabs": [{ "panes": [
        { "key": "pty-1", "agent": "claude", "title": "app" },
        { "key": "pty-2", "agent": "", "preset": "shell", "title": "sh" },
        { "key": "pty-3", "agent": "other-agent" },
        { "key": "f", "kind": "file", "preset": "claude" },
        { "agent": "codex" }
    ] }] });
    let p = share_panes(&s);
    assert_eq!(p.iter().map(|x| (x.key.as_str(), x.agent.as_str())).collect::<Vec<_>>(), [("pty-1", "claude"), ("pty-2", "shell")]);
}

#[test]
fn picked_panes_toggle_cap_and_prune() {
    let mut ui = RemoteUi::default();
    assert_eq!(ui.ttl(), 1800);
    for i in 0..20 {
        ui.toggle_pane(&format!("k{i}"));
    }
    assert_eq!(ui.picked.len(), PANES_MAX);
    ui.toggle_pane("k0");
    assert!(!ui.picked.contains(&"k0".to_owned()));
    ui.keep_known(&[SharePane { key: "k1".into(), agent: "claude".into(), title: String::new() }]);
    assert_eq!(ui.picked, ["k1"]);
}

#[test]
fn install_state_and_links() {
    let a = Apk::parse(&json!({ "ok": true, "apk": { "path": "/x/a.apk", "name": "a.apk", "size": 2_097_152 }, "source": "bundled", "version": "1.2", "running": true }));
    assert_eq!((a.name.as_deref(), a.source.as_deref(), a.running, a.missing), (Some("a.apk"), Some("bundled"), true, false));
    assert_eq!(megabytes(a.size), "2.0 MB");
    assert_eq!(Apk::parse(&json!({ "ok": true, "apk": null })).name, None);
    let links = install_links(&json!({ "ok": true, "page": "/i/tok", "port": 4437, "addresses": ["192.168.1.2", "fe80::1"] }));
    assert_eq!(links, ["http://192.168.1.2:4437/i/tok", "http://[fe80::1]:4437/i/tok"]);
    assert!(install_links(&json!({ "ok": false, "error": "off" })).is_empty());
    assert_eq!(install_op("start"), vec![json!({ "op": "start" })]);
}

#[test]
fn created_link_is_dropped_once_gone_used_or_expired() {
    let c = created_of(&json!({ "ok": true, "id": "guest-a", "url": "https://r/app/g#c", "exp": 100 })).expect("created");
    let link = |used: bool, live: bool| GuestLink { id: "guest-a".into(), panes: 1, exp: 100, used, live };
    let mut ui = RemoteUi { created: Some(c.clone()), ..Default::default() };
    ui.prune_created(&[link(false, false)], 50);
    assert_eq!(ui.created.as_ref(), Some(&c));
    ui.prune_created(&[link(true, true)], 50);
    assert!(ui.created.is_none());
    for (links, now) in [(vec![], 50), (vec![link(false, false)], 100)] {
        let mut ui = RemoteUi { created: Some(c.clone()), ..Default::default() };
        ui.prune_created(&links, now);
        assert!(ui.created.is_none());
    }
    assert!(created_of(&json!({ "ok": false, "error": "rate" })).is_none());
}

#[test]
fn set_panes_prunes_picks_of_gone_panes() {
    let mut ui = RemoteUi::default();
    ui.toggle_pane("a");
    ui.toggle_pane("b");
    ui.set_panes(vec![SharePane { key: "b".into(), agent: "claude".into(), title: String::new() }]);
    assert_eq!(ui.picked, ["b"]);
    assert_eq!(ui.panes.len(), 1);
}
