use std::sync::Arc;

use super::*;
use crate::services::toast::EVENT;
use crate::testing::{temp_core, FakeUi};

const START: &str = "2026-12-16T01:00:00.000Z";

fn at(minutes_after_start: f64) -> f64 {
    1_797_382_800_000.0 + minutes_after_start * 60_000.0
}

#[test]
fn the_first_look_marks_the_slot_and_then_each_45_minutes_remind_once() {
    let mut s = BreakState::default();
    assert_eq!(s.step(true, Some(START), at(10.0), 0), None);
    assert_eq!(s.step(true, Some(START), at(44.9), 0), None);
    assert_eq!(s.step(true, Some(START), at(45.0), 0), Some(45));
    assert_eq!(s.step(true, Some(START), at(60.0), 0), None);
    assert_eq!(s.step(true, Some(START), at(90.5), 0), Some(91));
}

#[test]
fn opening_mid_interval_and_toggling_off_then_on_never_replays_missed_breaks() {
    let mut s = BreakState::default();
    assert_eq!(s.step(true, Some(START), at(200.0), 0), None);
    assert_eq!(s.step(true, Some(START), at(200.5), 0), None);
    assert_eq!(s.step(false, Some(START), at(250.0), 0), None);
    assert_eq!(s.step(true, Some(START), at(260.0), 0), None);
    assert_eq!(s.step(true, None, at(300.0), 0), None);
}

fn rig(tag: &str) -> (Arc<HostCore>, Arc<FakeUi>, std::path::PathBuf) {
    let (core, dir) = temp_core(tag);
    let ui = Arc::new(FakeUi::new());
    core.attach(ui.clone(), crate::ShellKind::Native(Arc::new(crate::testing::FakeEffects::new())));
    (core, ui, dir)
}

#[test]
fn a_due_break_pushes_one_toast_and_one_notice_while_the_window_is_away() {
    let (core, ui, dir) = rig("break-run");
    let now = at(0.0) as i64;
    assert!(!run_with(&core, Some(START), now + 60_000, 0));
    assert!(run_with(&core, Some(START), now + 45 * 60_000, 0));
    assert!(!run_with(&core, Some(START), now + 46 * 60_000, 0));
    assert_eq!(ui.notice_count(), 1);
    let n = crate::sync::lock(&ui.notices)[0].clone();
    let t = text(&core.locale());
    assert_eq!(n.title, t.break_title);
    assert!(n.body.contains("45"));
    let emits = ui.emitted();
    let last = emits.iter().rev().find(|(_, e, _)| e == EVENT).expect("toast event");
    assert_eq!(last.2["toasts"][0]["id"], TOAST_ID);
    assert_eq!(last.2["toasts"][0]["input"]["kind"], "break");
    let labels: Vec<&str> = last.2["toasts"][0]["input"]["actions"].as_array().unwrap().iter().map(|a| a["label"].as_str().unwrap()).collect();
    assert_eq!(labels, [t.break_done, t.break_off]);
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn a_focused_window_gets_the_toast_but_no_os_notice_and_share_mode_masks_it() {
    let (core, ui, dir) = rig("break-focus");
    let now = at(0.0) as i64;
    run_with(&core, Some(START), now + 60_000, 0);
    ui.focused.store(true, std::sync::atomic::Ordering::SeqCst);
    assert!(run_with(&core, Some(START), now + 45 * 60_000, 0));
    assert_eq!(ui.notice_count(), 0);
    ui.focused.store(false, std::sync::atomic::Ordering::SeqCst);
    core.services().set_share(true);
    assert!(run_with(&core, Some(START), now + 90 * 60_000, 0));
    assert_eq!(crate::sync::lock(&ui.notices)[0].title, text(&core.locale()).hidden_toast);
    let _ = std::fs::remove_dir_all(dir);
}
