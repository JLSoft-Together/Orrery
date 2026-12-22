use super::files_drafts_kit;
use super::files_w5_kit;

use files_drafts_kit::*;
use files_w5_kit::*;
use gpui::{AppContext, Entity, EntityInputHandler, TestAppContext, VisualTestContext};
use orrery_win::features::files::{Compare, DraftList, EditNote, FilesView, registry};
use orrery_win::vm::channels::publish;
use orrery_win::vm::files::LocalFileSource;
use orrery_win::vm::prefs_store;
use orrery_win::vm::share::{self, MemoryShare};
use std::sync::Arc;
use std::sync::atomic::Ordering;
use std::time::{Duration, Instant};

const ORIGINAL: &str = "pub struct A;\nfn main() {}\n";

#[gpui::test]
fn typing_writes_one_draft_after_a_pause_and_saving_removes_it(cx: &mut TestAppContext) {
    let (disk, store, view, cx) = drafting("off", cx);
    type_text(&view, "x", cx);
    wait(1_000, cx);
    type_text(&view, "y", cx);
    wait(1_900, cx);
    assert!(store.drafts.lock().is_empty());
    wait(200, cx);
    assert_eq!(store.count("ccm:draft-write"), 1);
    assert_eq!(store.texts(), vec![format!("xy{ORIGINAL}")]);
    assert_eq!(disk.text("/r/a.rs"), Some(ORIGINAL.into()));
    view.update(cx, |v, cx| v.save(cx));
    paint(cx);
    assert!(store.texts().is_empty());
    assert!(view.read_with(cx, |v, _| v.draft_offer().is_none()));
}

#[gpui::test]
fn typing_without_a_pause_still_writes_within_the_cap(cx: &mut TestAppContext) {
    let (_, store, view, cx) = drafting("off", cx);
    for _ in 0..11 {
        type_text(&view, "x", cx);
        wait(1_000, cx);
    }
    assert_eq!(store.count("ccm:draft-write"), 1);
}

#[gpui::test]
fn text_back_to_the_original_or_discarded_leaves_no_draft(cx: &mut TestAppContext) {
    let (_, store, view, cx) = drafting("off", cx);
    type_text(&view, "x", cx);
    wait(2_100, cx);
    assert_eq!(store.texts().len(), 1);
    let editor = view.read_with(cx, |v, _| v.editor().cloned()).expect("editor");
    cx.update(|window, app| editor.update(app, |e, cx| e.replace_text_in_range(Some(0..1), "", window, cx)));
    wait(2_100, cx);
    assert!(store.texts().is_empty());
    type_text(&view, "z", cx);
    wait(2_100, cx);
    assert_eq!(store.texts().len(), 1);
    view.update(cx, |v, cx| v.finish_edit(cx));
    view.update(cx, |v, cx| v.leave_discard(cx));
    paint(cx);
    assert!(store.texts().is_empty());
    assert!(view.read_with(cx, |v, _| v.draft_offer().is_none()));
}

#[gpui::test]
fn composing_text_is_written_only_after_the_commit(cx: &mut TestAppContext) {
    let (_, store, view, cx) = drafting("off", cx);
    let editor = view.read_with(cx, |v, _| v.editor().cloned()).expect("editor");
    cx.update(|window, app| editor.update(app, |e, cx| e.replace_and_mark_text_in_range(None, "tie", None, window, cx)));
    wait(12_000, cx);
    assert_eq!(store.count("ccm:draft-write"), 0);
    cx.update(|window, app| editor.update(app, |e, cx| e.replace_text_in_range(None, "tiê", window, cx)));
    wait(2_100, cx);
    assert_eq!(store.texts(), vec![format!("tiê{ORIGINAL}")]);
}

