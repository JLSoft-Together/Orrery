use super::tests::{msg, proj, sent_texts, setup, world, World, OWNER};
use serde_json::{json, Value};
use std::sync::atomic::Ordering;

fn status(w: &World, panes: Value) {
    *w.answer.lock().unwrap() = json!({"ok": true, "action": "status", "panes": panes});
}

fn calls(w: &World, method: &str) -> Vec<Value> {
    w.http.calls.lock().unwrap().iter().filter(|(m, _)| m == method).map(|(_, b)| b.clone()).collect()
}

fn last_keys(w: &World) -> Vec<String> {
    let sent = calls(w, "sendMessage");
    let last = sent.iter().rev().find(|b| b.get("reply_markup").is_some()).cloned().unwrap();
    last["reply_markup"]["inline_keyboard"].as_array().unwrap().iter().flat_map(|r| r.as_array().unwrap().iter().map(|c| c["callback_data"].as_str().unwrap().to_string())).collect()
}

fn advance(w: &World, ms: i64) {
    w.clock.fetch_add(ms, Ordering::SeqCst);
}

fn tap(w: &World, data: &str) {
    w.tg.on_callback(&json!({"id": "cb", "from": {"id": OWNER}, "data": data, "message": {"message_id": 500}}));
}

#[test]
fn board_is_edited_in_place_only_when_it_changes() {
    let w = world();
    setup(&w, true);
    status(&w, json!([{"terminalId": "t1", "name": "app", "status": "working"}]));
    w.tg.on_update(&msg(OWNER, "/board", None));
    assert!(sent_texts(&w).iter().any(|t| t.contains("📋 Projects") && t.contains("🟢 <b>app</b> - 1 pane, 1 running")));
    let keys = last_keys(&w);
    assert!(keys.iter().all(|k| k.len() <= 64));
    assert_eq!(keys.iter().filter(|k| k.starts_with("bt:") || k.starts_with("bs:") || k.starts_with("bm:")).count(), 3);
    w.tg.board_tick();
    assert!(calls(&w, "editMessageText").is_empty());
    advance(&w, 60_000);
    w.tg.board_tick();
    assert!(calls(&w, "editMessageText").is_empty());
    status(&w, json!([{"terminalId": "t1", "name": "app", "status": "waiting"}]));
    advance(&w, 30_000);
    w.tg.board_tick();
    assert!(calls(&w, "editMessageText").is_empty());
    advance(&w, 30_000);
    w.tg.board_tick();
    let edits = calls(&w, "editMessageText");
    assert_eq!(edits.len(), 1);
    assert_eq!(edits[0]["message_id"], 500);
    assert!(edits[0]["text"].as_str().unwrap().contains("1 waiting for you"));
    assert!(edits[0]["reply_markup"]["inline_keyboard"].is_array());
    w.tg.stop();
}

#[test]
fn board_is_owner_only_and_one_per_chat() {
    let w = world();
    setup(&w, true);
    w.tg.lock().data.members = vec![json!({"id": 8, "name": "Eve", "level": "full"})];
    status(&w, json!([]));
    w.tg.on_update(&msg(8, "/board", None));
    assert!(w.tg.lock().boards.is_empty());
    w.tg.on_update(&msg(OWNER, "/board", None));
    w.tg.on_update(&msg(OWNER, "/board", None));
    assert_eq!(w.tg.lock().boards.len(), 1);
    assert!(calls(&w, "editMessageReplyMarkup").iter().any(|b| b["message_id"] == 500));
    w.tg.stop();
}

#[test]
fn mute_blocks_done_and_waiting_reports_for_two_hours() {
    let w = world();
    setup(&w, true);
    status(&w, json!([{"terminalId": "t1", "name": "app", "status": "idle"}]));
    w.tg.on_update(&msg(OWNER, "/board", None));
    let mute = last_keys(&w).into_iter().find(|k| k.starts_with("bm:")).unwrap();
    tap(&w, &mute);
    let answers = calls(&w, "answerCallbackQuery");
    assert!(answers.last().unwrap()["text"].as_str().unwrap().contains("muted until"));
    assert!(w.tg.is_muted(&proj("/p/app")));
    let ep = |id: &str| json!({"type": "telegram", "reason": "done", "terminalId": "t1", "episode": id, "cwd": proj("/p/app"), "worked": 600000, "name": "app"});
    assert!(!w.tg.handle(&ep("e1")));
    advance(&w, 2 * 3_600_000 + 1);
    assert!(!w.tg.is_muted(&proj("/p/app")));
    assert!(w.tg.handle(&ep("e2")));
    w.tg.stop();
}

