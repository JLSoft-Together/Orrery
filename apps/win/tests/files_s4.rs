use super::files_w5_kit;

use files_w5_kit::*;
use gpui::{Focusable, Modifiers, TestAppContext, VisualTestContext, point, px};
use orrery_win::features::files::{EditNote, FilesView};
use orrery_win::ui::kit::code_text_left_for;
use orrery_win::vm::channels::publish;
use orrery_win::vm::explorer_tabs::ExplorerTab;
use serde_json::json;
use std::sync::Arc;

fn summary(view: &gpui::Entity<FilesView>, cx: &mut VisualTestContext) -> Option<(usize, usize)> {
    view.read_with(cx, |v, _| v.problem_summary())
}

const ORIGINAL: &str = "pub struct A;\nfn main() {}\n";

#[gpui::test]
fn autosave_is_off_by_default(cx: &mut TestAppContext) {
    let (disk, view, cx) = world(cx);
    start_edit(&view, cx);
    type_text(&view, "x", cx);
    wait(10_000, cx);
    assert_eq!(writes(&disk), 0);
    assert!(view.read_with(cx, |v, _| v.is_dirty()));
}

#[gpui::test]
fn after_delay_saves_once_after_the_last_keystroke_with_the_expected_mtime(cx: &mut TestAppContext) {
    let (disk, view, cx) = editing("afterDelay", cx);
    type_text(&view, "x", cx);
    wait(700, cx);
    type_text(&view, "y", cx);
    wait(700, cx);
    assert_eq!(writes(&disk), 0);
    wait(400, cx);
    assert_eq!(writes(&disk), 1);
    assert!(disk.calls("ccm:file-write")[0]["expectedMtime"].is_number());
    assert_eq!(disk.calls("ccm:file-write")[0]["auto"], json!(true));
    assert_eq!(disk.text("/r/a.rs"), Some(format!("xy{ORIGINAL}")));
    assert!(!view.read_with(cx, |v, _| v.is_dirty()));
    wait(5_000, cx);
    assert_eq!(writes(&disk), 1);
}

#[gpui::test]
fn a_file_changed_on_disk_is_never_overwritten(cx: &mut TestAppContext) {
    let (disk, view, cx) = editing("afterDelay", cx);
    type_text(&view, "x", cx);
    disk.put("/r/a.rs", "theirs\n");
    wait(1_100, cx);
    assert_eq!(writes(&disk), 1);
    assert!(view.read_with(cx, |v, _| matches!(v.edit_note(), Some(EditNote::Conflict(_)))));
    type_text(&view, "y", cx);
    wait(5_000, cx);
    assert_eq!(writes(&disk), 1);
    assert_eq!(disk.text("/r/a.rs").as_deref(), Some("theirs\n"));
    assert!(cx.debug_bounds("files-conflict").is_some());
}

#[gpui::test]
fn a_conflict_seen_before_the_timer_stops_the_write(cx: &mut TestAppContext) {
    let (disk, view, cx) = editing("afterDelay", cx);
    type_text(&view, "x", cx);
    disk.put("/r/a.rs", "theirs\n");
    cx.update(|_, cx| publish("ccm:preview-changed", json!({"files": ["/r/a.rs"]}), cx));
    paint(cx);
    assert!(view.read_with(cx, |v, _| matches!(v.edit_note(), Some(EditNote::Conflict(_)))));
    wait(5_000, cx);
    assert_eq!(writes(&disk), 0);
    assert_eq!(disk.text("/r/a.rs").as_deref(), Some("theirs\n"));
}

#[gpui::test]
fn switching_files_before_the_timer_cancels_it(cx: &mut TestAppContext) {
    let (disk, view, cx) = editing("afterDelay", cx);
    type_text(&view, "x", cx);
    wait(500, cx);
    view.update(cx, |v, cx| v.open_file("/r/b.txt", None, cx));
    wait(5_000, cx);
    assert_eq!(writes(&disk), 0);
    assert!(view.read_with(cx, |v, _| v.pending_leave().is_some()));
    view.update(cx, |v, cx| v.leave_discard(cx));
    wait(5_000, cx);
    assert_eq!(writes(&disk), 0);
    assert_eq!(disk.text("/r/a.rs").as_deref(), Some(ORIGINAL));
}