#[gpui::test]
fn reopening_offers_the_draft_and_never_restores_by_itself(cx: &mut TestAppContext) {
    let (disk, store, view, cx) = seeded(ORIGINAL, "typed before the crash\n", cx);
    assert!(view.read_with(cx, |v, _| v.draft_offer().is_some_and(|d| !d.changed)));
    assert!(!view.read_with(cx, |v, _| v.is_editing()));
    view.update(cx, |v, cx| v.draft_toggle_compare(cx));
    paint(cx);
    assert!(view.read_with(cx, |v, _| matches!(v.draft_compare(), Some(Compare::Ready(_)))));
    view.update(cx, |v, cx| v.draft_restore(cx));
    paint(cx);
    paint(cx);
    assert!(view.read_with(cx, |v, _| v.is_dirty()));
    assert_eq!(view.read_with(cx, |v, cx| v.edit_text(cx)).as_deref(), Some("typed before the crash\n"));
    assert_eq!(disk.text("/r/a.rs"), Some(ORIGINAL.into()));
    assert!(view.read_with(cx, |v, _| v.draft_offer().is_none() && v.edit_note().is_none()));
    wait(2_100, cx);
    assert_eq!(store.texts(), vec!["typed before the crash\n".to_owned()]);
    assert_ne!(store.owners(), vec![SEED.to_owned()]);
    view.update(cx, |v, cx| v.save(cx));
    paint(cx);
    assert_eq!(disk.text("/r/a.rs").as_deref(), Some("typed before the crash\n"));
    assert!(store.texts().is_empty());
}

#[gpui::test]
fn a_draft_for_a_file_that_changed_restores_into_a_conflict(cx: &mut TestAppContext) {
    let (disk, store, view, cx) = seeded("older text\n", "my draft\n", cx);
    mode("afterDelay", cx);
    assert!(view.read_with(cx, |v, _| v.draft_offer().is_some_and(|d| d.changed)));
    view.update(cx, |v, cx| v.draft_restore(cx));
    paint(cx);
    paint(cx);
    wait(6_000, cx);
    assert_eq!(writes(&disk), 0);
    assert_eq!(disk.text("/r/a.rs"), Some(ORIGINAL.into()));
    assert!(view.read_with(cx, |v, _| v.is_dirty() && matches!(v.edit_note(), Some(EditNote::Conflict(_)))));
    assert_eq!(store.texts(), vec!["my draft\n".to_owned()]);
}

#[gpui::test]
fn discarding_the_offer_takes_two_clicks(cx: &mut TestAppContext) {
    let (_, store, view, cx) = seeded(ORIGINAL, "draft\n", cx);
    view.update(cx, |v, cx| v.draft_discard(cx));
    paint(cx);
    assert_eq!(store.texts().len(), 1);
    view.update(cx, |v, cx| v.draft_discard(cx));
    paint(cx);
    assert!(store.texts().is_empty());
    assert!(view.read_with(cx, |v, _| v.draft_offer().is_none()));
}

#[gpui::test]
fn secret_files_get_no_draft(cx: &mut TestAppContext) {
    let (disk, store, view, cx) = drafting("off", cx);
    view.update(cx, |v, cx| v.finish_edit(cx));
    for name in ["/r/.env", "/r/id_rsa", "/r/upload.keystore"] {
        disk.put(name, "A=1\n");
        view.update(cx, |v, cx| v.open_file(name, None, cx));
        paint(cx);
        start_edit(&view, cx);
        type_text(&view, "x", cx);
        wait(2_100, cx);
        assert!(view.read_with(cx, |v, _| v.is_dirty()), "{name}");
        assert_eq!(store.count("ccm:draft-write"), 0, "{name}");
        paint(cx);
        assert!(cx.debug_bounds("files-draft-off").is_some(), "{name}");
        view.update(cx, |v, cx| v.finish_edit(cx));
        view.update(cx, |v, cx| v.leave_discard(cx));
        paint(cx);
    }
}

#[gpui::test]
fn a_second_view_of_the_file_leaves_the_live_draft_alone(cx: &mut TestAppContext) {
    let (_, store, view, cx) = drafting("off", cx);
    type_text(&view, "x", cx);
    wait(2_100, cx);
    let other = cx.update(|_, cx| cx.new(|cx| FilesView::new("/r".into(), Arc::new(LocalFileSource), cx)));
    other.update(cx, |v, cx| v.open_file("/r/a.rs", None, cx));
    paint(cx);
    assert!(other.read_with(cx, |v, _| v.draft_offer().is_none()));
    other.update(cx, |v, cx| v.begin_edit(cx));
    paint(cx);
    type_text(&other, "y", cx);
    wait(2_100, cx);
    assert_eq!(store.texts().len(), 2);
    other.update(cx, |v, cx| v.save(cx));
    paint(cx);
    assert_eq!(store.texts(), vec![format!("x{ORIGINAL}")]);
}

