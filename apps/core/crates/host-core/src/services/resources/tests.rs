use std::sync::atomic::Ordering;
use std::sync::Arc;

use super::*;
use crate::testing::{temp_core, FakeEffects, FakeUi};

#[test]
fn the_gate_reports_only_changes_and_the_first_look() {
    let mut g = ResGate::default();
    assert_eq!(g.step(true), Some(false));
    assert_eq!(g.step(true), None);
    assert_eq!(g.step(false), Some(true));
    assert_eq!(g.step(false), None);
    assert_eq!(g.step(true), Some(false));
}

#[test]
fn the_control_message_is_what_core_serve_reads() {
    assert_eq!(control(true), json!({ "type": "sampling.hidden", "hidden": true }));
}

#[test]
fn polling_follows_the_main_window_visibility_and_stays_quiet_otherwise() {
    let (core, dir) = temp_core("res-poll");
    let ui = Arc::new(FakeUi::new().with_main(true));
    core.attach(ui.clone(), crate::ShellKind::Native(Arc::new(FakeEffects::new())));
    assert_eq!(poll(&core), Some(false));
    assert_eq!(poll(&core), None);
    ui.visible.store(false, Ordering::SeqCst);
    assert_eq!(poll(&core), Some(true));
    assert_eq!(poll(&core), None);
    ui.visible.store(true, Ordering::SeqCst);
    assert_eq!(poll(&core), Some(false));
    
    let _ = std::fs::remove_dir_all(dir);
}
