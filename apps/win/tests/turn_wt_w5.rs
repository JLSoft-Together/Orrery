use gpui::TestAppContext;
use orrery_win::features::agent::TurnReviewSheet;
use orrery_win::ui::i18n::{set_locale, t};
use orrery_win::ui::kit::{SheetModel, Step};
use serde_json::{Value, json};
use ui_base::i18n::Locale;

const PATCH: &str = "diff --git a/src/a.rs b/src/a.rs\nindex 1..2 100644\n--- a/src/a.rs\n+++ b/src/a.rs\n@@ -1,2 +1,2 @@\n-a\n+b\n c\n@@ -9 +9 @@\n-y\n+z\n";

fn en(cx: &mut TestAppContext) {
    cx.update(|cx| set_locale(Locale::En, cx));
}

fn sheet_with_checkpoint() -> TurnReviewSheet {
    let mut s = TurnReviewSheet::new("/r".into());
    s.parse(&json!({ "ok": true, "on": true, "list": [{ "id": "cp9", "at": 9, "label": "turn" }] }));
    s.parse(&json!({ "ok": true, "files": [{ "path": "src/a.rs", "status": "M", "added": 2, "removed": 2 }, { "path": "new.rs", "status": "A", "added": 1 }, { "path": "gone.rs", "status": "D", "removed": 1 }] }));
    s
}

fn open_hunks(cx: &mut TestAppContext, s: &mut TurnReviewSheet, hash: Option<&str>) {
    assert_eq!(cx.update(|cx| s.act("hunks", Some("src/a.rs"), &[], "", cx)), Step::Reload);
    let mut reply = json!({ "ok": true, "text": PATCH, "tooLarge": false });
    if let Some(h) = hash {
        reply["hash"] = json!(h);
    }
    s.parse(&reply);
}

#[gpui::test]
fn hunks_button_exists_only_for_modified_files_when_a_checkpoint_is_known(cx: &mut TestAppContext) {
    en(cx);
    let s = sheet_with_checkpoint();
    let rows = cx.update(|cx| s.rows(cx));
    let hunk_on = |i: usize| rows[i].actions.iter().find(|a| a.id == "hunks").map(|a| a.enabled);
    assert_eq!(hunk_on(0), Some(true));
    assert_eq!(hunk_on(1), Some(false));
    assert_eq!(hunk_on(2), Some(false));
    let mut none = TurnReviewSheet::new("/r".into());
    assert_eq!(cx.update(|cx| none.act("hunks", Some("src/a.rs"), &[], "", cx)), Step::Nothing);
}

#[gpui::test]
fn live_hunk_view_loads_the_checkpoint_against_the_worktree(cx: &mut TestAppContext) {
    en(cx);
    let mut s = sheet_with_checkpoint();
    open_hunks(cx, &mut s, Some("h1"));
    let (channel, args) = s.load().expect("load");
    assert_eq!(channel, "ccm:cp-file-diff");
    assert_eq!(args, vec![json!({ "root": "/r", "from": "cp9", "to": "worktree", "path": "src/a.rs" })]);
    assert_eq!(cx.update(|cx| s.rows(cx)).len(), 2);
    assert_eq!(cx.update(|cx| s.foot(&[], "", cx))[0].id, "hunkback");
    let hint = cx.update(|cx| s.hint(cx)).unwrap();
    assert!(hint.contains("on disk"), "{hint}");
    assert_eq!(cx.update(|cx| s.act("hunkback", None, &[], "", cx)), Step::Reload);
    assert_eq!(s.load().map(|l| l.0), Some("ccm:cp-diff"));
}

#[gpui::test]
fn revert_sends_the_hash_from_the_diff_and_does_not_ask_again(cx: &mut TestAppContext) {
    en(cx);
    let mut s = sheet_with_checkpoint();
    open_hunks(cx, &mut s, Some("h1"));
    let step = cx.update(|cx| s.act("revhunk", Some("1"), &[], "", cx));
    let Step::Call { channel, args } = step else { panic!("expected a direct call, the core asks") };
    assert_eq!(channel, "ccm:cp-revert-hunk");
    assert_eq!(args[0]["expectHash"], json!("h1"));
    assert_eq!(args[0]["path"], json!("src/a.rs"));
    assert!(args[0]["patch"].as_str().unwrap().contains("@@ -9 +9 @@\n-y\n+z"));
}

#[gpui::test]
fn revert_is_unavailable_without_a_hash(cx: &mut TestAppContext) {
    en(cx);
    let mut s = sheet_with_checkpoint();
    open_hunks(cx, &mut s, None);
    let rows = cx.update(|cx| s.rows(cx));
    assert!(rows.iter().all(|r| r.actions.iter().all(|a| a.id != "revhunk" || !a.enabled)));
    assert_eq!(cx.update(|cx| s.act("revhunk", Some("0"), &[], "", cx)), Step::Nothing);
}

