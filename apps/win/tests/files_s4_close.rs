use super::files_w5_kit;

use files_w5_kit::*;
use gpui::{AppContext, Entity, TestAppContext, VisualTestContext};
use orrery_win::app::root::Root;
use orrery_win::boot::args::StartOpts;
use orrery_win::features::files::{EditNote, FilesView, registry};
use orrery_win::features::workspace::layout::TabId;
use orrery_win::vm::channels::{ChannelHub, Channels, publish};
use orrery_win::vm::fixture::FixtureSource;
use orrery_win::vm::layouts::SavedLayout;
use orrery_win::vm::model::VmModel;
use orrery_win::vm::pane_input::DevPaneInput;
use orrery_win::vm::prefs_store;
use orrery_win::vm::services::Services;
use orrery_win::window::main_win::install_globals;
use serde_json::{Value, json};
use std::sync::Arc;

fn boot<'a>(auto: &'static str, cx: &'a mut TestAppContext) -> (Arc<Disk>, Entity<Root>, &'a mut VisualTestContext) {
    let disk = Arc::new(Disk::default());
    disk.put("/r/a.rs", "one\n");
    disk.put("/r/b.rs", "two\n");
    disk.put("/q/c.rs", "three\n");
    let hub: Arc<dyn Channels> = disk.clone();
    cx.update(|cx| install_globals(&StartOpts { prefs: false, ..Default::default() }, false, cx));
    cx.update(|cx| cx.set_global(ChannelHub(hub)));
    let vm = cx.new(|cx| VmModel::start(Box::new(FixtureSource::new()), false, cx));
    cx.run_until_parked();
    let services = Services::with_input(Arc::new(DevPaneInput::default()));
    let (root, cx) = cx.add_window_view(move |window, cx| Root::new(vm, services, window, cx));
    cx.run_until_parked();
    cx.update(|_, cx| prefs_store::update(cx, |p| p.set_choice("autoSave", auto)));
    (disk, root, cx)
}

fn open(root: &Entity<Root>, dir: &str, path: &str, cx: &mut VisualTestContext) -> (TabId, Entity<FilesView>) {
    let ws = root.read_with(cx, |r, _| r.workspace().clone());
    cx.update(|window, cx| ws.update(cx, |w, cx| w.open_file(dir, path, None, window, cx)));
    paint(cx);
    let id = ws.read_with(cx, |w, _| w.layout().active_tab().map(|t| t.id)).expect("tab");
    let view = cx.update(|_, cx| registry::for_root(dir, cx)).expect("files view");
    (id, view)
}

fn dirty(root: &Entity<Root>, dir: &str, path: &str, cx: &mut VisualTestContext) -> (TabId, Entity<FilesView>) {
    let (id, view) = open(root, dir, path, cx);
    start_edit(&view, cx);
    type_text(&view, "x", cx);
    (id, view)
}

fn close(root: &Entity<Root>, id: TabId, cx: &mut VisualTestContext) {
    let ws = root.read_with(cx, |r, _| r.workspace().clone());
    cx.update(|window, cx| ws.update(cx, |w, cx| w.close_tab(id, window, cx)));
    paint(cx);
}

fn has(root: &Entity<Root>, id: TabId, cx: &mut VisualTestContext) -> bool {
    root.read_with(cx, |r, cx| r.workspace().read(cx).layout().tab_ids().any(|t| t == id))
}

fn reported(disk: &Disk) -> Option<Vec<Value>> {
    disk.full.lock().iter().rev().find(|(c, _)| c == "ccm:editor-dirty").map(|(_, a)| a.clone())
}

fn replies(disk: &Disk) -> Vec<Vec<Value>> {
    disk.full.lock().iter().filter(|(c, _)| c == "ccm:editor-save-reply").map(|(_, a)| a.clone()).collect()
}

#[gpui::test]
fn closing_a_dirty_tab_asks_and_cancel_keeps_it(cx: &mut TestAppContext) {
    let (disk, root, cx) = boot("off", cx);
    let (other, _) = open(&root, "/q", "/q/c.rs", cx);
    let (id, view) = dirty(&root, "/r", "/r/a.rs", cx);
    close(&root, id, cx);
    close(&root, id, cx);
    assert!(has(&root, id, cx) && has(&root, other, cx));
    assert!(cx.debug_bounds("files-leave").is_some());
    view.update(cx, |v, cx| v.leave_cancel(cx));
    paint(cx);
    assert!(has(&root, id, cx));
    assert!(view.read_with(cx, |v, _| v.is_dirty()));
    assert!(disk.calls("ccm:file-write").is_empty());
}

#[gpui::test]
fn discard_closes_the_tab_without_writing(cx: &mut TestAppContext) {
    let (disk, root, cx) = boot("off", cx);
    let (id, view) = dirty(&root, "/r", "/r/a.rs", cx);
    close(&root, id, cx);
    view.update(cx, |v, cx| v.leave_discard(cx));
    paint(cx);
    assert!(!has(&root, id, cx));
    assert_eq!(disk.text("/r/a.rs").as_deref(), Some("one\n"));
}

#[gpui::test]
fn save_writes_then_closes_the_tab(cx: &mut TestAppContext) {
    let (disk, root, cx) = boot("off", cx);
    let (id, view) = dirty(&root, "/r", "/r/a.rs", cx);
    close(&root, id, cx);
    view.update(cx, |v, cx| v.leave_save(cx));
    paint(cx);
    assert!(!has(&root, id, cx));
    assert_eq!(disk.text("/r/a.rs").as_deref(), Some("xone\n"));
}

