use super::super::pages::{AboutInfo, SettingsPage};
use super::super::view::SettingsView;
use crate::boot::args::StartOpts;
use crate::vm::channels::{ChannelHub, FakeChannels};
use crate::vm::remote_guard::{AWAKE, CHECK, CidrError, PUSH_FILE_MAX, PUSH_REMOVE, PUSH_SETUP, RENAME};
use crate::vm::remote_model::{GUARD, STATUS, phones};
use crate::vm::remote_share::{GUEST, INSTALL, PUSH, RELAY};
use crate::vm::status::Status;
use gpui::{Entity, TestAppContext, VisualTestContext};
use serde_json::{Value, json};
use std::sync::Arc;

const REMOVE: &str = "ccm:remote-relay-remove";

fn status(awake: bool) -> Value {
    json!({ "enabled": true, "listening": true, "relay": "online", "keepAwake": awake, "guardRev": 1, "guestRev": 1,
        "devices": [{ "deviceId": "p1", "name": "Pixel", "platform": "android", "state": "connected", "role": "full", "push": "fcm" }] })
}

fn fake() -> Arc<FakeChannels> {
    Arc::new(
        FakeChannels::default()
            .with(STATUS, status(false))
            .with(GUARD, json!({ "ok": true, "state": { "blocked": [], "trusted": ["10.0.0.0/8"], "log": [], "rev": 1 } }))
            .with(RELAY, json!({ "state": "ready", "url": "https://relay.example.dev", "account": "Me", "updateAvailable": false, "hasToken": true }))
            .with(PUSH, json!({ "configured": false, "tokens": 0 }))
            .with(GUEST, json!({ "ok": true, "links": [] }))
            .with(INSTALL, json!({ "ok": true }))
            .with(RENAME, json!(true))
            .with(CHECK, json!({ "lan": { "ok": true, "ms": 9 }, "relay": { "state": "online", "ms": 80 }, "push": { "ok": false, "error": "rate" } }))
            .with(AWAKE, status(true))
            .with(PUSH_SETUP, json!({ "ok": true, "projectId": "demo" }))
            .with(PUSH_REMOVE, json!({ "ok": true }))
            .with(REMOVE, json!({ "ok": false, "error": "cancelled" })),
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

fn type_in(view: &Entity<SettingsView>, cx: &mut VisualTestContext, which: fn(&SettingsView) -> Entity<crate::ui::kit::TextInput>, text: &str) {
    let input = view.read_with(cx, |s, _| which(s));
    input.update(cx, |i, cx| i.set_text(text, cx));
}

#[gpui::test]
fn trust_add_validates_asks_once_and_sends_one_entry(cx: &mut TestAppContext) {
    let f = fake();
    let (view, cx) = open(cx, f.clone());
    type_in(&view, cx, |s| s.remote_tools().trust.clone(), "1.2.3.4/4");
    view.update_in(cx, |s, window, cx| s.trust_add_typed(window, cx));
    cx.run_until_parked();
    assert!(!cx.has_pending_prompt());
    assert_eq!(view.read_with(cx, |s, _| s.remote_tools().trust_err), Some(CidrError::TooWide));
    assert_eq!(f.called(GUARD), 1);
    type_in(&view, cx, |s| s.remote_tools().trust.clone(), "192.168.7.9/24");
    view.update_in(cx, |s, window, cx| s.trust_add_typed(window, cx));
    cx.run_until_parked();
    cx.simulate_prompt_answer("Cancel");
    cx.run_until_parked();
    assert_eq!(f.called(GUARD), 1);
    view.update_in(cx, |s, window, cx| s.trust_add_typed(window, cx));
    cx.run_until_parked();
    cx.simulate_prompt_answer("Trust");
    cx.run_until_parked();
    assert!(args(&f, GUARD).contains(&vec![json!({ "op": "trust-add", "cidr": "192.168.7.0/24" })]));
    assert!(!args(&f, GUARD).iter().any(|a| a[0]["op"] == "trust"));
    assert_eq!(view.read_with(cx, |s, cx| s.remote_tools().trust.read(cx).text().to_owned()), "");
    view.update(cx, |s, cx| s.trust_remove("10.0.0.0/8", cx));
    cx.run_until_parked();
    assert!(args(&f, GUARD).contains(&vec![json!({ "op": "trust-remove", "cidr": "10.0.0.0/8" })]));
}

#[gpui::test]
fn manual_block_asks_once_with_the_chosen_ttl(cx: &mut TestAppContext) {
    let f = fake();
    let (view, cx) = open(cx, f.clone());
    type_in(&view, cx, |s| s.remote_tools().block.clone(), "nope");
    view.update_in(cx, |s, window, cx| s.block_typed(window, cx));
    cx.run_until_parked();
    assert!(!cx.has_pending_prompt());
    assert_eq!(view.read_with(cx, |s, _| s.remote_tools().block_err), Some(CidrError::Invalid));
    type_in(&view, cx, |s| s.remote_tools().block.clone(), "203.0.113.5/24");
    view.update(cx, |s, cx| s.set_block_ttl(1, cx));
    view.update_in(cx, |s, window, cx| s.block_typed(window, cx));
    cx.run_until_parked();
    cx.simulate_prompt_answer("Cancel");
    cx.run_until_parked();
    assert_eq!(f.called(GUARD), 1);
    view.update_in(cx, |s, window, cx| s.block_typed(window, cx));
    cx.run_until_parked();
    cx.simulate_prompt_answer("Block");
    cx.run_until_parked();
    assert!(args(&f, GUARD).contains(&vec![json!({ "op": "block", "cidr": "203.0.113.0/24", "ttl": 86400 })]));
}

#[gpui::test]
fn rename_sends_a_clean_alias_and_closes_the_editor(cx: &mut TestAppContext) {
    let f = fake();
    let (view, cx) = open(cx, f.clone());
    let p = view.read_with(cx, |s, _| phones(s.value(STATUS).expect("status")).remove(0));
    view.update(cx, |s, cx| s.start_rename(&p, cx));
    assert_eq!(view.read_with(cx, |s, cx| s.remote_tools().rename.read(cx).text().to_owned()), "Pixel");
    type_in(&view, cx, |s| s.remote_tools().rename.clone(), "  Work phone ");
    view.update(cx, |s, cx| s.save_rename(cx));
    cx.run_until_parked();
    assert_eq!(args(&f, RENAME), vec![vec![json!({ "deviceId": "p1", "name": "Work phone" })]]);
    assert_eq!(view.read_with(cx, |s, _| s.remote_tools().renaming.clone()), None);
}

#[gpui::test]
fn check_stores_probe_results_per_phone(cx: &mut TestAppContext) {
    let f = fake();
    let (view, cx) = open(cx, f.clone());
    view.update(cx, |s, cx| s.check_phone("p1", cx));
    cx.run_until_parked();
    assert_eq!(args(&f, CHECK), vec![vec![json!("p1")]]);
    let c = view.read_with(cx, |s, _| s.remote_tools().check_of("p1").cloned()).expect("check");
    assert_eq!((c.lan.status, c.lan.ms), (Status::Done, Some(9)));
    assert_eq!(c.relay.ms, Some(80));
    assert_eq!(c.push.key, "remote.check.rate");
}

#[gpui::test]
fn keep_awake_stores_the_returned_status(cx: &mut TestAppContext) {
    let f = fake();
    let (view, cx) = open(cx, f.clone());
    view.update(cx, |s, cx| s.set_keep_awake(true, cx));
    cx.run_until_parked();
    assert_eq!(args(&f, AWAKE), vec![vec![json!(true)]]);
    assert_eq!(view.read_with(cx, |s, _| s.value(STATUS).and_then(|v| v.get("keepAwake").cloned())), Some(json!(true)));
}

#[gpui::test]
fn push_setup_reads_files_off_thread_and_refuses_big_ones(cx: &mut TestAppContext) {
    let dir = std::env::temp_dir().join(format!("orrery-push-ui-{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("dir");
    let (gs, sa, big) = (dir.join("gs.json"), dir.join("sa.json"), dir.join("big.json"));
    std::fs::write(&gs, r#"{"project_info":{"project_id":"demo"}}"#).expect("w");
    std::fs::write(&sa, r#"{"type":"service_account"}"#).expect("w");
    std::fs::write(&big, vec![b' '; (PUSH_FILE_MAX + 10) as usize]).expect("w");
    let f = fake();
    let (view, cx) = open(cx, f.clone());
    view.update(cx, |s, cx| s.push_setup_from(gs.clone(), big.clone(), cx));
    cx.run_until_parked();
    assert_eq!(f.called(PUSH_SETUP), 0);
    assert_eq!(view.read_with(cx, |s, _| s.remote.failed.clone()), Some("file_too_big".to_owned()));
    view.update(cx, |s, cx| s.push_setup_from(gs.clone(), sa.clone(), cx));
    cx.run_until_parked();
    assert_eq!(args(&f, PUSH_SETUP), vec![vec![json!({ "googleServices": r#"{"project_info":{"project_id":"demo"}}"#, "serviceAccount": r#"{"type":"service_account"}"# })]]);
    assert_eq!(f.called(PUSH), 2);
    let _ = std::fs::remove_dir_all(&dir);
}

#[gpui::test]
fn push_remove_asks_once(cx: &mut TestAppContext) {
    let f = fake();
    let (view, cx) = open(cx, f.clone());
    view.update_in(cx, |s, window, cx| s.push_remove(window, cx));
    cx.run_until_parked();
    assert_eq!(f.called(PUSH_REMOVE), 0);
    cx.simulate_prompt_answer("Remove push");
    cx.run_until_parked();
    assert_eq!(f.called(PUSH_REMOVE), 1);
}

#[gpui::test]
fn delete_worker_leaves_the_confirm_to_core_and_hides_cancel(cx: &mut TestAppContext) {
    let f = fake();
    let (view, cx) = open(cx, f.clone());
    view.update(cx, |s, cx| s.relay_delete_worker(cx));
    cx.run_until_parked();
    assert!(!cx.has_pending_prompt());
    assert_eq!(args(&f, REMOVE), vec![vec![json!({ "deleteWorker": true })]]);
    assert_eq!(view.read_with(cx, |s, _| s.remote.failed.clone()), None);
}
