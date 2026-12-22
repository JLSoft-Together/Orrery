use gpui::{Entity, TestAppContext, VisualTestContext};
use orrery_win::boot::args::StartOpts;
use orrery_win::features::disk::{OrganizeTab, OrganizeView};
use orrery_win::vm::channels::{ChannelError, ChannelHub, FakeChannels, install_bus, publish};
use orrery_win::window::main_win::install_globals;
use serde_json::{Value, json};
use std::sync::Arc;

fn state(mode: &str, auto: bool, undone: bool) -> Value {
    json!({
        "settings": { "source": "/tmp/x3/dl", "mode": mode, "auto": auto, "kinds": ["image", "doc"], "rules": [{ "kind": "ext", "value": "pdf", "folder": "Docs" }] },
        "sources": [{ "path": "/tmp/x3/dl", "label": "downloads", "ok": true }, { "path": "/tmp/x3/gone", "label": "custom", "ok": false, "reason": "missing" }],
        "runs": [{ "id": "r1", "at": 1.0, "source": "/tmp/x3/dl", "moved": 2, "bytes": 2048, "undone": undone, "auto": false }]
    })
}

fn plan(count: usize) -> Value {
    let items: Vec<Value> = (0..count).map(|i| json!({ "id": i.to_string(), "name": format!("file-{i}.png"), "folder": "Images", "target": format!("file-{i}.png"), "size": 1024 })).collect();
    json!({ "id": "p1", "source": "/tmp/x3/dl", "mode": "type", "items": items, "skipped": [] })
}

fn fake() -> FakeChannels {
    FakeChannels::default()
        .with("ccm:organize-state", state("type", false, false))
        .with("ccm:organize-settings", state("type", false, false))
        .with("ccm:organize-add-source", json!({ "state": state("type", false, false), "reason": "limit" }))
        .with("ccm:organize-remove-source", state("type", false, false))
        .with("ccm:organize-plan", plan(1200))
        .with("ccm:organize-run", json!({ "run": "r2", "moved": 1199, "bytes": 1227776, "failed": [] }))
        .with("ccm:organize-undo", json!({ "restored": 2, "conflicts": [{ "name": "a", "reason": "changed" }], "dirs": 1 }))
        .with("ccm:organize-junk", json!({ "indexed": true, "items": [{ "path": "/tmp/x3/empty", "name": "empty", "kind": "empty", "state": "empty" }, { "path": "/tmp/x3/link", "name": "link", "kind": "shortcut", "state": "unknown", "target": "/net/x" }] }))
        .with("ccm:diskmap-delete", json!({ "done": [{ "path": "/tmp/x3/empty", "size": 0 }], "failed": [], "freed": 0, "permanent": false }))
}

fn show(cx: &mut TestAppContext, fake: Arc<FakeChannels>) -> (Entity<OrganizeView>, &mut VisualTestContext) {
    cx.update(|cx| {
        install_globals(&StartOpts { prefs: false, ..Default::default() }, false, cx);
        cx.set_global(ChannelHub(fake));
        install_bus(cx);
    });
    let (v, cx) = cx.add_window_view(|_, cx| OrganizeView::new(cx));
    cx.run_until_parked();
    (v, cx)
}

fn sent(fake: &FakeChannels, channel: &str) -> Vec<Vec<Value>> {
    fake.calls().into_iter().filter(|(c, _)| c == channel).map(|(_, a)| a).collect()
}

fn note(v: &Entity<OrganizeView>, cx: &mut VisualTestContext) -> Option<(String, bool)> {
    v.read_with(cx, |v, _| v.note().map(|n| (n.text.to_string(), n.error)))
}

