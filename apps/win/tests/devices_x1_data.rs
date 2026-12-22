use gpui::{AppContext, Entity, TestAppContext};
use orrery_win::boot::args::StartOpts;
use orrery_win::features::devices::{AppDataView, Stage};
use orrery_win::vm::channels::{ChannelError, ChannelHub, FakeChannels};
use orrery_win::window::main_win::install_globals;
use serde_json::{Value, json};
use std::sync::Arc;

fn globals(cx: &mut TestAppContext, fake: Arc<FakeChannels>) {
    cx.update(|cx| {
        install_globals(&StartOpts { prefs: false, ..Default::default() }, false, cx);
        cx.set_global(ChannelHub(fake));
    });
}

fn base() -> FakeChannels {
    FakeChannels::default()
        .with("ccm:appdata-list", json!({ "ok": true, "pkg": "com.ex", "databases": [{ "name": "a.db", "size": 9 }], "prefs": [{ "name": "p.xml", "size": 3 }], "skipped": 1 }))
        .with("ccm:appdata-db-open", json!({ "ok": true, "handle": "h1", "name": "a.db", "tables": [{ "name": "users", "type": "table", "rows": 450 }], "walFrames": 2 }))
        .with("ccm:appdata-db-rows", json!({ "ok": true, "columns": ["id", "auth_token"], "rows": [[1, "abc"]], "total": 450, "truncated": false }))
        .with("ccm:appdata-db-query", json!({ "ok": false, "error": "sql-rejected", "detail": "not-read" }))
        .with("ccm:appdata-db-close", json!(true))
        .with("ccm:appdata-prefs-read", prefs("old", false))
        .with("ccm:appdata-prefs-write", prefs("new", true))
        .with("ccm:appdata-prefs-restore", prefs("old", false))
        .with("ccm:dev-clear-data", json!({ "ok": true }))
}

fn prefs(title: &str, original: bool) -> Value {
    json!({ "ok": true, "name": "p.xml", "hasOriginal": original, "entries": [
        { "key": "title", "type": "string", "value": title },
        { "key": "api_key", "type": "string", "value": "s3cret" },
        { "key": "count", "type": "int", "value": "1" }
    ] })
}

fn listed(cx: &mut TestAppContext, fake: &Arc<FakeChannels>) -> Entity<AppDataView> {
    globals(cx, fake.clone());
    let view = cx.new(|cx| AppDataView::new("emu-1".into(), "Pixel".into(), cx));
    view.update(cx, |v, cx| {
        v.set_pkg("com.ex", cx);
        v.load(cx);
    });
    cx.run_until_parked();
    view
}

fn sent(fake: &FakeChannels, channel: &str) -> Vec<Vec<Value>> {
    fake.calls().into_iter().filter(|(c, _)| c == channel).map(|(_, a)| a).collect()
}

fn open(cx: &mut TestAppContext, view: &Entity<AppDataView>, file: &str) {
    view.update(cx, |v, cx| v.open_file(file, cx));
    cx.run_until_parked();
}

#[gpui::test]
fn database_pages_stay_inside_the_total(cx: &mut TestAppContext) {
    let fake = Arc::new(base());
    let view = listed(cx, &fake);
    open(cx, &view, "a.db");
    assert_eq!(sent(&fake, "ccm:appdata-db-open"), [vec![json!("emu-1"), json!("com.ex"), json!("a.db")]]);
    view.update(cx, |v, cx| v.open_table("users", 0, cx));
    cx.run_until_parked();
    for delta in [-1, 1, 1, 1] {
        view.update(cx, |v, cx| v.turn_page(delta, cx));
        cx.run_until_parked();
    }
    let pages: Vec<Value> = sent(&fake, "ccm:appdata-db-rows").into_iter().map(|a| a[2].clone()).collect();
    assert_eq!(pages, [json!(0), json!(1), json!(2)]);
    view.read_with(cx, |v, _| {
        let d = v.db().expect("db");
        assert_eq!((d.page, d.wal_frames, d.rows.ready().map(|r| r.rows.len())), (2, 2, Some(1)));
    });
}

