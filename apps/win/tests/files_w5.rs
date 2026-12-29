use super::files_w5_kit;

use files_w5_kit::*;
use gpui::TestAppContext;
use orrery_win::features::files::{Confirm, EditNote, EntryOp, Leave, Viewer};
use orrery_win::vm::channels::publish;
use serde_json::json;
use std::sync::Arc;

#[gpui::test]
fn edit_dirty_and_save_use_the_mtime_guard(cx: &mut TestAppContext) {
    let (disk, view, cx) = world(cx);
    assert_eq!(view.read_with(cx, |v, _| v.viewer().clone()), Viewer::Text);
    start_edit(&view, cx);
    assert!(view.read_with(cx, |v, _| v.is_editing() && !v.is_dirty()));
    type_text(&view, "x", cx);
    assert!(view.read_with(cx, |v, _| v.is_dirty()));
    let mtime = disk.files.lock()["/r/a.rs"].1;
    view.update(cx, |v, cx| v.save(cx));
    cx.run_until_parked();
    let w = disk.calls("ccm:file-write");
    assert_eq!(w.len(), 1);
    assert_eq!(w[0]["expectedMtime"].as_f64(), Some(mtime));
    assert_eq!(disk.text("/r/a.rs").as_deref(), Some("xpub struct A;\nfn main() {}\n"));
    assert!(view.read_with(cx, |v, _| !v.is_dirty() && v.edit_note().is_none()));
}

#[gpui::test]
fn keyboard_save_and_edit_keys(cx: &mut TestAppContext) {
    let (disk, view, cx) = world(cx);
    let h = view.read_with(cx, gpui::Focusable::focus_handle);
    cx.update(|window, cx| window.focus(&h, cx));
    cx.simulate_keystrokes("e");
    cx.run_until_parked();
    paint(cx);
    assert!(view.read_with(cx, |v, _| v.is_editing()));
    type_text(&view, "k", cx);
    cx.simulate_keystrokes("secondary-s");
    cx.run_until_parked();
    assert_eq!(disk.calls("ccm:file-write").len(), 1);
    assert!(disk.text("/r/a.rs").is_some_and(|t| t.starts_with('k')));
}

#[gpui::test]
fn disk_change_reloads_when_clean_and_conflicts_when_dirty(cx: &mut TestAppContext) {
    let (disk, view, cx) = world(cx);
    start_edit(&view, cx);
    disk.put("/r/a.rs", "fresh\n");
    cx.update(|_, cx| publish("ccm:preview-changed", json!({"root": "/r", "tokens": [], "paths": ["/r/a.rs"]}), cx));
    cx.run_until_parked();
    assert_eq!(view.read_with(cx, |v, cx| v.edit_text(cx)).as_deref(), Some("fresh\n"));
    assert!(view.read_with(cx, |v, _| !v.is_dirty() && v.edit_note().is_none()));

    type_text(&view, "mine ", cx);
    disk.put("/r/a.rs", "theirs\n");
    cx.update(|_, cx| publish("ccm:preview-changed", json!({"root": "/r", "tokens": [], "paths": ["/r/a.rs"]}), cx));
    cx.run_until_parked();
    assert!(matches!(view.read_with(cx, |v, _| v.edit_note().cloned()), Some(EditNote::Conflict(_))));
    assert_eq!(view.read_with(cx, |v, cx| v.edit_text(cx)).as_deref(), Some("mine fresh\n"));
    view.update(cx, |v, cx| v.save(cx));
    cx.run_until_parked();
    assert!(disk.calls("ccm:file-write").is_empty());

    view.update(cx, |v, cx| v.conflict_keep(cx));
    cx.run_until_parked();
    assert!(disk.calls("ccm:file-write").is_empty());
    view.update(cx, |v, cx| v.confirm_accept(cx));
    cx.run_until_parked();
    assert_eq!(disk.text("/r/a.rs").as_deref(), Some("mine fresh\n"));
    assert!(view.read_with(cx, |v, _| !v.is_dirty() && v.edit_note().is_none()));
}

