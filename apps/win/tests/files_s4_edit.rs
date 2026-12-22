use super::files_w5_kit;

use files_w5_kit::*;
use gpui::{EntityInputHandler, Focusable, Modifiers, TestAppContext, VisualTestContext, point, px};
use orrery_win::features::files::FilesView;
use orrery_win::ui::kit::code_text_left_for;
use orrery_win::vm::channels::publish;
use orrery_win::vm::prefs_store;
use serde_json::json;
use std::sync::Arc;

const ORIGINAL: &str = "pub struct A;\nfn main() {}\n";

fn save_then_type(view: &gpui::Entity<FilesView>, leave: bool, cx: &mut VisualTestContext) {
    let editor = view.read_with(cx, |v, _| v.editor().cloned()).expect("editor");
    cx.update(|window, app| {
        view.update(app, |v, cx| v.save(cx));
        editor.update(app, |e, cx| e.replace_text_in_range(None, "y", window, cx));
        if leave {
            view.update(app, |v, cx| {
                v.finish_edit(cx);
                v.leave_save(cx);
            });
        }
    });
    paint(cx);
}

#[gpui::test]
fn text_typed_while_a_write_is_pending_is_saved_by_the_next_timer(cx: &mut TestAppContext) {
    let (disk, view, cx) = editing("afterDelay", cx);
    type_text(&view, "x", cx);
    save_then_type(&view, false, cx);
    assert_eq!(writes(&disk), 1);
    assert!(view.read_with(cx, |v, _| v.is_dirty()));
    wait(1_100, cx);
    assert_eq!(writes(&disk), 2);
    assert_eq!(disk.text("/r/a.rs"), Some(format!("xy{ORIGINAL}")));
}

#[gpui::test]
fn save_on_the_leave_strip_during_a_write_saves_again_then_leaves(cx: &mut TestAppContext) {
    let (disk, view, cx) = editing("off", cx);
    type_text(&view, "x", cx);
    save_then_type(&view, true, cx);
    assert_eq!(writes(&disk), 2);
    assert_eq!(disk.text("/r/a.rs"), Some(format!("xy{ORIGINAL}")));
    assert!(!view.read_with(cx, |v, _| v.is_editing()));
}

#[gpui::test]
fn autosave_waits_for_the_input_method_to_finish(cx: &mut TestAppContext) {
    let (disk, view, cx) = editing("afterDelay", cx);
    let editor = view.read_with(cx, |v, _| v.editor().cloned()).expect("editor");
    cx.update(|window, app| editor.update(app, |e, cx| e.replace_and_mark_text_in_range(None, "tie", None, window, cx)));
    wait(5_000, cx);
    assert_eq!(writes(&disk), 0);
    cx.update(|window, app| editor.update(app, |e, cx| e.replace_text_in_range(None, "tiê", window, cx)));
    wait(1_100, cx);
    wait(1_100, cx);
    assert_eq!(writes(&disk), 1);
    assert_eq!(disk.text("/r/a.rs"), Some(format!("tiê{ORIGINAL}")));
}

#[gpui::test]
fn a_busy_file_is_retried_once_when_the_window_is_left_again(cx: &mut TestAppContext) {
    let (disk, view, cx) = editing("onWindowChange", cx);
    let leave = |cx: &mut VisualTestContext| {
        cx.update(|window, _| window.activate_window());
        paint(cx);
        cx.deactivate_window();
        paint(cx);
    };
    *disk.busy_writes.lock() = 2;
    cx.update(|window, _| window.activate_window());
    paint(cx);
    type_text(&view, "x", cx);
    leave(cx);
    assert_eq!(writes(&disk), 1);
    assert!(cx.debug_bounds("files-failed").is_some());
    leave(cx);
    assert_eq!(writes(&disk), 2);
    leave(cx);
    assert_eq!(writes(&disk), 2);
    assert!(view.read_with(cx, |v, _| v.is_dirty()));
    type_text(&view, "y", cx);
    leave(cx);
    assert_eq!(writes(&disk), 3);
    assert!(!view.read_with(cx, |v, _| v.is_dirty()));
}

#[gpui::test]
fn the_blocked_note_stays_while_typing(cx: &mut TestAppContext) {
    let (disk, view, cx) = editing("afterDelay", cx);
    disk.put("/r/a.rs", "a\u{fffd}b\n");
    cx.update(|_, cx| publish("ccm:preview-changed", json!({"files": ["/r/a.rs"]}), cx));
    paint(cx);
    type_text(&view, "x", cx);
    wait(5_000, cx);
    assert_eq!(writes(&disk), 0);
    assert!(cx.debug_bounds("files-failed").is_some());
}

#[gpui::test]
fn f12_on_a_vietnamese_line_with_gutter_marks_reads_the_clicked_word(cx: &mut TestAppContext) {
    let disk = Arc::new(Disk::default());
    disk.put("/r/v.rs", "tiếng 🌟 việt\nfn main() {}\n");
    let (view, cx) = setup(&disk, cx);
    view.update(cx, |v, cx| v.open_file("/r/v.rs", None, cx));
    paint(cx);
    session("s1", "android", 1, cx);
    fail("s1", "/r/v.rs", 1, "error", cx);
    wait(200, cx);
    assert!(cx.debug_bounds("problem-mark-0-error").is_some());
    let area = view.read_with(cx, |v, _| v.code_bounds());
    let marked = view.read_with(cx, |v, _| orrery_win::ui::kit::mark_slot(v.problem_lines()));
    let at = point(area.origin.x + code_text_left_for(3) + marked + px(3.0), area.origin.y + px(8.0));
    cx.simulate_click(at, Modifiers::none());
    paint(cx);
    assert_eq!(view.read_with(cx, |v, _| v.viewer_word()).as_deref(), Some("tiếng"));
}

#[gpui::test]
fn f12_with_line_wrap_on_says_why_it_cannot_jump(cx: &mut TestAppContext) {
    let (_disk, view, cx) = world(cx);
    cx.update(|_, cx| prefs_store::update(cx, |p| p.code_wrap = true));
    cx.update(|window, cx| {
        let handle = view.read(cx).focus_handle(cx);
        window.focus(&handle, cx);
    });
    cx.simulate_keystrokes("f12");
    paint(cx);
    assert_eq!(view.read_with(cx, |v, _| v.edit_block_key()), Some("files.goto.noWordWrap"));
}