#[gpui::test]
fn query_is_checked_and_a_rejection_is_shown(cx: &mut TestAppContext) {
    let fake = Arc::new(base());
    let view = listed(cx, &fake);
    open(cx, &view, "a.db");
    view.update(cx, |v, cx| {
        v.show_query(cx);
        v.run_query(cx);
        v.set_sql(&"x".repeat(20_001), cx);
        v.run_query(cx);
    });
    cx.run_until_parked();
    assert_eq!(fake.called("ccm:appdata-db-query"), 0);
    view.update(cx, |v, cx| {
        v.set_sql("delete from users", cx);
        v.run_query(cx);
    });
    cx.run_until_parked();
    assert_eq!(sent(&fake, "ccm:appdata-db-query"), [vec![json!("h1"), json!("delete from users")]]);
    view.read_with(cx, |v, _| assert!(v.db().and_then(|d| d.rows.failed()).is_some_and(|e| e.ends_with("not-read"))));
}

#[gpui::test]
fn every_way_out_of_a_database_closes_it(cx: &mut TestAppContext) {
    let fake = Arc::new(base());
    let view = listed(cx, &fake);
    open(cx, &view, "a.db");
    view.update(cx, |v, cx| v.close_detail(cx));
    cx.run_until_parked();
    assert_eq!(fake.called("ccm:appdata-db-close"), 1);
    open(cx, &view, "a.db");
    view.update(cx, |v, cx| {
        v.set_pkg("com.other", cx);
        v.load(cx);
    });
    cx.run_until_parked();
    assert_eq!(fake.called("ccm:appdata-db-close"), 2);
    view.update(cx, |v, cx| {
        v.set_pkg("com.ex", cx);
        v.load(cx);
    });
    cx.run_until_parked();
    open(cx, &view, "a.db");
    cx.update(|_| drop(view));
    cx.update(|_| {});
    cx.run_until_parked();
    assert_eq!(sent(&fake, "ccm:appdata-db-close"), vec![vec![json!("h1")]; 3]);
}

#[gpui::test]
fn a_late_open_reply_is_dropped_and_its_handle_closed(cx: &mut TestAppContext) {
    let fake = Arc::new(base());
    let view = listed(cx, &fake);
    view.update(cx, |v, cx| {
        v.open_file("a.db", cx);
        v.close_detail(cx);
    });
    cx.run_until_parked();
    view.read_with(cx, |v, _| assert!(v.db().is_none() && v.open_name().is_none()));
    assert_eq!(fake.called("ccm:appdata-db-close"), 1);
}

#[gpui::test]
fn open_errors_are_shown_and_can_be_retried(cx: &mut TestAppContext) {
    let fake = Arc::new(base().with("ccm:appdata-db-open", json!({ "ok": false, "error": "not-sqlite" })));
    let view = listed(cx, &fake);
    open(cx, &view, "a.db");
    view.read_with(cx, |v, _| assert!(matches!(v.detail(), Stage::Failed(e) if e.contains("SQLite"))));
    view.update(cx, |v, cx| v.reopen(cx));
    cx.run_until_parked();
    assert_eq!((fake.called("ccm:appdata-db-open"), fake.called("ccm:appdata-db-close")), (2, 0));
}

#[gpui::test]
fn prefs_write_sends_the_old_and_new_value_then_restores(cx: &mut TestAppContext) {
    let fake = Arc::new(base());
    let view = listed(cx, &fake);
    open(cx, &view, "p.xml");
    view.update(cx, |v, cx| {
        v.restore_prefs(cx);
        v.begin_edit("api_key", cx);
    });
    view.read_with(cx, |v, _| assert!(v.prefs().expect("prefs").edit.is_none()));
    view.update(cx, |v, cx| {
        v.begin_edit("count", cx);
        v.set_edit_text("abc", cx);
        v.write_pref(cx);
        v.set_edit_text("1", cx);
        v.write_pref(cx);
    });
    cx.run_until_parked();
    assert_eq!((fake.called("ccm:appdata-prefs-write"), fake.called("ccm:appdata-prefs-restore")), (0, 0));
    view.update(cx, |v, cx| {
        v.begin_edit("title", cx);
        v.set_edit_text("new", cx);
        v.write_pref(cx);
    });
    cx.run_until_parked();
    assert_eq!(sent(&fake, "ccm:appdata-prefs-write"), [vec![json!("emu-1"), json!("com.ex"), json!("p.xml"), json!({ "key": "title", "type": "string", "before": "old", "after": "new" })]]);
    view.read_with(cx, |v, _| {
        let p = v.prefs().expect("prefs");
        assert!(p.has_original && p.edit.is_none() && v.note().is_some_and(|n| !n.error));
    });
    view.update(cx, |v, cx| v.restore_prefs(cx));
    cx.run_until_parked();
    assert!(!cx.has_pending_prompt());
    assert_eq!(sent(&fake, "ccm:appdata-prefs-restore"), [vec![json!("emu-1"), json!("com.ex"), json!("p.xml")]]);
}