#[gpui::test]
fn save_conflict_from_the_core_and_reload_choice(cx: &mut TestAppContext) {
    let (disk, view, cx) = world(cx);
    start_edit(&view, cx);
    type_text(&view, "mine ", cx);
    disk.put("/r/a.rs", "theirs\n");
    view.update(cx, |v, cx| v.save(cx));
    cx.run_until_parked();
    assert!(matches!(view.read_with(cx, |v, _| v.edit_note().cloned()), Some(EditNote::Conflict(_))));
    view.update(cx, |v, cx| v.conflict_reload(cx));
    cx.run_until_parked();
    assert_eq!(view.read_with(cx, |v, _| v.edit_confirm()), Some(Confirm::Reload));
    assert!(view.read_with(cx, |v, cx| v.edit_text(cx)).is_some_and(|t| t.starts_with("mine ")));
    view.update(cx, |v, cx| v.confirm_accept(cx));
    cx.run_until_parked();
    assert_eq!(view.read_with(cx, |v, cx| v.edit_text(cx)).as_deref(), Some("theirs\n"));
    assert!(view.read_with(cx, |v, _| !v.is_dirty() && v.edit_note().is_none()));
}

#[gpui::test]
fn failed_save_keeps_the_buffer_dirty_with_a_reason(cx: &mut TestAppContext) {
    let (disk, view, cx) = world(cx);
    start_edit(&view, cx);
    type_text(&view, "x", cx);
    *disk.deny_write.lock() = true;
    view.update(cx, |v, cx| v.save(cx));
    cx.run_until_parked();
    assert!(view.read_with(cx, |v, _| v.is_dirty()));
    assert_eq!(view.read_with(cx, |v, _| v.edit_note().cloned()), Some(EditNote::Failed("files.edit.err.denied")));
    type_text(&view, "y", cx);
    assert!(view.read_with(cx, |v, _| v.edit_note().is_none()));
}

#[gpui::test]
fn non_utf8_and_missing_cores_block_editing(cx: &mut TestAppContext) {
    let disk = Arc::new(Disk::default());
    disk.put("/r/bad.txt", "a\u{fffd}b");
    let (view, cx) = setup(&disk, cx);
    view.update(cx, |v, cx| v.open_file("/r/bad.txt", None, cx));
    cx.run_until_parked();
    start_edit(&view, cx);
    assert!(view.read_with(cx, |v, _| !v.is_editing() && v.edit_block_key() == Some("files.edit.block.encoding")));
}

#[gpui::test]
fn leaving_a_dirty_file_asks_first(cx: &mut TestAppContext) {
    let (disk, view, cx) = world(cx);
    start_edit(&view, cx);
    type_text(&view, "x", cx);
    view.update(cx, |v, cx| v.open_file("/r/b.txt", None, cx));
    cx.run_until_parked();
    assert_eq!(view.read_with(cx, |v, _| v.pending_leave().cloned()), Some(Leave::Open("/r/b.txt".into(), None)));
    assert_eq!(view.read_with(cx, |v, _| v.open_path().map(str::to_owned)).as_deref(), Some("/r/a.rs"));
    view.update(cx, |v, cx| v.leave_cancel(cx));
    assert!(view.read_with(cx, |v, _| v.pending_leave().is_none() && v.is_dirty()));
    view.update(cx, |v, cx| v.open_file("/r/b.txt", None, cx));
    view.update(cx, |v, cx| v.leave_save(cx));
    cx.run_until_parked();
    assert!(disk.text("/r/a.rs").is_some_and(|t| t.starts_with('x')));
    assert_eq!(view.read_with(cx, |v, _| (v.is_editing(), v.open_path().map(str::to_owned))), (false, Some("/r/b.txt".into())));
    start_edit(&view, cx);
    type_text(&view, "z", cx);
    view.update(cx, |v, cx| v.open_file("/r/a.rs", None, cx));
    view.update(cx, |v, cx| v.leave_discard(cx));
    cx.run_until_parked();
    assert_eq!(disk.text("/r/b.txt").as_deref(), Some("bee\n"));
    assert_eq!(view.read_with(cx, |v, _| (v.is_editing(), v.open_path().map(str::to_owned))), (false, Some("/r/a.rs".into())));
}

#[gpui::test]
fn done_returns_to_the_viewer_with_saved_text(cx: &mut TestAppContext) {
    let (_disk, view, cx) = world(cx);
    start_edit(&view, cx);
    type_text(&view, "q", cx);
    view.update(cx, |v, cx| v.save(cx));
    cx.run_until_parked();
    view.update(cx, |v, cx| v.finish_edit(cx));
    cx.run_until_parked();
    assert!(view.read_with(cx, |v, _| !v.is_editing() && v.viewer() == &Viewer::Text && v.line_count() == 3));
}