#[gpui::test]
fn sources_and_settings_send_core_shapes_without_asking(cx: &mut TestAppContext) {
    let fake = Arc::new(fake());
    let (v, cx) = show(cx, fake.clone());
    v.update(cx, |v, cx| v.add_source("pick", cx));
    cx.run_until_parked();
    assert!(note(&v, cx).is_some_and(|(t, e)| e && t.contains("the list is full")));
    v.update(cx, |v, cx| v.remove_source("/tmp/x3/gone", cx));
    cx.run_until_parked();
    v.update(cx, |v, cx| v.patch(json!({ "mode": "month" }), cx));
    cx.run_until_parked();
    assert_eq!(sent(&fake, "ccm:organize-add-source"), [vec![json!("pick")]]);
    assert_eq!(sent(&fake, "ccm:organize-remove-source"), [vec![json!("/tmp/x3/gone")]]);
    assert_eq!(sent(&fake, "ccm:organize-settings"), [vec![json!({ "mode": "month" })]]);
    assert!(!cx.has_pending_prompt());
}

#[gpui::test]
fn rules_save_only_when_changed_and_valid(cx: &mut TestAppContext) {
    let fake = Arc::new(fake());
    let (v, cx) = show(cx, fake.clone());
    v.update(cx, |v, cx| {
        v.set_tab(OrganizeTab::Rules, cx);
        assert!(!v.rules_dirty(cx));
        v.save_rules(cx);
        v.add_rule(cx);
        v.save_rules(cx);
    });
    cx.run_until_parked();
    assert_eq!(fake.called("ccm:organize-settings"), 0);
    v.update(cx, |v, cx| {
        v.set_rule(1, "500", "Big", cx);
        v.cycle_rule_kind(1, cx);
        v.cycle_rule_kind(1, cx);
        v.save_rules(cx);
    });
    cx.run_until_parked();
    assert_eq!(sent(&fake, "ccm:organize-settings"), [vec![json!({ "rules": [{ "kind": "ext", "value": "pdf", "folder": "Docs" }, { "kind": "size", "value": "500", "folder": "Big" }] })]]);
}

#[gpui::test]
fn run_asks_once_and_sends_what_was_confirmed(cx: &mut TestAppContext) {
    let fake = Arc::new(fake());
    let (v, cx) = show(cx, fake.clone());
    v.update(cx, |v, cx| v.preview(cx));
    cx.run_until_parked();
    assert_eq!(sent(&fake, "ccm:organize-plan"), [vec![json!({ "source": "/tmp/x3/dl" })]]);
    v.update(cx, |v, cx| v.toggle_item(3, cx));
    v.update_in(cx, |v, window, cx| {
        v.ask_run(window, cx);
        v.ask_run(window, cx);
    });
    cx.run_until_parked();
    assert_eq!(fake.called("ccm:organize-run"), 0);
    let (title, body) = cx.pending_prompt().expect("prompt");
    assert!(title.contains("Move files") && body.contains("1199") && body.contains("/tmp/x3/dl") && body.contains("undo"), "{title} {body}");
    cx.simulate_prompt_answer("Move files");
    cx.run_until_parked();
    assert!(!cx.has_pending_prompt());
    assert_eq!(sent(&fake, "ccm:organize-run"), [vec![json!({ "plan": "p1", "exclude": ["3"] })]]);
    assert!(v.read_with(cx, |v, _| v.tab() == OrganizeTab::Runs && v.plan().is_none()));
    assert!(note(&v, cx).is_some_and(|(t, e)| !e && t.contains("1199")));
}

#[gpui::test]
fn a_plan_that_changes_under_the_question_is_not_run(cx: &mut TestAppContext) {
    let fake = Arc::new(fake());
    let (v, cx) = show(cx, fake.clone());
    v.update(cx, |v, cx| v.preview(cx));
    cx.run_until_parked();
    v.update_in(cx, |v, window, cx| v.ask_run(window, cx));
    fake.set("ccm:organize-state", state("month", false, false));
    cx.update(|_, cx| publish("ccm:organize-changed", json!({}), cx));
    cx.run_until_parked();
    assert!(v.read_with(cx, |v, _| v.plan().is_none()));
    cx.simulate_prompt_answer("Move files");
    cx.run_until_parked();
    assert_eq!(fake.called("ccm:organize-run"), 0);
    assert!(note(&v, cx).is_some_and(|(_, e)| e));
    v.update(cx, |v, cx| v.preview(cx));
    cx.run_until_parked();
    v.update_in(cx, |v, window, cx| v.ask_run(window, cx));
    v.update(cx, |v, cx| v.toggle_item(0, cx));
    cx.simulate_prompt_answer("Move files");
    cx.run_until_parked();
    assert_eq!(fake.called("ccm:organize-run"), 0);
}

