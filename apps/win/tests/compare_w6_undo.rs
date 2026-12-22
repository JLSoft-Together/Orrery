use super::w8_support;

use gpui::{AppContext, Entity, Modifiers, TestAppContext, px, size};
use orrery_win::features::compare::{Role, WtCompareView};
use orrery_win::ui::i18n::{set_locale, t};
use orrery_win::vm::wt_compare::{Outcome, error_key, undo_error_key};
use parking_lot::Mutex;
use serde_json::{Value, json};
use std::collections::HashMap;
use std::sync::Arc;
use ui_base::i18n::Locale;
use w8_support::{Script, install};

const ROOT: &str = "/r/app";
const WT: &str = "/r/app-wt/feat";

#[derive(Default)]
struct World {
    take: HashMap<String, Value>,
    undo: Option<Value>,
}

fn hub() -> (Arc<Script>, Arc<Mutex<World>>) {
    let world = Arc::new(Mutex::new(World::default()));
    let hub = Script::new();
    let w = world.clone();
    hub.when(move |ch, a| {
        let w = w.lock();
        let path = a["path"].as_str().unwrap_or_default().to_owned();
        Some(match ch {
            "ccm:wt-sweep" => json!({ "ok": true, "repos": [{ "root": ROOT, "worktrees": [{ "path": WT, "branch": "feat", "clean": true }] }] }),
            "ccm:overlap-files" => json!({ "ok": true, "branch": "main", "files": [] }),
            "ccm:wt-diff" => json!({ "ok": true, "a": a["a"], "b": a["b"], "truncated": false, "files": [
                { "path": "a.txt", "status": "M", "added": 1, "removed": 1, "binary": false },
                { "path": "gone.txt", "status": "D", "added": 0, "removed": 1, "binary": false } ] }),
            "ccm:wt-file-diff" => json!({ "ok": true, "text": format!("diff --git a/{path} b/{path}\n--- a/{path}\n+++ b/{path}\n@@ -1 +1 @@\n-old\n+new\n"), "tooLarge": false }),
            "ccm:wt-take" => w.take.get(&path).cloned().unwrap_or_else(|| json!({ "ok": true, "undo": format!("take-{path}") })),
            "ccm:wt-take-undo" => w.undo.clone().unwrap_or_else(|| json!({ "ok": true })),
            _ => return None,
        })
    });
    (hub, world)
}

fn mount(cx: &mut TestAppContext, hub: &Arc<Script>) -> Entity<WtCompareView> {
    install(cx, hub.clone());
    cx.update(|cx| set_locale(Locale::En, cx));
    let view = cx.new(|cx| WtCompareView::new(WT.into(), Vec::new(), cx));
    cx.run_until_parked();
    view.update(cx, |v, cx| {
        v.pick(Role::From, WT, cx);
        v.pick(Role::Into, ROOT, cx);
    });
    cx.run_until_parked();
    view
}

fn take(cx: &mut TestAppContext, view: &Entity<WtCompareView>, path: &str) {
    view.update(cx, |v, cx| v.select(path, cx));
    cx.run_until_parked();
    view.update(cx, |v, cx| v.take(cx));
    cx.run_until_parked();
}

fn undo(cx: &mut TestAppContext, view: &Entity<WtCompareView>) {
    view.update(cx, |v, cx| v.undo(cx));
    cx.run_until_parked();
}

fn result(cx: &mut TestAppContext, view: &Entity<WtCompareView>, path: &str) -> Option<Outcome> {
    view.read_with(cx, |v, _| v.result(path).cloned())
}

fn can_undo(cx: &mut TestAppContext, view: &Entity<WtCompareView>) -> bool {
    view.read_with(cx, |v, _| v.can_undo())
}