#[gpui::test]
fn with_auto_save_the_tab_closes_once_saved(cx: &mut TestAppContext) {
    let (disk, root, cx) = boot("afterDelay", cx);
    let (other, _) = open(&root, "/q", "/q/c.rs", cx);
    let (id, _) = dirty(&root, "/r", "/r/a.rs", cx);
    close(&root, id, cx);
    assert!(!has(&root, id, cx));
    assert!(has(&root, other, cx));
    assert_eq!(disk.text("/r/a.rs").as_deref(), Some("xone\n"));
}

#[gpui::test]
fn with_auto_save_a_conflict_keeps_the_tab_and_shows_why(cx: &mut TestAppContext) {
    let (disk, root, cx) = boot("afterDelay", cx);
    let (id, view) = dirty(&root, "/r", "/r/a.rs", cx);
    disk.put("/r/a.rs", "theirs\n");
    close(&root, id, cx);
    assert!(has(&root, id, cx));
    assert!(view.read_with(cx, |v, _| matches!(v.edit_note(), Some(EditNote::Conflict(_)))));
    assert!(cx.debug_bounds("files-conflict").is_some() && cx.debug_bounds("files-leave").is_some());
    assert_eq!(disk.text("/r/a.rs").as_deref(), Some("theirs\n"));
}

#[gpui::test]
fn a_late_save_closes_only_the_tab_that_asked(cx: &mut TestAppContext) {
    let (disk, root, cx) = boot("afterDelay", cx);
    let (id, _) = dirty(&root, "/r", "/r/a.rs", cx);
    let ws = root.read_with(cx, |r, _| r.workspace().clone());
    cx.update(|window, cx| {
        ws.update(cx, |w, cx| {
            w.close_tab(id, window, cx);
            w.open_file("/q", "/q/c.rs", None, window, cx);
        });
    });
    let other = ws.read_with(cx, |w, _| w.layout().active_tab().map(|t| t.id)).expect("tab");
    paint(cx);
    assert!(!has(&root, id, cx));
    assert!(has(&root, other, cx));
    assert_eq!(disk.text("/r/a.rs").as_deref(), Some("xone\n"));
}

#[gpui::test]
fn opening_another_file_drops_the_pending_close(cx: &mut TestAppContext) {
    let (_disk, root, cx) = boot("off", cx);
    let (id, view) = dirty(&root, "/r", "/r/a.rs", cx);
    close(&root, id, cx);
    view.update(cx, |v, cx| v.open_file("/r/b.rs", None, cx));
    view.update(cx, |v, cx| v.leave_discard(cx));
    paint(cx);
    assert!(has(&root, id, cx));
}

#[gpui::test]
fn restoring_a_layout_asks_before_dropping_a_dirty_view(cx: &mut TestAppContext) {
    let (_disk, root, cx) = boot("off", cx);
    let (id, view) = dirty(&root, "/r", "/r/a.rs", cx);
    let ws = root.read_with(cx, |r, _| r.workspace().clone());
    cx.update(|window, cx| ws.update(cx, |w, cx| w.restore_layout(&SavedLayout::default(), window, cx)));
    paint(cx);
    assert!(has(&root, id, cx));
    assert!(view.read_with(cx, |v, _| v.pending_leave().is_some()));
    view.update(cx, |v, cx| v.leave_discard(cx));
    paint(cx);
    assert!(!has(&root, id, cx));
}

#[gpui::test]
fn the_core_hears_dirty_files_and_their_end(cx: &mut TestAppContext) {
    let (disk, root, cx) = boot("off", cx);
    let (id, view) = dirty(&root, "/r", "/r/a.rs", cx);
    assert_eq!(reported(&disk), Some(vec![json!([{"path": "/r/a.rs", "name": "a.rs"}]), json!(false)]));
    close(&root, id, cx);
    view.update(cx, |v, cx| v.leave_discard(cx));
    drop(view);
    paint(cx);
    assert_eq!(reported(&disk), Some(vec![json!([]), json!(false)]));
}

#[gpui::test]
fn a_save_all_request_writes_every_dirty_file_and_answers(cx: &mut TestAppContext) {
    let (disk, root, cx) = boot("off", cx);
    dirty(&root, "/r", "/r/a.rs", cx);
    dirty(&root, "/q", "/q/c.rs", cx);
    cx.update(|_, cx| publish("ccm:editor-save-all", json!(7), cx));
    paint(cx);
    assert_eq!(replies(&disk), vec![vec![json!(7), json!(true)]]);
    assert_eq!(disk.text("/r/a.rs").as_deref(), Some("xone\n"));
    assert_eq!(disk.text("/q/c.rs").as_deref(), Some("xthree\n"));
}

#[gpui::test]
fn a_save_all_request_that_hits_a_conflict_answers_no(cx: &mut TestAppContext) {
    let (disk, root, cx) = boot("off", cx);
    dirty(&root, "/r", "/r/a.rs", cx);
    disk.put("/r/a.rs", "theirs\n");
    cx.update(|_, cx| publish("ccm:editor-save-all", json!(8), cx));
    paint(cx);
    assert_eq!(replies(&disk), vec![vec![json!(8), json!(false)]]);
    assert_eq!(disk.text("/r/a.rs").as_deref(), Some("theirs\n"));
}
