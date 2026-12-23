use gpui::TestAppContext;
use orrery_win::boot::args::StartOpts;
use orrery_win::features::extensions::ExtensionsView;
use orrery_win::vm::channels::{ChannelHub, FakeChannels};
use orrery_win::window::main_win::install_globals;
use serde_json::json;
use std::sync::Arc;

fn hooks() -> serde_json::Value {
    json!({"ok": true, "dir": null, "disableAll": false, "files": [{"source": "user", "state": "ok"}], "rows": [
        {"id": "u:0", "event": "PreToolUse", "matcher": "Bash", "type": "command", "text": "echo ghp_abcdefghijklmnopqrstuvwxyz0123456789", "timeout": null, "async": false, "source": "user", "orrery": false, "enabled": true, "toggleable": true, "testable": true},
        {"id": "o:1", "event": "Stop", "type": "command", "text": "orrery-hook", "source": "user", "orrery": true, "enabled": true, "toggleable": false, "testable": false}
    ]})
}

fn status() -> serde_json::Value {
    json!({"cli": true, "dir": null, "prereqs": {"node": true, "uv": false, "docker": false},
        "plugins": [{"id": "tools@market", "scope": "user", "enabled": true}], "marketplaces": ["market"], "configured": [],
        "skills": {"user": ["a"], "project": []}, "skillDirs": {"user": "x", "project": null}})
}

fn fake() -> Arc<FakeChannels> {
    Arc::new(
        FakeChannels::default()
            .with("ccm:hooks-list", hooks())
            .with("ccm:ext-status", status())
            .with("ccm:ext-mcp", json!({"at": 1, "servers": [{"name": "fs", "state": "connected", "scopes": ["user"]}]}))
            .with("ccm:hooks-toggle", json!({"ok": true}))
            .with("ccm:hooks-test", json!({"ok": true, "code": 0, "timedOut": false, "ms": 9, "stdout": "key ghp_abcdefghijklmnopqrstuvwxyz0123456789", "stderr": "", "truncated": false})),
    )
}

fn open(cx: &mut TestAppContext, fake: Arc<FakeChannels>) -> (gpui::Entity<ExtensionsView>, &mut gpui::VisualTestContext) {
    cx.update(|cx| {
        install_globals(&StartOpts { prefs: false, ..Default::default() }, false, cx);
        cx.set_global(ChannelHub(fake));
    });
    let (v, vcx) = cx.add_window_view(|_, cx| ExtensionsView::new(cx));
    vcx.run_until_parked();
    (v, vcx)
}

#[gpui::test]
fn loads_hooks_status_and_mcp_and_masks_secrets_in_text(cx: &mut TestAppContext) {
    let (v, cx) = open(cx, fake());
    let m = v.read_with(cx, |s, _| s.hooks_model().cloned()).unwrap();
    assert_eq!(m.rows.len(), 2);
    assert!(!m.rows[0].text.contains("ghp_abcdefghijklmnop"));
    assert!(v.read_with(cx, |s, _| s.status().is_some_and(|st| st.cli && st.plugins.len() == 1)));
    assert_eq!(v.read_with(cx, |s, _| s.mcp().len()), 1);
    assert!(cx.debug_bounds("ext-root").is_some());
}

#[gpui::test]
fn toggle_sends_the_id_and_reloads_and_a_second_call_while_busy_is_ignored(cx: &mut TestAppContext) {
    let f = fake();
    let (v, cx) = open(cx, f.clone());
    v.update(cx, |s, cx| {
        s.toggle_hook("u:0", false, cx);
        s.toggle_hook("u:0", true, cx);
    });
    cx.run_until_parked();
    let calls: Vec<_> = f.calls().into_iter().filter(|(c, _)| c == "ccm:hooks-toggle").collect();
    assert_eq!(calls.len(), 1);
    assert_eq!(calls[0].1, vec![json!({"id": "u:0", "on": false})]);
    assert_eq!(f.called("ccm:hooks-list"), 2);
    assert!(!v.read_with(cx, |s, _| s.busy()));
}

#[gpui::test]
fn toggle_failure_shows_a_key_and_cancel_is_silent(cx: &mut TestAppContext) {
    let f = fake();
    f.set("ccm:hooks-toggle", json!({"ok": false, "error": "readOnly"}));
    let (v, cx) = open(cx, f.clone());
    v.update(cx, |s, cx| s.toggle_hook("u:0", false, cx));
    cx.run_until_parked();
    assert_eq!(v.read_with(cx, |s, _| s.failure().map(str::to_owned)), Some("w6.ext.err.readOnly".to_owned()));
    f.set("ccm:hooks-toggle", json!({"ok": false, "error": "cancelled"}));
    v.update(cx, |s, cx| s.toggle_hook("u:0", false, cx));
    cx.run_until_parked();
    assert_eq!(v.read_with(cx, |s, _| s.failure().map(str::to_owned)), None);
}

#[gpui::test]
fn test_run_output_is_masked_before_it_is_shown(cx: &mut TestAppContext) {
    let f = fake();
    let (v, cx) = open(cx, f.clone());
    v.update(cx, |s, cx| s.test_hook("u:0", cx));
    cx.run_until_parked();
    let call = f.calls().into_iter().find(|(c, _)| c == "ccm:hooks-test").unwrap();
    assert_eq!(call.1, vec![json!({"id": "u:0"})]);
    let (id, res) = v.read_with(cx, |s, _| s.ran().cloned()).unwrap();
    assert_eq!(id, "u:0");
    let ran = res.unwrap();
    assert!(ran.ok && ran.ms == 9);
    assert!(!ran.output.contains("ghp_abcdefghijklmnop"));
}

#[gpui::test]
fn failed_list_shows_its_error_and_offline_does_not_panic(cx: &mut TestAppContext) {
    let f = Arc::new(FakeChannels::default().with("ccm:hooks-list", json!({"ok": false, "error": "unavailable"})).with("ccm:ext-status", json!(null)).with("ccm:ext-mcp", json!({"at": 0, "servers": []})));
    let (v, cx) = open(cx, f);
    assert_eq!(v.read_with(cx, |s, _| s.hooks_error()), Some("w6.ext.err.unavailable".to_owned()));
    assert!(v.read_with(cx, |s, _| s.status().is_none()));
    v.update(cx, |s, cx| s.reload(cx));
    cx.run_until_parked();
    cx.update(|_, cx| cx.set_global(ChannelHub(Arc::new(orrery_win::vm::channels::OfflineChannels))));
    v.update(cx, |s, cx| s.reload(cx));
    cx.run_until_parked();
    assert!(v.read_with(cx, |s, _| s.hooks_model().is_none()));
}

#[gpui::test]
fn a_very_long_matcher_stays_inside_its_row(cx: &mut TestAppContext) {
    let f = fake();
    let long = vec!["mcp__plugin_asset-studio_asset-studio__start_run"; 12].join("|");
    f.set("ccm:hooks-list", json!({"ok": true, "dir": null, "disableAll": false, "files": [], "rows": [
        {"id": "u:0", "event": "PreToolUse", "matcher": long, "type": "command", "text": "node hub.js", "timeout": null, "async": false, "source": "user", "orrery": false, "enabled": true, "toggleable": true, "testable": true}
    ]}));
    let (_v, cx) = open(cx, f);
    cx.simulate_resize(gpui::size(gpui::px(720.0), gpui::px(3000.0)));
    cx.run_until_parked();
    let tag = cx.debug_bounds("hook-matcher").expect("matcher");
    let controls = cx.debug_bounds("hook-controls").expect("controls");
    assert!(tag.right() <= controls.left(), "{tag:?} {controls:?}");
}
