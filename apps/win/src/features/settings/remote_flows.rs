use crate::ui::tokens::parts::SettingsPage as Page;
use super::super::pages::{AboutInfo, SettingsPage};
use super::super::view::SettingsView;
use crate::boot::args::StartOpts;
use crate::vm::channels::{ChannelHub, FakeChannels, publish};
use crate::vm::remote_model::{AccessRow, GUARD, REVOKE, ROLE, Role, STATUS, access_rows, phones};
use crate::vm::remote_share::{GUEST, INSTALL, PUSH, RELAY};
use gpui::{Entity, TestAppContext, VisualTestContext};
use serde_json::{Value, json};
use std::sync::Arc;

fn status() -> Value {
    json!({ "enabled": true, "listening": true, "running": true, "addresses": ["192.168.1.20"], "port": 4437, "relay": "online", "guardRev": 1, "guestRev": 1,
        "devices": [{ "deviceId": "p1", "name": "Pixel", "platform": "android", "state": "connected", "role": "full", "push": "fcm", "pushOn": true, "pushContent": false },
                    { "deviceId": "m2", "name": "Tab", "platform": "android", "state": "idle", "role": "view", "push": "none" }] })
}

fn fake() -> Arc<FakeChannels> {
    Arc::new(
        FakeChannels::default()
            .with(STATUS, status())
            .with(GUARD, json!({ "ok": true, "state": { "blocked": [{ "key": "9.9.9.9", "source": "relay", "why": "rate", "count": 4, "at": 1, "until": null, "level": 1 }], "trusted": [], "rev": 1,
                "log": [{ "at": 100, "ip": "203.0.113.9", "via": "relay", "dev": "p1", "device": "Pixel", "result": "ok", "why": "session" }] } }))
            .with(RELAY, json!({ "state": "ready", "url": "https://relay.example.dev", "updateAvailable": false, "hasToken": true }))
            .with(PUSH, json!({ "configured": true, "tokens": 1, "projectId": "demo" }))
            .with(GUEST, json!({ "ok": true, "links": [] }))
            .with(INSTALL, json!({ "ok": true, "apk": { "path": "/a/app.apk", "name": "app.apk", "size": 1048576 }, "source": "bundled", "version": "1.0", "running": true }))
            .with(ROLE, json!(true))
            .with(REVOKE, json!(true)),
    )
}

fn open(cx: &mut TestAppContext, fake: Arc<FakeChannels>) -> (Entity<SettingsView>, &mut VisualTestContext) {
    cx.update(|cx| {
        crate::window::main_win::install_globals(&StartOpts { prefs: false, ..Default::default() }, false, cx);
        cx.set_global(ChannelHub(fake));
    });
    let (view, vcx) = cx.add_window_view(|_, cx| SettingsView::new(SettingsPage::Remote, Vec::new(), AboutInfo::default(), cx));
    vcx.run_until_parked();
    (view, vcx)
}

fn args(fake: &FakeChannels, channel: &str) -> Vec<Vec<Value>> {
    fake.calls().into_iter().filter(|(c, _)| c == channel).map(|(_, a)| a).collect()
}

fn phone(view: &Entity<SettingsView>, cx: &mut VisualTestContext, id: &str) -> crate::vm::remote_model::Phone {
    view.read_with(cx, |s, _| phones(s.value(STATUS).expect("status")).into_iter().find(|p| p.id == id).expect("phone"))
}

#[gpui::test]
fn remote_page_loads_every_remote_channel_once(cx: &mut TestAppContext) {
    let f = fake();
    let (_, _cx) = open(cx, f.clone());
    for ch in [STATUS, GUARD, RELAY, PUSH, GUEST, INSTALL] {
        assert_eq!(f.called(ch), 1, "{ch}");
    }
    assert_eq!(args(&f, GUARD), vec![vec![json!({ "op": "get" })]]);
    assert_eq!(args(&f, GUEST), vec![vec![json!({ "op": "list" })]]);
}

#[gpui::test]
fn lowering_a_role_applies_at_once_without_asking(cx: &mut TestAppContext) {
    let f = fake();
    let (view, cx) = open(cx, f.clone());
    let p = phone(&view, cx, "p1");
    view.update_in(cx, |s, window, cx| s.set_phone_role(&p, Role::Chat, window, cx));
    cx.run_until_parked();
    assert!(!cx.has_pending_prompt());
    assert_eq!(args(&f, ROLE), vec![vec![json!({ "deviceId": "p1", "role": "chat" })]]);
    assert_eq!(f.called(STATUS), 2);
}

