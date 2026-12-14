use host_core::testing::{FakeEffects, FakeUi, FakeWorkspace};
use host_core::{
    Asked, Caller, Confirm, DialogKind, HostUi, NativeDialog, NullUi, NullWorkspace, Target, UiEffects, WorkspaceAction,
    WorkspaceHost,
};
use serde_json::json;
use std::sync::Arc;
use std::time::Duration;

fn confirm() -> Confirm {
    Confirm { title: "t".into(), detail: "d".into(), buttons: vec!["OK".into(), "Cancel".into()], cancel: 1, kind: DialogKind::Warning }
}

#[test]
fn host_ui_is_object_safe() {
    let uis: Vec<Arc<dyn HostUi>> = vec![Arc::new(NullUi), Arc::new(FakeUi::new())];
    for ui in &uis {
        ui.emit(Target::Pages, "ccm:x", json!({}));
        assert!(!ui.has_main());
        assert_eq!(ui.confirm(&confirm()), None);
    }
}

#[test]
fn ui_effects_is_object_safe() {
    let fake = Arc::new(FakeEffects::new());
    let fx: Arc<dyn UiEffects> = fake.clone();
    fx.focus_window();
    fx.reveal_pane("p1", true);
    fx.open_dialog(NativeDialog::About);
    fx.workspace_changed(7);
    assert_eq!(fake.focused.load(std::sync::atomic::Ordering::SeqCst), 1);
    assert_eq!(fake.reveals.lock().unwrap().clone(), vec![("p1".to_owned(), true)]);
    assert_eq!(fake.revs.lock().unwrap().clone(), vec![7]);
    assert_eq!(fake.dialogs.lock().unwrap().len(), 1);
}

#[test]
fn workspace_host_is_object_safe() {
    let hosts: Vec<Arc<dyn WorkspaceHost>> = vec![Arc::new(NullWorkspace), Arc::new(FakeWorkspace::new())];
    for host in &hosts {
        assert!(!host.ready());
        assert_eq!(host.ask(WorkspaceAction::SessionList, json!({}), &Caller::Tray, Duration::from_millis(10)), Asked::Offline);
        assert!(!host.focus_terminal("t", Duration::from_millis(10)));
        assert!(!host.save_all_editors(Duration::from_millis(10)));
    }
}

#[test]
fn fake_ui_records_emits_and_confirm_answer() {
    let fake = Arc::new(FakeUi::new().with_main(false));
    let ui: Arc<dyn HostUi> = fake.clone();
    ui.emit(Target::Owner("w1".into()), "ccm:preview-changed", json!({ "path": "a" }));
    fake.answer_confirm(Some(0));
    assert_eq!(ui.confirm(&confirm()), Some(0));
    ui.show_main();
    assert!(ui.main_visible());
    assert_eq!(fake.emitted(), vec![(Target::Owner("w1".into()), "ccm:preview-changed".to_owned(), json!({ "path": "a" }))]);
    assert_eq!(fake.confirms.lock().unwrap().len(), 1);
    assert_eq!(ui.login_item(Some(true)), Some(true));
    assert_eq!(ui.login_item(None), Some(true));
}

#[test]
fn fake_workspace_replies_from_table_and_records_calls() {
    let fake = Arc::new(FakeWorkspace::new().online().reply(WorkspaceAction::SessionList, json!({ "sessions": [] })));
    let host: Arc<dyn WorkspaceHost> = fake.clone();
    let caller = Caller::Mcp { pane: "p".into() };
    let deadline = Duration::from_secs(8);
    assert!(host.ready());
    assert_eq!(host.ask(WorkspaceAction::SessionList, json!({ "a": 1 }), &caller, deadline), Asked::Reply(json!({ "sessions": [] })));
    assert_eq!(host.ask(WorkspaceAction::WsMenu, json!(null), &Caller::Phone, deadline), Asked::Offline);
    let calls = fake.calls();
    assert_eq!(calls.len(), 2);
    assert_eq!((calls[0].action, &calls[0].args, &calls[0].caller), (WorkspaceAction::SessionList, &json!({ "a": 1 }), &caller));
    assert_eq!(calls[1].caller, Caller::Phone);
}
