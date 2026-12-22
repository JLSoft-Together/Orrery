use super::files_w5_kit;

use files_w5_kit::*;
use gpui::{EntityInputHandler, Focusable, TestAppContext, VisualTestContext};
use orrery_win::features::files::{FilesView, registry};
use orrery_win::vm::prefs_store;
use std::sync::Arc;

const ORIGINAL: &str = "pub struct A;\nfn main() {}\n";

fn compose(view: &gpui::Entity<FilesView>, cx: &mut VisualTestContext) {
    let editor = view.read_with(cx, |v, _| v.editor().cloned()).expect("editor");
    cx.update(|window, app| editor.update(app, |e, cx| e.replace_and_mark_text_in_range(None, "tie", None, window, cx)));
}

fn commit(view: &gpui::Entity<FilesView>, cx: &mut VisualTestContext) {
    let editor = view.read_with(cx, |v, _| v.editor().cloned()).expect("editor");
    cx.update(|window, app| editor.update(app, |e, cx| e.replace_text_in_range(None, "tiê", window, cx)));
}

#[gpui::test]
fn leaving_the_pane_during_composing_saves_after_the_commit(cx: &mut TestAppContext) {
    let (disk, view, cx) = editing("onFocusChange", cx);
    cx.update(|window, _| window.activate_window());
    paint(cx);
    compose(&view, cx);
    cx.update(|window, cx| {
        let handle = view.read(cx).focus_handle(cx);
        window.focus(&handle, cx);
    });
    paint(cx);
    paint(cx);
    assert_eq!(writes(&disk), 0);
    commit(&view, cx);
    wait(1_100, cx);
    assert_eq!(writes(&disk), 1);
    assert_eq!(disk.text("/r/a.rs"), Some(format!("tiê{ORIGINAL}")));
}

#[gpui::test]
fn leaving_the_window_during_composing_saves_after_the_commit(cx: &mut TestAppContext) {
    let (disk, view, cx) = editing("onWindowChange", cx);
    cx.update(|window, _| window.activate_window());
    paint(cx);
    compose(&view, cx);
    cx.deactivate_window();
    paint(cx);
    wait(2_000, cx);
    assert_eq!(writes(&disk), 0);
    commit(&view, cx);
    wait(1_100, cx);
    assert_eq!(writes(&disk), 1);
    assert_eq!(disk.text("/r/a.rs"), Some(format!("tiê{ORIGINAL}")));
}

#[gpui::test]
fn confirming_a_rename_or_trash_checks_for_unsaved_text_again(cx: &mut TestAppContext) {
    let (disk, view, cx) = editing("off", cx);
    view.update(cx, |v, cx| v.start_rename("/r/a.rs", false, cx));
    paint(cx);
    type_text(&view, "x", cx);
    view.update(cx, |v, cx| v.commit_entry(cx));
    paint(cx);
    assert!(disk.calls("ccm:rename-entry").is_empty());
    assert_eq!(view.read_with(cx, |v, _| v.entry_error()), Some("files.entry.dirty"));
    view.update(cx, |v, cx| {
        v.cancel_entry(cx);
        v.save(cx);
    });
    paint(cx);
    view.update(cx, |v, cx| v.start_trash("/r/a.rs", false, cx));
    paint(cx);
    type_text(&view, "y", cx);
    view.update(cx, |v, cx| v.confirm_trash(cx));
    paint(cx);
    assert!(disk.calls("ccm:trash-entry").is_empty());
    assert!(view.read_with(cx, |v, _| v.is_dirty()));
}

#[gpui::test]
fn text_typed_while_a_rename_is_pending_moves_to_the_new_name(cx: &mut TestAppContext) {
    let (disk, view, cx) = editing("off", cx);
    view.update(cx, |v, cx| v.start_rename("/r/a.rs", false, cx));
    paint(cx);
    let input = view.read_with(cx, |v, _| v.entry_input().clone());
    input.update(cx, |i, cx| i.set_text("z.rs", cx));
    let editor = view.read_with(cx, |v, _| v.editor().cloned()).expect("editor");
    cx.update(|window, app| {
        view.update(app, |v, cx| v.commit_entry(cx));
        editor.update(app, |e, cx| e.replace_text_in_range(None, "x", window, cx));
    });
    paint(cx);
    assert!(view.read_with(cx, |v, _| v.is_dirty()));
    assert_eq!(view.read_with(cx, |v, _| v.open_path().map(|p| p.replace('\\', "/"))).as_deref(), Some("/r/z.rs"));
    view.update(cx, |v, cx| v.save(cx));
    paint(cx);
    assert_eq!(disk.text("/r/z.rs"), Some(format!("x{ORIGINAL}")));
    assert!(disk.text("/r/a.rs").is_none());
}

fn exit(cx: &mut TestAppContext, auto: &'static str, approved: bool, conflict: bool) -> Option<String> {
    let (disk, view, cx) = editing("off", cx);
    type_text(&view, "x", cx);
    cx.update(|_, cx| {
        orrery_win::features::files::registry::register(&view, cx);
        prefs_store::update(cx, |p| p.set_choice("autoSave", auto));
        if approved {
            registry::approve_exit(cx);
        }
    });
    if conflict {
        disk.put("/r/a.rs", "theirs\n");
    }
    let disk = Arc::clone(&disk);
    let mut at_stop = None;
    cx.update(|_, cx| registry::save_then_stop(cx, || at_stop = disk.text("/r/a.rs")));
    assert_eq!(at_stop, disk.text("/r/a.rs"));
    at_stop
}

#[gpui::test]
fn a_forced_exit_with_auto_save_on_writes_the_dirty_file(cx: &mut TestAppContext) {
    assert_eq!(exit(cx, "afterDelay", false, false), Some(format!("x{ORIGINAL}")));
}

#[gpui::test]
fn a_forced_exit_never_overwrites_a_changed_file(cx: &mut TestAppContext) {
    assert_eq!(exit(cx, "afterDelay", false, true).as_deref(), Some("theirs\n"));
}

#[gpui::test]
fn a_forced_exit_with_auto_save_off_writes_nothing(cx: &mut TestAppContext) {
    assert_eq!(exit(cx, "off", false, false).as_deref(), Some(ORIGINAL));
}

#[gpui::test]
fn an_approved_quit_does_not_write_again(cx: &mut TestAppContext) {
    assert_eq!(exit(cx, "afterDelay", true, false).as_deref(), Some(ORIGINAL));
}

#[gpui::test]
fn an_exit_before_any_file_was_opened_still_stops_the_core(cx: &mut TestAppContext) {
    let mut stopped = false;
    cx.update(|cx| registry::save_then_stop(cx, || stopped = true));
    assert!(stopped);
}