#[gpui::test]
fn raising_a_role_asks_once_and_cancel_keeps_it(cx: &mut TestAppContext) {
    let f = fake();
    let (view, cx) = open(cx, f.clone());
    let p = phone(&view, cx, "m2");
    view.update_in(cx, |s, window, cx| s.set_phone_role(&p, Role::Full, window, cx));
    cx.run_until_parked();
    assert!(cx.has_pending_prompt());
    assert_eq!(f.called(ROLE), 0);
    cx.simulate_prompt_answer("Cancel");
    cx.run_until_parked();
    assert_eq!(f.called(ROLE), 0);
    view.update_in(cx, |s, window, cx| s.set_phone_role(&p, Role::Full, window, cx));
    cx.run_until_parked();
    cx.simulate_prompt_answer("Raise role");
    cx.run_until_parked();
    assert_eq!(args(&f, ROLE), vec![vec![json!({ "deviceId": "m2", "role": "full" })]]);
}

#[gpui::test]
fn revoke_asks_then_revokes_now_without_grace(cx: &mut TestAppContext) {
    let f = fake();
    let (view, cx) = open(cx, f.clone());
    let p = phone(&view, cx, "p1");
    view.update_in(cx, |s, window, cx| s.revoke_phone(&p, window, cx));
    cx.run_until_parked();
    assert_eq!(f.called(REVOKE), 0);
    cx.simulate_prompt_answer("Revoke");
    cx.run_until_parked();
    assert_eq!(args(&f, REVOKE), vec![vec![json!("p1")]]);
}

#[gpui::test]
fn not_me_from_the_access_log_revokes_and_blocks_after_one_confirm(cx: &mut TestAppContext) {
    let f = fake();
    let (view, cx) = open(cx, f.clone());
    let row: AccessRow = view.read_with(cx, |s, _| access_rows(s.value(GUARD).expect("guard"), 10).remove(0));
    view.update_in(cx, |s, window, cx| s.not_me(&row, window, cx));
    cx.run_until_parked();
    cx.simulate_prompt_answer("Not me");
    cx.run_until_parked();
    assert_eq!(args(&f, GUARD).last().cloned(), Some(vec![json!({ "op": "get" })]));
    assert!(args(&f, GUARD).contains(&vec![json!({ "op": "not-me", "device": "p1", "ip": "203.0.113.9" })]));
}

#[gpui::test]
fn share_link_create_keeps_the_url_once_and_clears_the_pick(cx: &mut TestAppContext) {
    let f = fake();
    let (view, cx) = open(cx, f.clone());
    f.set(GUEST, json!({ "ok": true, "id": "guest-a", "url": "https://relay.example.dev/app/g#code", "exp": 4_000_000_000u64, "links": [{ "id": "guest-a", "panes": ["pty-1"], "exp": 4_000_000_000u64, "created": 1, "used": false, "live": false }] }));
    view.update(cx, |s, _| {
        s.remote.toggle_pane("pty-1");
        s.remote.ttl = 3600;
    });
    view.update_in(cx, |s, window, cx| s.share_create(window, cx));
    cx.run_until_parked();
    cx.simulate_prompt_answer("Create link");
    cx.run_until_parked();
    assert!(args(&f, GUEST).contains(&vec![json!({ "op": "create", "panes": ["pty-1"], "ttl": 3600 })]));
    view.read_with(cx, |s, _| {
        assert_eq!(s.remote.created.as_ref().map(|c| c.url.as_str()), Some("https://relay.example.dev/app/g#code"));
        assert!(s.remote.picked.is_empty());
    });
}

#[gpui::test]
fn relay_token_with_one_account_deploys_it(cx: &mut TestAppContext) {
    let f = fake();
    f.set(RELAY, json!({ "state": "none", "updateAvailable": false, "hasToken": false }));
    f.set("ccm:remote-relay-clipboard", json!({ "ok": true, "accounts": [{ "id": "a1", "name": "Main" }] }));
    f.set("ccm:remote-relay-deploy", json!({ "ok": true, "url": "https://relay.example.dev" }));
    let (view, cx) = open(cx, f.clone());
    view.update_in(cx, |s, window, cx| s.relay_on(true, window, cx));
    cx.run_until_parked();
    assert_eq!(f.called("ccm:remote-relay-clipboard"), 0);
    cx.simulate_prompt_answer("Turn on");
    cx.run_until_parked();
    assert_eq!(args(&f, "ccm:remote-relay-deploy"), vec![vec![json!("a1")]]);
    view.read_with(cx, |s, _| assert!(s.remote.accounts.is_empty()));
}

