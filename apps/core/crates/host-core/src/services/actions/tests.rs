use std::sync::Arc;

use super::*;
use crate::services::facts::flag;
use crate::testing::{temp_core, FakeEffects, FakeUi};
use core_vm::toasts::{ToastAction, ToastInput, ToastKind};

fn rig(tag: &str) -> (Arc<HostCore>, std::path::PathBuf) {
    let (core, dir) = temp_core(tag);
    std::fs::create_dir_all(&dir).unwrap();
    core.use_prefs(Arc::new(core_prefs::Prefs::open(&dir).unwrap()));
    core.attach(Arc::new(FakeUi::new()), crate::ShellKind::Native(Arc::new(FakeEffects::new())));
    (core, dir)
}

fn break_toast() -> ToastInput {
    ToastInput {
        id: Some(BREAK_TOAST.to_owned()),
        kind: ToastKind::Break,
        text: "t".into(),
        title: None,
        detail: None,
        meta: None,
        art: None,
        timeout_ms: Some(0),
        actions: vec![ToastAction { id: ACTION_DONE.into(), label: String::new(), primary: true }, ToastAction { id: ACTION_OFF.into(), label: String::new(), primary: false }],
    }
}

#[test]
fn the_break_off_button_turns_the_reminder_pref_off_and_done_changes_nothing() {
    let (core, dir) = rig("actions-break");
    let svc = core.services();
    svc.toasts.on_action(Some(sink()));
    svc.toasts.push(&core, break_toast());
    assert!(flag(&core, KEY_BREAK, true));
    svc.toasts.act(&core, BREAK_TOAST, ACTION_DONE);
    assert!(flag(&core, KEY_BREAK, true));
    svc.toasts.act(&core, BREAK_TOAST, ACTION_OFF);
    assert!(!flag(&core, KEY_BREAK, true));
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn an_action_the_toast_does_not_carry_does_nothing() {
    let (core, dir) = rig("actions-unknown");
    let svc = core.services();
    svc.toasts.on_action(Some(sink()));
    svc.toasts.push(&core, break_toast());
    svc.toasts.act(&core, BREAK_TOAST, "bogus");
    svc.toasts.act(&core, "other-toast", ACTION_OFF);
    assert!(flag(&core, KEY_BREAK, true));
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn start_registers_the_sink_for_a_native_core() {
    let (core, dir) = rig("actions-start");
    crate::services::Services::start(&core);
    core.services().toasts.push(&core, break_toast());
    core.services().toasts.act(&core, BREAK_TOAST, ACTION_OFF);
    assert!(!flag(&core, KEY_BREAK, true));
    let _ = std::fs::remove_dir_all(dir);
}
