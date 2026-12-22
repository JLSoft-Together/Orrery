use super::files_w5_kit;

use files_w5_kit::*;
use gpui::{TestAppContext, VisualTestContext};
use orrery_win::features::files::{Confirm, EditNote, Leave};
use orrery_win::vm::channels::publish;
use serde_json::json;
use std::time::Duration;

fn changed(cx: &mut VisualTestContext) {
    cx.update(|_, cx| publish("ccm:preview-changed", json!({"root": "/r", "tokens": [], "paths": ["/r/a.rs"]}), cx));
    cx.run_until_parked();
}

fn wait(cx: &mut VisualTestContext, ms: u64) {
    cx.executor().advance_clock(Duration::from_millis(ms));
    cx.run_until_parked();
}

fn note(view: &gpui::Entity<orrery_win::features::files::FilesView>, cx: &mut VisualTestContext) -> Option<EditNote> {
    view.read_with(cx, |v, _| v.edit_note().cloned())
}

#[gpui::test]
fn transient_read_failure_retries_once_before_gone(cx: &mut TestAppContext) {
    let (disk, view, cx) = world(cx);
    start_edit(&view, cx);
    let reads = disk.calls("ccm:read-file").len();
    *disk.flaky_reads.lock() = 1;
    changed(cx);
    assert_eq!(note(&view, cx), None);
    wait(cx, 400);
    assert_eq!(note(&view, cx), None);
    assert_eq!(disk.calls("ccm:read-file").len() - reads, 2);

    let saved = disk.files.lock().remove("/r/a.rs").expect("file");
    changed(cx);
    assert_eq!(note(&view, cx), None);
    wait(cx, 400);
    assert_eq!(note(&view, cx), Some(EditNote::Gone));

    disk.files.lock().insert("/r/a.rs".into(), saved);
    changed(cx);
    assert_eq!(note(&view, cx), None);
}

#[gpui::test]
fn gone_file_is_recreated_by_save_again(cx: &mut TestAppContext) {
    let (disk, view, cx) = world(cx);
    start_edit(&view, cx);
    type_text(&view, "mine ", cx);
    disk.files.lock().remove("/r/a.rs");
    changed(cx);
    wait(cx, 400);
    assert_eq!(note(&view, cx), Some(EditNote::Gone));
    view.update(cx, |v, cx| v.save(cx));
    cx.run_until_parked();
    assert_eq!(disk.calls("ccm:create-entry").len(), 1);
    let w = disk.calls("ccm:file-write");
    assert_eq!(w.len(), 1);
    assert!(w[0].get("expectedMtime").is_none());
    assert_eq!(disk.text("/r/a.rs").as_deref(), Some("mine pub struct A;\nfn main() {}\n"));
    assert!(view.read_with(cx, |v, _| !v.is_dirty() && v.edit_note().is_none()));
}

#[gpui::test]
fn clean_gone_file_can_also_be_recreated(cx: &mut TestAppContext) {
    let (disk, view, cx) = world(cx);
    start_edit(&view, cx);
    disk.files.lock().remove("/r/a.rs");
    changed(cx);
    wait(cx, 400);
    view.update(cx, |v, cx| v.save(cx));
    cx.run_until_parked();
    assert_eq!(disk.text("/r/a.rs").as_deref(), Some("pub struct A;\nfn main() {}\n"));
    assert_eq!(note(&view, cx), None);
}

#[gpui::test]
fn conflict_choices_need_a_confirm_and_can_be_cancelled(cx: &mut TestAppContext) {
    let (disk, view, cx) = world(cx);
    start_edit(&view, cx);
    type_text(&view, "mine ", cx);
    disk.put("/r/a.rs", "theirs\n");
    view.update(cx, |v, cx| v.save(cx));
    cx.run_until_parked();
    view.update(cx, |v, cx| v.conflict_keep(cx));
    assert!(matches!(view.read_with(cx, |v, _| v.edit_confirm()), Some(Confirm::Keep(_))));
    paint(cx);
    assert!(cx.debug_bounds("files-confirm").is_some());
    view.update(cx, |v, cx| v.confirm_cancel(cx));
    cx.run_until_parked();
    assert_eq!(view.read_with(cx, |v, _| v.edit_confirm()), None);
    assert!(matches!(note(&view, cx), Some(EditNote::Conflict(_))));
    assert_eq!(disk.calls("ccm:file-write").len(), 1);
    assert_eq!(disk.text("/r/a.rs").as_deref(), Some("theirs\n"));
}