#[gpui::test]
fn exit_without_a_clean_close_writes_the_draft(cx: &mut TestAppContext) {
    let (disk, store, view, cx) = drafting("off", cx);
    cx.update(|_, cx| registry::register(&view, cx));
    type_text(&view, "x", cx);
    cx.update(|_, cx| registry::save_then_stop(cx, || {}));
    assert_eq!(store.texts(), vec![format!("x{ORIGINAL}")]);
    assert_eq!(disk.text("/r/a.rs"), Some(ORIGINAL.into()));
}

#[gpui::test]
fn a_hanging_core_holds_the_exit_only_for_its_limit(cx: &mut TestAppContext) {
    let (_, store, view, cx) = drafting("off", cx);
    cx.update(|_, cx| registry::register(&view, cx));
    type_text(&view, "x", cx);
    store.slow.store(true, Ordering::SeqCst);
    let started = Instant::now();
    cx.update(|_, cx| registry::save_then_stop(cx, || {}));
    assert!(started.elapsed() < Duration::from_millis(900), "{:?}", started.elapsed());
}

#[gpui::test]
fn text_typed_after_the_quit_was_approved_is_still_written(cx: &mut TestAppContext) {
    let (_, store, view, cx) = drafting("off", cx);
    cx.update(|_, cx| registry::register(&view, cx));
    type_text(&view, "x", cx);
    wait(2_100, cx);
    cx.update(|_, cx| {
        prefs_store::update(cx, |p| p.set_choice("autoSave", "off"));
        registry::approve_exit(cx);
    });
    type_text(&view, "y", cx);
    cx.update(|_, cx| registry::save_then_stop(cx, || {}));
    assert_eq!(store.texts(), vec![format!("xy{ORIGINAL}")]);
    assert_eq!(store.count("ccm:draft-delete"), 0);
}

#[gpui::test]
fn the_core_asks_for_drafts_before_it_stops_for_an_update(cx: &mut TestAppContext) {
    let (_, store, view, cx) = drafting("off", cx);
    cx.update(|_, cx| registry::register(&view, cx));
    paint(cx);
    type_text(&view, "x", cx);
    cx.update(|_, cx| publish("ccm:editor-draft-flush", serde_json::json!(9), cx));
    paint(cx);
    assert_eq!(store.texts(), vec![format!("x{ORIGINAL}")]);
    assert_eq!(store.count("ccm:editor-save-reply"), 1);
}

#[gpui::test]
fn a_dirty_report_the_core_missed_is_sent_again(cx: &mut TestAppContext) {
    let (_, store, view, cx) = drafting("off", cx);
    store.offline.store(true, Ordering::SeqCst);
    cx.update(|_, cx| registry::register(&view, cx));
    type_text(&view, "x", cx);
    paint(cx);
    let sent = store.count("ccm:editor-dirty");
    assert!(sent >= 1);
    store.offline.store(false, Ordering::SeqCst);
    wait(1_100, cx);
    assert_eq!(store.count("ccm:editor-dirty"), sent + 1);
    wait(5_000, cx);
    assert_eq!(store.count("ccm:editor-dirty"), sent + 1);
}

fn second_view(cx: &mut VisualTestContext) -> Entity<FilesView> {
    let other = cx.update(|_, cx| cx.new(|cx| FilesView::new("/r".into(), Arc::new(LocalFileSource), cx)));
    other.update(cx, |v, cx| v.open_file("/r/a.rs", None, cx));
    paint(cx);
    other
}