#[gpui::test]
fn remote_changed_refetches_on_rev_change_and_ignores_other_payloads(cx: &mut TestAppContext) {
    let f = fake();
    let (_view, cx) = open(cx, f.clone());
    let base = f.called(GUARD);
    cx.update(|_, cx| publish("ccm:remote-changed", json!({ "paired": true }), cx));
    cx.run_until_parked();
    assert_eq!(f.called(GUARD), base);
    let mut s = status();
    s["guardRev"] = json!(1);
    cx.update(|_, cx| publish("ccm:remote-changed", s.clone(), cx));
    cx.run_until_parked();
    let after_first = f.called(GUARD);
    cx.update(|_, cx| publish("ccm:remote-changed", s.clone(), cx));
    cx.run_until_parked();
    assert_eq!(f.called(GUARD), after_first);
    s["guardRev"] = json!(2);
    cx.update(|_, cx| publish("ccm:remote-changed", s, cx));
    cx.run_until_parked();
    assert_eq!(f.called(GUARD), after_first + 1);
}

#[gpui::test]
fn apk_link_starts_and_stops(cx: &mut TestAppContext) {
    let f = fake();
    let (view, cx) = open(cx, f.clone());
    f.set(INSTALL, json!({ "ok": true, "path": "/apk/t", "page": "/i/t", "exp": 4_000_000_000u64, "port": 4437, "addresses": ["192.168.1.20"] }));
    view.update(cx, |s, cx| s.apk_start(cx));
    cx.run_until_parked();
    view.read_with(cx, |s, _| assert_eq!(s.remote.install.as_ref().map(|i| i.0.clone()), Some(vec!["http://192.168.1.20:4437/i/t".to_owned()])));
    view.update(cx, |s, cx| s.apk_stop(cx));
    cx.run_until_parked();
    view.read_with(cx, |s, _| assert!(s.remote.install.is_none()));
    assert_eq!(args(&f, INSTALL).last().cloned(), Some(vec![json!({ "op": "stop" })]));
}

#[test]
fn remote_sources_never_log() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    for f in ["src/features/settings/remote_act.rs", "src/features/settings/remote_phones.rs", "src/features/settings/remote_log.rs", "src/features/settings/remote_relay.rs", "src/features/settings/remote_share.rs", "src/features/settings/pair_qr.rs", "src/vm/remote_model.rs", "src/vm/remote_share.rs"] {
        let text = std::fs::read_to_string(dir.join(f)).expect("source");
        for bad in ["log::", "tracing::", "println!", "eprintln!", "dbg!"] {
            assert!(!text.contains(bad), "{f} uses {bad}");
        }
    }
}

#[gpui::test]
fn a_stale_status_reply_never_brings_back_a_revoked_phone(cx: &mut TestAppContext) {
    let f = fake();
    let (view, cx) = open(cx, f.clone());
    view.update(cx, |s, cx| s.fetch(STATUS, Vec::new(), cx));
    let mut gone = status();
    gone["devices"] = json!([{ "deviceId": "m2", "name": "Tab", "state": "idle", "role": "view" }]);
    cx.update(|_, cx| publish("ccm:remote-changed", gone, cx));
    cx.run_until_parked();
    view.read_with(cx, |s, _| assert_eq!(phones(s.value(STATUS).expect("status")).iter().map(|p| p.id.as_str()).collect::<Vec<_>>(), ["m2"]));
}

