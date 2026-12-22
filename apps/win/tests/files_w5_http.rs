use super::files_w5_kit;

use files_w5_kit::*;
use gpui::{Entity, TestAppContext, VisualTestContext};
use orrery_win::features::files::{FilesView, HttpOutcome};
use serde_json::json;
use std::sync::Arc;

#[gpui::test]
fn outline_lists_symbols_in_viewer_and_editor(cx: &mut TestAppContext) {
    let (_disk, view, cx) = world(cx);
    view.update(cx, |v, cx| v.toggle_outline(cx));
    cx.run_until_parked();
    let names = |v: &FilesView| v.outline_items().map(|i| i.iter().map(|x| x.name.clone()).collect::<Vec<_>>()).unwrap_or_default();
    assert!(view.read_with(cx, |v, _| names(v).contains(&"main".to_owned())));
    start_edit(&view, cx);
    type_text(&view, "fn extra() {}\n", cx);
    cx.executor().advance_clock(std::time::Duration::from_millis(600));
    cx.run_until_parked();
    assert!(view.read_with(cx, |v, _| names(v).contains(&"extra".to_owned())));
    paint(cx);
}

#[gpui::test]
fn minimap_rows_follow_the_editor_buffer(cx: &mut TestAppContext) {
    let (_disk, view, cx) = world(cx);
    start_edit(&view, cx);
    let rows = |v: &Entity<FilesView>, cx: &VisualTestContext| v.read_with(cx, |v, cx| v.editor().map(|e| e.read(cx).minimap_rows().len()));
    assert_eq!(rows(&view, cx), Some(3));
    type_text(&view, "\n\n", cx);
    assert_eq!(rows(&view, cx), Some(5));
    view.update(cx, |v, cx| v.toggle_outline(cx));
    paint(cx);
}

#[gpui::test]
fn http_panel_lists_requests_and_sends_after_a_click(cx: &mut TestAppContext) {
    let disk = Arc::new(Disk::default());
    disk.put("/r/api.http", "@host = http://localhost\n### one\nGET {{host}}/a\nAccept: */*\n\n### two\nGET {{gone}}/b\n");
    disk.put("/r/http-client.env.json", "{\"dev\": {\"token\": \"t\"}, \"prod\": {}}");
    *disk.http_reply.lock() = Some(json!({"ok": true, "status": 200, "statusText": "OK", "headers": [["Content-Type", "application/json"]], "body": "{\"a\":1}", "binary": false, "truncated": false, "size": 7, "timeMs": 5, "url": "http://localhost/a"}));
    let (view, cx) = setup(&disk, cx);
    view.update(cx, |v, cx| v.open_file("/r/api.http", None, cx));
    cx.run_until_parked();
    assert!(view.read_with(cx, |v, _| v.http_supported()));
    assert_eq!(disk.calls("ccm:http-send").len(), 0);
    view.update(cx, |v, cx| v.toggle_http(cx));
    paint(cx);
    assert_eq!(view.read_with(cx, |v, _| (v.http_requests(), v.http_envs(), v.http_env().map(str::to_owned))), (2, vec!["dev".to_owned(), "prod".to_owned()], Some("dev".to_owned())));

    view.update(cx, |v, cx| v.send_http(1, cx));
    cx.run_until_parked();
    assert_eq!(view.read_with(cx, |v, _| v.http_missing().map(|m| m.to_vec())), Some(vec!["gone".to_owned()]));
    assert_eq!(disk.calls("ccm:http-send").len(), 0);

    view.update(cx, |v, cx| v.send_http(0, cx));
    cx.run_until_parked();
    let sent = disk.calls("ccm:http-send");
    assert_eq!(sent.len(), 1);
    assert_eq!(sent[0]["url"], json!("http://localhost/a"));
    assert_eq!(sent[0]["method"], json!("GET"));
    assert_eq!(sent[0]["headers"], json!([["Accept", "*/*"]]));
    assert!(matches!(view.read_with(cx, |v, _| v.http_result().cloned()), Some(HttpOutcome::Reply(r)) if r.status == 200));
    paint(cx);

    *disk.http_reply.lock() = None;
    view.update(cx, |v, cx| v.send_http(0, cx));
    cx.run_until_parked();
    assert_eq!(view.read_with(cx, |v, _| v.http_result().cloned()), Some(HttpOutcome::Failed("files.http.err.declined")));
    paint(cx);
}