#[gpui::test]
fn only_the_first_of_two_views_gets_to_restore_one_draft(cx: &mut TestAppContext) {
    let (_, store, view, cx) = seeded(ORIGINAL, "draft\n", cx);
    let other = second_view(cx);
    assert!(other.read_with(cx, |v, _| v.draft_offer().is_some()));
    view.update(cx, |v, cx| v.draft_restore(cx));
    other.update(cx, |v, cx| v.draft_restore(cx));
    paint(cx);
    paint(cx);
    wait(2_100, cx);
    assert!(view.read_with(cx, |v, _| v.is_dirty()) != other.read_with(cx, |v, _| v.is_dirty()));
    assert!(other.read_with(cx, |v, _| v.draft_offer().is_none()));
    assert_eq!(store.texts(), vec!["draft\n".to_owned()]);
    other.update(cx, |v, cx| v.draft_discard(cx));
    other.update(cx, |v, cx| v.draft_discard(cx));
    paint(cx);
    assert_eq!(store.texts().len(), 1);
}

#[gpui::test]
fn the_old_draft_stays_until_the_restored_one_is_stored(cx: &mut TestAppContext) {
    let (_, store, view, cx) = seeded(ORIGINAL, "draft\n", cx);
    store.refuse.store(true, Ordering::SeqCst);
    view.update(cx, |v, cx| v.draft_restore(cx));
    paint(cx);
    paint(cx);
    wait(2_100, cx);
    assert!(view.read_with(cx, |v, _| v.is_dirty()));
    assert_eq!(store.owners(), vec![SEED.to_owned()]);
}

#[gpui::test]
fn a_restore_waits_for_the_input_method_to_commit(cx: &mut TestAppContext) {
    let (_, _, view, cx) = seeded(ORIGINAL, "draft\n", cx);
    start_edit(&view, cx);
    let editor = view.read_with(cx, |v, _| v.editor().cloned()).expect("editor");
    cx.update(|window, app| editor.update(app, |e, cx| e.replace_and_mark_text_in_range(None, "tie", None, window, cx)));
    view.update(cx, |v, cx| v.draft_restore(cx));
    paint(cx);
    wait(1_000, cx);
    assert_eq!(view.read_with(cx, |v, cx| v.edit_text(cx)), Some(format!("tie{ORIGINAL}")));
    cx.update(|window, app| editor.update(app, |e, cx| e.replace_text_in_range(None, "tiê", window, cx)));
    wait(300, cx);
    assert_eq!(view.read_with(cx, |v, cx| v.edit_text(cx)).as_deref(), Some("draft\n"));
}

#[gpui::test]
fn text_over_the_limit_keeps_the_older_draft_and_says_so(cx: &mut TestAppContext) {
    let (_, store, view, cx) = drafting("off", cx);
    type_text(&view, "x", cx);
    wait(2_100, cx);
    let editor = view.read_with(cx, |v, _| v.editor().cloned()).expect("editor");
    let big = "a".repeat(2 * 1024 * 1024);
    cx.update(|window, app| editor.update(app, |e, cx| e.replace_text_in_range(Some(0..0), &big, window, cx)));
    wait(2_100, cx);
    paint(cx);
    assert_eq!(store.texts(), vec![format!("x{ORIGINAL}")]);
    assert!(cx.debug_bounds("files-draft-off").is_some());
}

#[gpui::test]
fn the_list_copies_and_discards_drafts(cx: &mut TestAppContext) {
    let (_, store, view, cx) = seeded(ORIGINAL, "draft\n", cx);
    view.update(cx, |v, cx| v.open_file("/r/b.txt", None, cx));
    paint(cx);
    cx.update(|_, cx| share::install(Arc::new(MemoryShare::default()), cx));
    let list = cx.update(|_, cx| cx.new(DraftList::new));
    paint(cx);
    assert_eq!(list.read_with(cx, |l, _| l.rows().len()), 1);
    list.update(cx, |l, cx| l.copy(0, cx));
    paint(cx);
    assert_eq!(cx.read_from_clipboard().and_then(|c| c.text()).as_deref(), Some("draft\n"));
    list.update(cx, |l, cx| l.discard(0, cx));
    list.update(cx, |l, cx| l.discard(0, cx));
    paint(cx);
    assert!(list.read_with(cx, |l, _| l.rows().is_empty()));
    assert!(store.texts().is_empty());
}
