use super::super::view::ExtensionsView;
use crate::boot::args::StartOpts;
use crate::vm::channels::{ChannelHub, FakeChannels};
use crate::vm::extensions::PluginView;
use crate::vm::setup_plugins::{CATALOG, INSTALL, LOGIN, REMOVE};
use gpui::{Entity, TestAppContext, VisualTestContext};
use serde_json::{Value, json};
use std::sync::Arc;

fn fake(install: Value) -> Arc<FakeChannels> {
    Arc::new(
        FakeChannels::default()
            .with("ccm:hooks-list", json!({ "ok": true, "rows": [], "files": [] }))
            .with("ccm:ext-status", json!({ "cli": true, "prereqs": {}, "plugins": [{ "id": "frontend-design@claude-plugins-official", "scope": "user", "enabled": true }], "marketplaces": [], "skills": {} }))
            .with("ccm:ext-mcp", json!({ "servers": [{ "name": "linear", "state": "needs-auth", "scopes": ["user"] }] }))
            .with(INSTALL, install)
            .with(REMOVE, json!({ "ok": true }))
            .with(LOGIN, json!({ "ok": true })),
    )
}

fn open(cx: &mut TestAppContext, fake: Arc<FakeChannels>) -> (Entity<ExtensionsView>, &mut VisualTestContext) {
    cx.update(|cx| {
        crate::window::main_win::install_globals(&StartOpts { prefs: false, ..Default::default() }, false, cx);
        cx.set_global(ChannelHub(fake));
    });
    let (v, vcx) = cx.add_window_view(|_, cx| ExtensionsView::new(cx));
    vcx.run_until_parked();
    (v, vcx)
}

fn args(fake: &FakeChannels, channel: &str) -> Vec<Vec<Value>> {
    fake.calls().into_iter().filter(|(c, _)| c == channel).map(|(_, a)| a).collect()
}

#[gpui::test]
fn install_leaves_the_confirm_to_core_and_reloads(cx: &mut TestAppContext) {
    let f = fake(json!({ "ok": true }));
    let (view, cx) = open(cx, f.clone());
    view.update(cx, |v, cx| v.install_plugin(CATALOG[1], cx));
    cx.run_until_parked();
    assert!(!cx.has_pending_prompt());
    assert_eq!(args(&f, INSTALL), vec![vec![json!({ "id": "ui-ux-pro-max", "values": {}, "scope": "user" })]]);
    assert_eq!(f.called("ccm:ext-status"), 2);
}

#[gpui::test]
fn install_cancelled_in_core_stays_silent(cx: &mut TestAppContext) {
    let f = fake(json!({ "ok": false, "error": "cancelled" }));
    let (view, cx) = open(cx, f.clone());
    view.update(cx, |v, cx| v.install_plugin(CATALOG[0], cx));
    cx.run_until_parked();
    assert_eq!(view.read_with(cx, |v, _| v.failure().map(str::to_owned)), None);
    assert_eq!(f.called("ccm:ext-status"), 1);
}

#[gpui::test]
fn install_failure_shows_a_known_key(cx: &mut TestAppContext) {
    let f = fake(json!({ "ok": false, "error": "noCli" }));
    let (view, cx) = open(cx, f.clone());
    view.update(cx, |v, cx| v.install_plugin(CATALOG[0], cx));
    cx.run_until_parked();
    let want = crate::vm::extensions::ExtError("noCli".into()).key();
    assert_eq!(view.read_with(cx, |v, _| v.failure().map(str::to_owned)), Some(want));
}

#[gpui::test]
fn remove_goes_straight_to_core_and_login_asks_once(cx: &mut TestAppContext) {
    let f = fake(json!({ "ok": true }));
    let (view, cx) = open(cx, f.clone());
    let p = PluginView { id: "frontend-design@claude-plugins-official".into(), scope: "user".into(), enabled: true };
    view.update(cx, |v, cx| v.remove_plugin(p.clone(), cx));
    cx.run_until_parked();
    assert!(!cx.has_pending_prompt());
    assert_eq!(args(&f, REMOVE), vec![vec![json!({ "kind": "plugin", "name": "frontend-design@claude-plugins-official", "scope": "user" })]]);
    view.update_in(cx, |v, window, cx| v.login_mcp("linear".into(), window, cx));
    cx.run_until_parked();
    assert_eq!(f.called(LOGIN), 0);
    cx.simulate_prompt_answer("Sign in");
    cx.run_until_parked();
    assert_eq!(args(&f, LOGIN), vec![vec![json!("linear"), Value::Null]]);
    view.update_in(cx, |v, window, cx| v.login_mcp("bad name".into(), window, cx));
    cx.run_until_parked();
    assert!(!cx.has_pending_prompt());
}