#[gpui::test]
fn the_new_link_url_is_dropped_once_used_on_revoke_all_and_on_leaving_the_page(cx: &mut TestAppContext) {
    let f = fake();
    let (view, cx) = open(cx, f.clone());
    let link = |used: bool| json!({ "ok": true, "links": [{ "id": "guest-a", "panes": ["pty-1"], "exp": 4_000_000_000u64, "created": 1, "used": used, "live": used }] });
    let created = || Some(crate::vm::remote_share::Created { id: "guest-a".into(), url: "https://r/app/g#c".into(), exp: 4_000_000_000 });
    view.update(cx, |s, _| s.remote.created = created());
    f.set(GUEST, link(false));
    view.update(cx, |s, cx| s.fetch(GUEST, vec![json!({ "op": "list" })], cx));
    cx.run_until_parked();
    view.read_with(cx, |s, _| assert!(s.remote.created.is_some()));
    f.set(GUEST, link(true));
    view.update(cx, |s, cx| s.fetch(GUEST, vec![json!({ "op": "list" })], cx));
    cx.run_until_parked();
    view.read_with(cx, |s, _| assert!(s.remote.created.is_none()));
    f.set("ccm:remote-revoke-all", json!(true));
    f.set(GUEST, link(false));
    view.update(cx, |s, _| s.remote.created = created());
    view.update_in(cx, |s, window, cx| s.revoke_all(window, cx));
    cx.run_until_parked();
    cx.simulate_prompt_answer("Revoke all");
    cx.run_until_parked();
    view.read_with(cx, |s, _| assert!(s.remote.created.is_none()));
    view.update(cx, |s, _| s.remote.created = created());
    view.update(cx, |s, cx| s.set_page(SettingsPage::General, cx));
    view.read_with(cx, |s, _| assert!(s.remote.created.is_none()));
}

#[gpui::test]
fn switching_page_or_searching_starts_at_the_top(cx: &mut TestAppContext) {
    let (view, cx) = open(cx, fake());
    cx.simulate_resize(gpui::size(Page::COLUMN * 1.4, Page::CRUMB_H * 5.0));
    cx.run_until_parked();
    let scrolled = |cx: &mut VisualTestContext| {
        view.update(cx, |s, cx| {
            s.scroll.set_offset(gpui::point(gpui::Pixels::ZERO, -Page::CRUMB_H));
            cx.notify();
        });
        cx.run_until_parked();
        assert_eq!(view.read_with(cx, |s, _| s.scroll.offset().y), -Page::CRUMB_H);
    };
    let top = |cx: &mut VisualTestContext| {
        cx.run_until_parked();
        assert_eq!(view.read_with(cx, |s, _| s.scroll.offset().y), gpui::Pixels::ZERO);
    };
    scrolled(cx);
    view.update(cx, |s, cx| s.set_page(SettingsPage::Workspace, cx));
    top(cx);
    scrolled(cx);
    view.update(cx, |s, cx| s.set_page(SettingsPage::Workspace, cx));
    cx.run_until_parked();
    assert_eq!(view.read_with(cx, |s, _| s.scroll.offset().y), -Page::CRUMB_H);
    view.update(cx, |s, cx| s.set_query("a", cx));
    top(cx);
}

#[gpui::test]
fn a_paired_phone_name_gets_the_free_width_of_its_row(cx: &mut TestAppContext) {
    let (_view, cx) = open(cx, fake());
    cx.simulate_resize(gpui::size(Page::COLUMN * 1.7, Page::COLUMN * 8.0));
    cx.run_until_parked();
    let name = cx.debug_bounds("w10-phone-name-0").expect("name cell");
    assert!(name.size.width >= Page::PHONE_NAME_MIN, "{:?}", name.size.width);
}

#[gpui::test]
fn a_long_access_log_starts_short_and_opens_on_click(cx: &mut TestAppContext) {
    let log: Vec<Value> = (0..12).map(|i| json!({ "at": 100 + i * 100_000, "ip": format!("203.0.113.{i}"), "via": "relay", "dev": format!("d{i}"), "device": format!("Phone {i}"), "result": "ok", "why": "session" })).collect();
    let f = fake();
    f.set(GUARD, json!({ "ok": true, "state": { "blocked": [], "trusted": [], "rev": 1, "log": log } }));
    let (view, cx) = open(cx, f);
    cx.simulate_resize(gpui::size(Page::COLUMN * 1.7, Page::COLUMN * 8.0));
    view.update(cx, |s, cx| s.set_tab("security", cx));
    cx.run_until_parked();
    assert!(cx.debug_bounds("w10-log-4").is_some());
    assert!(cx.debug_bounds("w10-log-5").is_none());
    let at = cx.debug_bounds("w10-log-all").expect("toggle").center();
    cx.simulate_click(at, gpui::Modifiers::none());
    cx.run_until_parked();
    assert!(cx.debug_bounds("w10-log-11").is_some());
}