#[test]
fn dem_counts_history_since_the_last_one_and_offers_buttons() {
    let w = world();
    setup(&w, true);
    status(&w, json!([{"terminalId": "t1", "name": "app", "status": "waiting"}]));
    let now = w.clock.load(Ordering::SeqCst);
    let iso = |ms: i64| crate::util::iso_string(ms as f64);
    let history = json!([
        {"id": "a", "title": "x", "cwd": proj("/p/app"), "endedAt": iso(now - 3_600_000), "workingMs": 5_400_000},
        {"id": "b", "title": "y", "cwd": proj("/p/app/src"), "endedAt": iso(now - 7_200_000)},
        {"id": "c", "title": "z", "cwd": proj("/p/app"), "endedAt": iso(now - 30 * 3_600_000)}
    ]);
    std::fs::write(w._dir.join("history.json"), history.to_string()).unwrap();
    w.tg.on_update(&msg(OWNER, "/dem", None));
    let text = sent_texts(&w).into_iter().find(|t| t.contains("Summary")).unwrap();
    assert!(text.contains("🟡 <b>app</b>: 2 session, ran 1h30; 1 waiting for you"), "{text}");
    let keys = last_keys(&w);
    assert!(keys[0].starts_with("dp:") && keys[1].starts_with("wq:"));
    assert_eq!(w.tg.lock().data.brief_mark, Some(now));
    tap(&w, &keys[1]);
    let list = calls(&w, "sendMessage").into_iter().last().unwrap();
    assert!(list["text"].as_str().unwrap().contains("Waiting for you"));
    assert!(list["reply_markup"]["inline_keyboard"][0][0]["callback_data"].as_str().unwrap().starts_with("fc:"));
    w.tg.stop();
}

#[test]
fn hourly_summary_is_silent_until_counts_change() {
    let w = world();
    setup(&w, true);
    let p = super::sanitize::sanitize_patch(&json!({"brief": {"morning": false, "hours": 1}})).unwrap();
    w.tg.set(&p);
    assert!(super::sanitize::sanitize_patch(&json!({"brief": {"morning": false, "hours": 3}})).is_none());
    status(&w, json!([{"terminalId": "t1", "name": "app", "status": "working"}]));
    let hourly = |w: &World| sent_texts(w).iter().filter(|t| t.contains("Hourly summary")).count();
    w.tg.brief_tick();
    assert_eq!(hourly(&w), 1);
    advance(&w, 3_600_000);
    w.tg.brief_tick();
    assert_eq!(hourly(&w), 1);
    status(&w, json!([{"terminalId": "t1", "name": "app", "status": "waiting"}]));
    advance(&w, 60_000);
    w.tg.brief_tick();
    assert_eq!(hourly(&w), 1);
    advance(&w, 5 * 60_000);
    w.tg.brief_tick();
    assert_eq!(hourly(&w), 2);
    w.tg.lock().data.quiet = json!({"enabled": true, "from": "00:00", "to": "23:59"});
    status(&w, json!([]));
    advance(&w, 2 * 3_600_000);
    w.tg.brief_tick();
    assert_eq!(hourly(&w), 2);
    w.tg.stop();
}

#[test]
fn load_replies_with_one_line_and_counts_working_panes() {
    let w = world();
    setup(&w, true);
    w.host_replies.lock().unwrap().insert("telegram.load".into(), json!({"cpu": 34.2, "ram": 50.0, "totalBytes": 17179869184u64, "usedBytes": 8589934592u64, "threads": 8}));
    status(&w, json!([{"terminalId": "t1", "name": "app", "status": "working"}, {"terminalId": "t2", "name": "b", "status": "idle"}]));
    w.tg.on_update(&msg(OWNER, "/load", None));
    assert!(sent_texts(&w).iter().any(|t| t == "🟢 CPU 34%, RAM 50% (8.0/16.0 GB), agent slots 1/3"), "{:?}", sent_texts(&w));
    w.host_replies.lock().unwrap().insert("telegram.load".into(), json!({"cpu": null, "ram": null}));
    w.tg.on_update(&msg(OWNER, "/load", None));
    assert!(sent_texts(&w).iter().any(|t| t.contains("not readable")));
    w.tg.stop();
}