#[gpui::test]
fn undo_sends_the_token_for_the_target_once_and_then_is_gone(cx: &mut TestAppContext) {
    let (hub, _) = hub();
    let view = mount(cx, &hub);
    take(cx, &view, "a.txt");
    assert_eq!(result(cx, &view, "a.txt"), Some(Outcome::Taken));
    assert!(can_undo(cx, &view));
    undo(cx, &view);
    assert_eq!(hub.of("ccm:wt-take-undo"), [json!({ "dir": ROOT, "token": "take-a.txt" })]);
    assert_eq!(result(cx, &view, "a.txt"), Some(Outcome::Undone));
    assert!(!can_undo(cx, &view));
    undo(cx, &view);
    assert_eq!(hub.of("ccm:wt-take-undo").len(), 1);
}

#[gpui::test]
fn a_deletion_take_is_undoable_like_any_other(cx: &mut TestAppContext) {
    let (hub, _) = hub();
    let view = mount(cx, &hub);
    take(cx, &view, "gone.txt");
    assert_eq!(hub.of("ccm:wt-take"), [json!({ "dir": ROOT, "from": "feat", "path": "gone.txt", "delete": true })]);
    undo(cx, &view);
    assert_eq!(hub.of("ccm:wt-take-undo"), [json!({ "dir": ROOT, "token": "take-gone.txt" })]);
    assert_eq!(result(cx, &view, "gone.txt"), Some(Outcome::Undone));
}

#[gpui::test]
fn a_changed_file_keeps_the_undo_and_an_expired_one_drops_it(cx: &mut TestAppContext) {
    let (hub, world) = hub();
    let view = mount(cx, &hub);
    take(cx, &view, "a.txt");
    world.lock().undo = Some(json!({ "ok": false, "error": "changed" }));
    undo(cx, &view);
    assert!(matches!(result(cx, &view, "a.txt"), Some(Outcome::UndoFailed(e)) if e.code == "changed"));
    assert!(can_undo(cx, &view), "the edit can be put back by hand, then undo works");
    world.lock().undo = Some(json!({ "ok": false, "error": "expired" }));
    undo(cx, &view);
    assert!(matches!(result(cx, &view, "a.txt"), Some(Outcome::UndoFailed(e)) if e.code == "expired"));
    assert!(!can_undo(cx, &view));
    assert_eq!(hub.of("ccm:wt-take-undo").len(), 2);
}

#[gpui::test]
fn no_token_or_a_refused_take_offers_no_undo(cx: &mut TestAppContext) {
    let (hub, world) = hub();
    world.lock().take.insert("a.txt".into(), json!({ "ok": true }));
    world.lock().take.insert("gone.txt".into(), json!({ "ok": false, "error": "skip-worktree" }));
    let view = mount(cx, &hub);
    take(cx, &view, "a.txt");
    assert_eq!(result(cx, &view, "a.txt"), Some(Outcome::Taken));
    assert!(!can_undo(cx, &view));
    take(cx, &view, "gone.txt");
    assert!(matches!(result(cx, &view, "gone.txt"), Some(Outcome::Failed(e)) if e.code == "skip-worktree"));
    assert!(!can_undo(cx, &view));
}

#[gpui::test]
fn undo_belongs_to_the_target_it_was_taken_into(cx: &mut TestAppContext) {
    let (hub, _) = hub();
    let view = mount(cx, &hub);
    take(cx, &view, "a.txt");
    view.update(cx, |v, cx| v.swap(cx));
    cx.run_until_parked();
    view.read_with(cx, |v, _| assert!(v.undo_for("a.txt").is_none()));
    view.update(cx, |v, cx| v.swap(cx));
    cx.run_until_parked();
    view.read_with(cx, |v, _| assert_eq!(v.undo_for("a.txt").map(|u| u.dir.as_str()), Some(ROOT)));
}