#[gpui::test]
fn refusal_because_the_file_changed_shows_a_note_and_reloads_the_diff(cx: &mut TestAppContext) {
    en(cx);
    let mut s = sheet_with_checkpoint();
    open_hunks(cx, &mut s, Some("h1"));
    let _ = cx.update(|cx| s.act("revhunk", Some("0"), &[], "", cx));
    let changed = cx.update(|cx| s.replied("revhunk", &Ok(json!({ "ok": false, "error": "changed" })), cx));
    let Step::Seq(steps) = changed else { panic!("expected note and reload") };
    let note = cx.update(|cx| t(cx, "agent.turn.hunkChanged"));
    assert_eq!(steps, vec![Step::Note(note), Step::Reload]);
    assert_eq!(s.load().map(|l| l.0), Some("ccm:cp-file-diff"));
}

#[gpui::test]
fn successful_revert_reloads_because_the_hash_and_line_numbers_moved(cx: &mut TestAppContext) {
    en(cx);
    let mut s = sheet_with_checkpoint();
    open_hunks(cx, &mut s, Some("h1"));
    let _ = cx.update(|cx| s.act("revhunk", Some("0"), &[], "", cx));
    let ok = cx.update(|cx| s.replied("revhunk", &Ok(json!({ "ok": true })), cx));
    let Step::Seq(steps) = ok else { panic!("expected note and reload") };
    assert!(matches!(steps.last(), Some(Step::Reload)));
    s.parse(&json!({ "ok": true, "text": "", "tooLarge": false, "hash": "h2" }));
    assert_eq!(cx.update(|cx| s.rows(cx)).len(), 0);
}

#[gpui::test]
fn cancelled_and_stale_replies_do_not_reload(cx: &mut TestAppContext) {
    en(cx);
    let mut s = sheet_with_checkpoint();
    open_hunks(cx, &mut s, Some("h1"));
    let _ = cx.update(|cx| s.act("revhunk", Some("0"), &[], "", cx));
    assert_eq!(cx.update(|cx| s.replied("revhunk", &Ok(json!({ "ok": false, "error": "cancelled" })), cx)), Step::Nothing);
    let _ = cx.update(|cx| s.act("revhunk", Some("0"), &[], "", cx));
    let stale = cx.update(|cx| s.replied("revhunk", &Ok(json!({ "ok": false, "error": "stale" })), cx));
    assert!(matches!(stale, Step::Note(_)));
}

#[gpui::test]
fn turning_checkpoints_off_asks_with_the_deleting_text(cx: &mut TestAppContext) {
    for (locale, word) in [(Locale::En, "deleted"), (Locale::Vi, "xóa")] {
        cx.update(|cx| set_locale(locale, cx));
        let mut s = TurnReviewSheet::new("/r".into());
        s.parse(&json!({ "ok": true, "on": true, "list": [] }));
        let Step::Confirm { body, then, .. } = cx.update(|cx| s.act("cpset", None, &[], "", cx)) else { panic!("expected a confirm") };
        let want = cx.update(|cx| t(cx, "agent.turn.cpDisableDeletes"));
        assert_eq!(body, want);
        assert!(body.contains(word), "{body}");
        assert!(!body.contains("stay") && !body.contains("giữ nguyên"), "{body}");
        let Step::Call { args, .. } = *then else { panic!("expected the set call") };
        assert_eq!(args[0]["on"], Value::Bool(false));
    }
}

#[gpui::test]
fn enabling_checkpoints_keeps_the_plain_text(cx: &mut TestAppContext) {
    en(cx);
    let mut s = TurnReviewSheet::new("/r".into());
    s.parse(&json!({ "ok": true, "on": false, "list": [] }));
    let Step::Confirm { body, .. } = cx.update(|cx| s.act("cpset", None, &[], "", cx)) else { panic!("expected a confirm") };
    assert_eq!(body, cx.update(|cx| t(cx, "agent.turn.cpEnableBody")));
}

#[test]
fn equal_timestamps_pick_the_first_listed_which_core_orders_newest_first() {
    let mut s = TurnReviewSheet::new("/r".into());
    assert!(s.parse(&json!({ "ok": true, "list": [{ "id": "newer", "at": 5 }, { "id": "older", "at": 5 }, { "id": "oldest", "at": 4 }] })));
    assert_eq!(s.checkpoint.as_deref(), Some("newer"));
}