#[gpui::test]
fn a_cancelled_write_is_silent_and_a_failed_one_keeps_the_edit(cx: &mut TestAppContext) {
    let fake = Arc::new(base().with("ccm:appdata-prefs-write", json!({ "ok": false, "error": "cancelled" })));
    let view = listed(cx, &fake);
    open(cx, &view, "p.xml");
    let write = |cx: &mut TestAppContext| {
        view.update(cx, |v, cx| {
            v.begin_edit("title", cx);
            v.set_edit_text("new", cx);
            v.write_pref(cx);
        });
        cx.run_until_parked();
    };
    write(cx);
    view.read_with(cx, |v, _| assert!(v.note().is_none() && !v.working()));
    fake.set("ccm:appdata-prefs-write", json!({ "ok": false, "error": "changed" }));
    write(cx);
    view.read_with(cx, |v, _| assert!(v.note().is_some_and(|n| n.error) && v.prefs().expect("prefs").edit.is_some()));
}

#[gpui::test]
fn clear_data_goes_straight_to_the_core(cx: &mut TestAppContext) {
    let fake = Arc::new(base());
    let view = listed(cx, &fake);
    view.update(cx, |v, cx| v.clear_data(cx));
    cx.run_until_parked();
    assert!(!cx.has_pending_prompt());
    assert_eq!(sent(&fake, "ccm:dev-clear-data"), [vec![json!("emu-1"), json!("com.ex")]]);
    assert_eq!(fake.called("ccm:appdata-list"), 2);
    view.read_with(cx, |v, _| assert!(v.note().is_some_and(|n| !n.error && n.text.contains("com.ex"))));
    fake.set("ccm:dev-clear-data", json!({ "ok": false, "error": "clear-failed", "detail": "Failed" }));
    view.update(cx, |v, cx| v.clear_data(cx));
    cx.run_until_parked();
    view.read_with(cx, |v, _| assert!(v.note().is_some_and(|n| n.error && n.text.ends_with("Failed"))));
}

#[gpui::test]
fn a_dead_channel_fails_the_list(cx: &mut TestAppContext) {
    let fake = Arc::new(FakeChannels::default().failing("ccm:appdata-list", ChannelError::Offline));
    let view = listed(cx, &fake);
    view.read_with(cx, |v, _| assert!(matches!(v.listing(), Stage::Failed(_))));
}

#[gpui::test]
fn the_dialog_draws_each_state(cx: &mut TestAppContext) {
    let fake = Arc::new(base());
    globals(cx, fake.clone());
    let (view, cx) = cx.add_window_view(|_, cx| AppDataView::new("emu-1".into(), "Pixel".into(), cx));
    view.update(cx, |v, cx| {
        v.set_pkg("com.ex", cx);
        v.load(cx);
    });
    cx.run_until_parked();
    view.update(cx, |v, cx| v.open_file("a.db", cx));
    cx.run_until_parked();
    view.update(cx, |v, cx| v.open_table("users", 0, cx));
    cx.run_until_parked();
    view.update(cx, |v, cx| {
        v.pick_row(0, cx);
        v.expand_field(1, cx);
        v.reveal_columns(cx);
    });
    cx.run_until_parked();
    view.update(cx, |v, cx| v.open_file("p.xml", cx));
    cx.run_until_parked();
    view.update(cx, |v, cx| {
        v.toggle_reveal("api_key", cx);
        v.begin_edit("title", cx);
    });
    cx.run_until_parked();
    assert!(cx.debug_bounds("appdata.dialog").is_some());
}