#[gpui::test]
fn flag_and_undo_notes_exist_in_both_languages_and_name_the_flag(cx: &mut TestAppContext) {
    let (hub, _) = hub();
    let _view = mount(cx, &hub);
    let keys = [
        error_key("skip-worktree"),
        error_key("assume-unchanged"),
        undo_error_key("changed"),
        undo_error_key("expired"),
        undo_error_key("stale"),
        "x5.wt.undo",
        "x5.wt.undoHint",
        "x5.wt.undoHintDeletes",
        "x5.wt.undone",
        "x5.wt.deleted",
        "x5.wt.takeDelete",
    ];
    assert_eq!(undo_error_key("denied"), error_key("denied"));
    for locale in [Locale::En, Locale::Vi] {
        cx.update(|cx| set_locale(locale, cx));
        for key in keys {
            let text = cx.update(|cx| t(cx, key).to_string());
            assert!(text != key && !text.contains('\u{2014}') && !text.contains('\u{00b7}'), "{key}: {text}");
        }
        assert!(cx.update(|cx| t(cx, error_key("skip-worktree")).contains("skip-worktree")));
        assert!(cx.update(|cx| t(cx, error_key("assume-unchanged")).contains("assume-unchanged")));
    }
}

#[gpui::test]
fn clicking_undo_after_take_sends_exactly_one_undo(cx: &mut TestAppContext) {
    let (hub, _) = hub();
    install(cx, hub.clone());
    cx.update(|cx| set_locale(Locale::En, cx));
    let (view, vcx) = cx.add_window_view(|_, cx| WtCompareView::new(ROOT.into(), Vec::new(), cx));
    vcx.simulate_resize(size(px(1400.0), px(900.0)));
    vcx.run_until_parked();
    for id in ["x5-from-1", "x5-into-0", "x5-file-0", "x5-take", "x5-undo"] {
        let bounds = vcx.debug_bounds(id).unwrap_or_else(|| panic!("{id} is not painted"));
        vcx.simulate_click(bounds.center(), Modifiers::default());
        vcx.run_until_parked();
    }
    assert_eq!(hub.of("ccm:wt-take-undo"), [json!({ "dir": ROOT, "token": "take-a.txt" })]);
    view.read_with(vcx, |v, _| assert_eq!(v.result("a.txt"), Some(&Outcome::Undone)));
    assert!(vcx.debug_bounds("x5-undo").is_none());
}

#[gpui::test]
fn a_stale_undo_drops_the_ticket_so_the_button_goes_away(cx: &mut TestAppContext) {
    let (hub, world) = hub();
    let view = mount(cx, &hub);
    take(cx, &view, "a.txt");
    world.lock().undo = Some(json!({ "ok": false, "error": "stale" }));
    undo(cx, &view);
    assert!(matches!(result(cx, &view, "a.txt"), Some(Outcome::UndoFailed(e)) if e.code == "stale"));
    assert!(!can_undo(cx, &view));
    view.read_with(cx, |v, _| assert!(v.undo_for("a.txt").is_none()));
}

#[gpui::test]
fn tickets_are_kept_per_target_and_path(cx: &mut TestAppContext) {
    let (hub, _) = hub();
    let view = mount(cx, &hub);
    take(cx, &view, "a.txt");
    view.update(cx, |v, cx| v.swap(cx));
    cx.run_until_parked();
    take(cx, &view, "a.txt");
    view.read_with(cx, |v, _| assert_eq!(v.undo_for("a.txt").map(|u| u.dir.as_str()), Some(WT)));
    view.update(cx, |v, cx| v.swap(cx));
    cx.run_until_parked();
    view.read_with(cx, |v, _| assert_eq!(v.undo_for("a.txt").map(|u| u.dir.as_str()), Some(ROOT)));
}

#[gpui::test]
fn an_undo_that_deletes_for_good_says_so(cx: &mut TestAppContext) {
    let (hub, world) = hub();
    world.lock().take.insert("a.txt".into(), json!({ "ok": true, "undo": "t1", "undoDeletes": true }));
    let view = mount(cx, &hub);
    take(cx, &view, "a.txt");
    take(cx, &view, "gone.txt");
    view.read_with(cx, |v, _| {
        assert_eq!(v.undo_for("a.txt").map(|u| u.deletes), Some(true));
        assert_eq!(v.undo_for("gone.txt").map(|u| u.deletes), Some(false));
    });
    cx.update(|cx| set_locale(Locale::En, cx));
    assert!(cx.update(|cx| t(cx, "x5.wt.undoHintDeletes").contains("Recycle Bin")));
}