#[gpui::test]
fn undo_and_auto_ask_first_and_cancel_sends_nothing(cx: &mut TestAppContext) {
    let fake = Arc::new(fake());
    let (v, cx) = show(cx, fake.clone());
    v.update_in(cx, |v, window, cx| v.ask_undo("r1", window, cx));
    cx.simulate_prompt_answer("Cancel");
    cx.run_until_parked();
    v.update_in(cx, |v, window, cx| v.toggle_auto(window, cx));
    let (_, body) = cx.pending_prompt().expect("prompt");
    assert!(body.contains("/tmp/x3/dl"), "{body}");
    cx.simulate_prompt_answer("Cancel");
    cx.run_until_parked();
    assert_eq!((fake.called("ccm:organize-undo"), fake.called("ccm:organize-settings")), (0, 0));
    v.update_in(cx, |v, window, cx| v.ask_undo("r1", window, cx));
    let (_, body) = cx.pending_prompt().expect("prompt");
    assert!(body.contains('2') && body.contains("2 KB") && body.contains("cannot be repeated"), "{body}");
    cx.simulate_prompt_answer("Undo");
    cx.run_until_parked();
    assert_eq!(sent(&fake, "ccm:organize-undo"), [vec![json!({ "run": "r1" })]]);
    assert!(note(&v, cx).is_some_and(|(t, e)| e && t.contains("Restored 2")));
}

#[gpui::test]
fn junk_leaves_the_question_to_core(cx: &mut TestAppContext) {
    let fake = Arc::new(fake());
    let (v, cx) = show(cx, fake.clone());
    v.update(cx, |v, cx| {
        v.set_tab(OrganizeTab::Junk, cx);
        v.scan_junk(cx);
    });
    cx.run_until_parked();
    assert_eq!(v.read_with(cx, |v, _| v.picked().iter().cloned().collect::<Vec<_>>()), ["/tmp/x3/empty"]);
    v.update(cx, |v, cx| v.remove_junk(cx));
    cx.run_until_parked();
    assert!(!cx.has_pending_prompt());
    assert_eq!(sent(&fake, "ccm:diskmap-delete"), [vec![json!({ "paths": ["/tmp/x3/empty"], "permanent": false })]]);
    assert_eq!(v.read_with(cx, |v, _| v.junk().map(|j| j.items.len())), Some(1));
    fake.set("ccm:diskmap-delete", json!({ "done": [], "failed": [], "freed": 0, "permanent": false, "cancelled": true }));
    v.update(cx, |v, cx| {
        v.toggle_junk(0, cx);
        v.remove_junk(cx);
    });
    cx.run_until_parked();
    assert_eq!(v.read_with(cx, |v, _| (v.junk().map(|j| j.items.len()), v.note().is_none(), v.busy())), (Some(1), true, false));
}

#[gpui::test]
fn failures_show_and_every_tab_renders(cx: &mut TestAppContext) {
    let fake = Arc::new(fake().failing("ccm:organize-state", ChannelError::Offline).failing("ccm:organize-junk", ChannelError::Failed("boom".into())));
    let (v, cx) = show(cx, fake.clone());
    assert!(v.read_with(cx, |v, _| v.state().is_none()));
    fake.set("ccm:organize-state", state("type", true, true));
    v.update(cx, |v, cx| v.load(cx));
    cx.run_until_parked();
    v.update(cx, |v, cx| v.preview(cx));
    cx.run_until_parked();
    for tab in [OrganizeTab::Sources, OrganizeTab::Rules, OrganizeTab::Plan, OrganizeTab::Runs, OrganizeTab::Junk] {
        v.update(cx, |v, cx| v.set_tab(tab, cx));
        cx.run_until_parked();
    }
    v.update(cx, |v, cx| v.scan_junk(cx));
    cx.run_until_parked();
    assert!(v.read_with(cx, |v, _| v.junk().is_none()));
    v.update_in(cx, |v, window, cx| v.ask_undo("r1", window, cx));
    assert!(!cx.has_pending_prompt());
}