#[gpui::test]
fn create_rename_and_trash_go_through_the_core(cx: &mut TestAppContext) {
    let (disk, view, cx) = world(cx);
    view.update(cx, |v, cx| v.start_new(false, None, cx));
    assert!(view.read_with(cx, |v, _| matches!(v.entry_op(), Some(EntryOp::New { dir: false, .. }))));
    view.read_with(cx, |v, _| v.entry_input().clone()).update(cx, |i, cx| i.set_text("a/b", cx));
    view.update(cx, |v, cx| v.commit_entry(cx));
    cx.run_until_parked();
    assert_eq!(view.read_with(cx, |v, _| v.entry_error()), Some("files.entry.bad.separator"));
    assert!(disk.calls("ccm:create-entry").is_empty());

    view.read_with(cx, |v, _| v.entry_input().clone()).update(cx, |i, cx| i.set_text("new.rs", cx));
    view.update(cx, |v, cx| v.commit_entry(cx));
    cx.run_until_parked();
    assert_eq!(disk.calls("ccm:create-entry")[0], json!({"root": "/r", "parent": "/r", "name": "new.rs", "kind": "file"}));
    assert_eq!(view.read_with(cx, |v, _| v.open_path().map(|p| p.replace('\\', "/"))).as_deref(), Some("/r/new.rs"));
    assert!(view.read_with(cx, |v, _| v.tree_rows().iter().any(|r| r.entry.name == "new.rs")));

    view.update(cx, |v, cx| v.start_new(false, None, cx));
    view.read_with(cx, |v, _| v.entry_input().clone()).update(cx, |i, cx| i.set_text("new.rs", cx));
    view.update(cx, |v, cx| v.commit_entry(cx));
    cx.run_until_parked();
    assert_eq!(view.read_with(cx, |v, _| v.entry_error()), Some("files.entry.err.exists"));
    view.update(cx, |v, cx| v.cancel_entry(cx));

    view.update(cx, |v, cx| v.start_rename("/r/b.txt", false, cx));
    view.read_with(cx, |v, _| v.entry_input().clone()).update(cx, |i, cx| i.set_text("c.txt", cx));
    view.update(cx, |v, cx| v.commit_entry(cx));
    cx.run_until_parked();
    assert!(disk.text("/r/c.txt").is_some() && disk.text("/r/b.txt").is_none());
    assert!(view.read_with(cx, |v, _| v.tree_rows().iter().any(|r| r.entry.name == "c.txt") && !v.tree_rows().iter().any(|r| r.entry.name == "b.txt")));

    view.update(cx, |v, cx| v.start_trash("/r/new.rs", false, cx));
    assert!(view.read_with(cx, |v, _| v.entry_trash().is_some()));
    view.update(cx, |v, cx| v.confirm_trash(cx));
    cx.run_until_parked();
    assert!(disk.text("/r/new.rs").is_none());
    assert_eq!(view.read_with(cx, |v, _| (v.open_path().map(str::to_owned), v.viewer().clone())), (None, Viewer::None));
    assert!(view.read_with(cx, |v, _| !v.tree_rows().iter().any(|r| r.entry.name == "new.rs")));
    assert_eq!(disk.calls("ccm:trash-entry").len(), 1);
}

#[gpui::test]
fn renaming_a_dirty_open_file_is_refused(cx: &mut TestAppContext) {
    let (disk, view, cx) = world(cx);
    start_edit(&view, cx);
    type_text(&view, "x", cx);
    view.update(cx, |v, cx| v.start_rename("/r/a.rs", false, cx));
    assert_eq!(view.read_with(cx, |v, _| v.entry_error()), Some("files.entry.dirty"));
    view.update(cx, |v, cx| v.commit_entry(cx));
    cx.run_until_parked();
    assert!(disk.calls("ccm:rename-entry").is_empty());
}

#[gpui::test]
fn context_menu_opens_and_closes(cx: &mut TestAppContext) {
    let (_disk, view, cx) = world(cx);
    view.update(cx, |v, cx| v.open_entry_menu(gpui::point(gpui::px(40.0), gpui::px(60.0)), "/r/a.rs", false, cx));
    paint(cx);
    assert!(view.read_with(cx, |v, _| v.entry_menu().is_some()));
    assert!(cx.debug_bounds("files-m-reveal").is_some());
    view.update(cx, |v, cx| v.close_entry_menu(cx));
    paint(cx);
    assert!(view.read_with(cx, |v, _| v.entry_menu().is_none()));
}