#[gpui::test]
fn cancelling_the_leave_banner_arms_the_timer_again(cx: &mut TestAppContext) {
    let (disk, view, cx) = editing("afterDelay", cx);
    type_text(&view, "x", cx);
    view.update(cx, |v, cx| v.finish_edit(cx));
    wait(5_000, cx);
    assert_eq!(writes(&disk), 0);
    view.update(cx, |v, cx| v.leave_cancel(cx));
    wait(1_100, cx);
    assert_eq!(writes(&disk), 1);
}

#[gpui::test]
fn a_manual_save_cancels_the_timer(cx: &mut TestAppContext) {
    let (disk, view, cx) = editing("afterDelay", cx);
    type_text(&view, "x", cx);
    assert!(view.read_with(cx, |v, _| v.autosave_armed()));
    view.update(cx, |v, cx| {
        v.save(cx);
        assert!(!v.autosave_armed());
    });
    wait(5_000, cx);
    assert_eq!(writes(&disk), 1);
    assert!(disk.calls("ccm:file-write")[0].get("auto").is_none());
}

#[gpui::test]
fn turning_autosave_off_before_the_timer_keeps_the_disk(cx: &mut TestAppContext) {
    let (disk, view, cx) = editing("afterDelay", cx);
    type_text(&view, "x", cx);
    mode("off", cx);
    wait(5_000, cx);
    assert_eq!(writes(&disk), 0);
}

#[gpui::test]
fn a_deleted_file_is_not_recreated_by_autosave(cx: &mut TestAppContext) {
    let (disk, view, cx) = editing("afterDelay", cx);
    disk.files.lock().remove("/r/a.rs");
    cx.update(|_, cx| publish("ccm:preview-changed", json!({"files": ["/r/a.rs"]}), cx));
    paint(cx);
    wait(500, cx);
    type_text(&view, "x", cx);
    wait(5_000, cx);
    assert!(disk.text("/r/a.rs").is_none());
    assert!(disk.calls("ccm:create-entry").is_empty());
}

#[gpui::test]
fn a_blocked_file_never_opens_an_editor_or_writes(cx: &mut TestAppContext) {
    let disk = Arc::new(Disk::default());
    disk.put("/r/bad.txt", "a\u{fffd}b\n");
    let (view, cx) = setup(&disk, cx);
    mode("afterDelay", cx);
    view.update(cx, |v, cx| v.open_file("/r/bad.txt", None, cx));
    paint(cx);
    start_edit(&view, cx);
    wait(5_000, cx);
    assert!(!view.read_with(cx, |v, _| v.is_editing()));
    assert_eq!(writes(&disk), 0);
}

#[gpui::test]
fn focus_change_mode_saves_when_the_editor_loses_focus(cx: &mut TestAppContext) {
    let (disk, view, cx) = editing("onFocusChange", cx);
    cx.update(|window, _| window.activate_window());
    paint(cx);
    type_text(&view, "x", cx);
    wait(5_000, cx);
    assert_eq!(writes(&disk), 0);
    cx.update(|window, cx| {
        let handle = view.read(cx).focus_handle(cx);
        window.focus(&handle, cx);
    });
    paint(cx);
    paint(cx);
    assert_eq!(writes(&disk), 1);
}

#[gpui::test]
fn window_change_mode_saves_only_when_the_window_deactivates(cx: &mut TestAppContext) {
    let (disk, view, cx) = editing("onWindowChange", cx);
    cx.update(|window, _| window.activate_window());
    paint(cx);
    type_text(&view, "x", cx);
    wait(5_000, cx);
    assert_eq!(writes(&disk), 0);
    cx.deactivate_window();
    paint(cx);
    assert_eq!(writes(&disk), 1);
}