#[gpui::test]
fn leave_save_blocked_by_a_conflict_says_so(cx: &mut TestAppContext) {
    let (disk, view, cx) = world(cx);
    start_edit(&view, cx);
    type_text(&view, "mine ", cx);
    disk.put("/r/a.rs", "theirs\n");
    view.update(cx, |v, cx| v.save(cx));
    cx.run_until_parked();
    view.update(cx, |v, cx| v.open_file("/r/b.txt", None, cx));
    assert_eq!(view.read_with(cx, |v, _| v.pending_leave().cloned()), Some(Leave::Open("/r/b.txt".into(), None)));
    let writes = disk.calls("ccm:file-write").len();
    view.update(cx, |v, cx| v.leave_save(cx));
    cx.run_until_parked();
    assert!(view.read_with(cx, |v, _| v.leave_blocked()));
    assert_eq!(disk.calls("ccm:file-write").len(), writes);
    assert!(view.read_with(cx, |v, _| v.is_editing()));
    view.update(cx, |v, cx| v.leave_cancel(cx));
    assert!(view.read_with(cx, |v, _| !v.leave_blocked()));
}

#[gpui::test]
fn minimap_is_debounced_and_computed_off_the_keystroke(cx: &mut TestAppContext) {
    let (_disk, view, cx) = world(cx);
    start_edit(&view, cx);
    let before = view.read_with(cx, |v, _| v.edit_minimap_len()).expect("mini");
    type_text(&view, "a\nb\nc\n", cx);
    assert_eq!(view.read_with(cx, |v, _| v.edit_minimap_len()), Some(before));
    wait(cx, 450);
    assert_eq!(view.read_with(cx, |v, _| v.edit_minimap_len()), Some(before + 3));
}

#[gpui::test]
fn trashing_a_dirty_open_file_is_refused(cx: &mut TestAppContext) {
    let (disk, view, cx) = world(cx);
    start_edit(&view, cx);
    type_text(&view, "x", cx);
    view.update(cx, |v, cx| v.start_trash("/r/a.rs", false, cx));
    assert_eq!(view.read_with(cx, |v, _| v.entry_error()), Some("files.entry.dirty"));
    view.update(cx, |v, cx| v.confirm_trash(cx));
    cx.run_until_parked();
    assert!(disk.calls("ccm:trash-entry").is_empty());
    assert!(disk.text("/r/a.rs").is_some());
}

#[gpui::test]
fn recreate_never_overwrites_a_file_someone_else_made(cx: &mut TestAppContext) {
    let (disk, view, cx) = world(cx);
    start_edit(&view, cx);
    type_text(&view, "mine ", cx);
    disk.files.lock().remove("/r/a.rs");
    changed(cx);
    wait(cx, 400);
    assert_eq!(note(&view, cx), Some(EditNote::Gone));
    disk.put("/r/a.rs", "other\n");
    view.update(cx, |v, cx| v.save(cx));
    cx.run_until_parked();
    assert!(disk.calls("ccm:file-write").is_empty());
    assert_eq!(disk.text("/r/a.rs").as_deref(), Some("other\n"));
    assert!(matches!(note(&view, cx), Some(EditNote::Conflict(_))));
    assert!(view.read_with(cx, |v, _| v.is_dirty()));
    view.update(cx, |v, cx| v.conflict_keep(cx));
    view.update(cx, |v, cx| v.confirm_accept(cx));
    cx.run_until_parked();
    assert_eq!(disk.text("/r/a.rs").as_deref(), Some("mine pub struct A;\nfn main() {}\n"));
}