#[gpui::test]
fn run_errors_reach_the_viewer_and_the_next_run_replaces_them(cx: &mut TestAppContext) {
    let (_disk, view, cx) = world(cx);
    session("s1", "android", 1, cx);
    fail("s1", "/r/a.rs", 2, "error", cx);
    fail("s1", "/r/a.rs", 1, "warning", cx);
    fail("s1", "/elsewhere/a.rs", 1, "error", cx);
    wait(200, cx);
    assert_eq!(summary(&view, cx), Some((1, 1)));
    assert!(cx.debug_bounds("files-problems").is_some());
    assert!(cx.debug_bounds("problem-mark-0-warning").is_some());
    assert!(cx.debug_bounds("problem-mark-1-error").is_some());
    cx.update(|window, cx| {
        let handle = view.read(cx).focus_handle(cx);
        window.focus(&handle, cx);
    });
    cx.simulate_keystrokes("f8");
    assert_eq!(view.read_with(cx, |v, _| v.target_line()), Some(0));
    cx.simulate_keystrokes("f8");
    assert_eq!(view.read_with(cx, |v, _| v.target_line()), Some(1));
    cx.simulate_keystrokes("shift-f8");
    assert_eq!(view.read_with(cx, |v, _| v.target_line()), Some(0));
    start_edit(&view, cx);
    assert!(cx.debug_bounds("problem-mark-1-error").is_some());
    cx.simulate_keystrokes("f8");
    assert_eq!(view.read_with(cx, |v, cx| v.editor().map(|e| e.read(cx).caret().line)), Some(1));
    session("s2", "android", 2, cx);
    wait(200, cx);
    assert_eq!(summary(&view, cx), None);
    assert!(cx.debug_bounds("files-problems").is_none());
    assert!(view.read_with(cx, |v, cx| v.editor().is_some_and(|e| e.read(cx).problem_marks().is_empty())));
}

#[gpui::test]
fn a_view_opened_after_the_run_still_gets_its_errors(cx: &mut TestAppContext) {
    let disk = Arc::new(Disk::default());
    disk.put("/r/a.rs", ORIGINAL);
    let (_first, cx) = setup(&disk, cx);
    session("s1", "flutter", 1, cx);
    fail("s1", "/r/a.rs", 2, "error", cx);
    wait(200, cx);
    let later = cx.update(|_, cx| gpui::AppContext::new(cx, |cx| FilesView::new("/r".into(), Arc::new(orrery_win::vm::files::LocalFileSource), cx)));
    later.update(cx, |v, cx| v.open_file("/r/a.rs", None, cx));
    paint(cx);
    assert_eq!(summary(&later, cx), Some((1, 0)));
}

#[gpui::test]
fn a_custom_run_log_is_scanned_in_the_background(cx: &mut TestAppContext) {
    let (_disk, view, cx) = world(cx);
    session("c1", "custom", 1, cx);
    run(json!({"type": "log", "sessionId": "c1", "lines": [{"stream": "stdout", "text": "a.rs(2,1): error TS1: nope"}]}), cx);
    assert_eq!(summary(&view, cx), None);
    wait(600, cx);
    assert_eq!(summary(&view, cx), Some((1, 0)));
}

#[gpui::test]
fn f12_in_the_viewer_uses_the_clicked_word(cx: &mut TestAppContext) {
    let (_disk, view, cx) = world(cx);
    paint(cx);
    let area = view.read_with(cx, |v, _| v.code_bounds());
    let at = point(area.origin.x + code_text_left_for(3) + px(3.0), area.origin.y + px(8.0));
    cx.simulate_click(at, Modifiers::none());
    paint(cx);
    assert_eq!(view.read_with(cx, |v, _| v.viewer_word()).as_deref(), Some("pub"));
    cx.simulate_keystrokes("shift-f12");
    cx.run_until_parked();
    let (tab, text, word) = view.read_with(cx, |v, _| (v.tab(), v.search_model().text.clone(), v.search_model().opts.word));
    assert_eq!((tab, text.as_str(), word), (ExplorerTab::Search, "pub", true));
    assert!(!view.read_with(cx, |v, _| v.is_editing()));
}

#[gpui::test]
fn f12_in_the_viewer_without_a_word_shows_a_note(cx: &mut TestAppContext) {
    let (_disk, view, cx) = world(cx);
    cx.update(|window, cx| {
        let handle = view.read(cx).focus_handle(cx);
        window.focus(&handle, cx);
    });
    cx.simulate_keystrokes("f12");
    paint(cx);
    assert_eq!(view.read_with(cx, |v, _| v.edit_block_key()), Some("files.goto.noWord"));
}
