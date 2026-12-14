use super::tests::{proj, sent_texts, setup, world, World, OWNER};
use serde_json::{json, Value};

fn calls(w: &World, method: &str) -> Vec<Value> {
    w.http.calls.lock().unwrap().iter().filter(|(m, _)| m == method).map(|(_, b)| b.clone()).collect()
}

fn host(w: &World, method: &str) -> Vec<Value> {
    w.host_calls.lock().unwrap().iter().filter(|(m, _)| m == method).map(|(_, p)| p.clone()).collect()
}

fn reply(w: &World, method: &str, v: Value) {
    w.host_replies.lock().unwrap().insert(method.into(), v);
}

fn keys(w: &World) -> Vec<String> {
    let sent = calls(w, "sendMessage");
    let last = sent.iter().rev().find(|b| b.get("reply_markup").is_some()).cloned().unwrap();
    last["reply_markup"]["inline_keyboard"].as_array().unwrap().iter().flat_map(|r| r.as_array().unwrap().iter().map(|c| c["callback_data"].as_str().unwrap().to_string())).collect()
}

fn tap(w: &World, from: i64, data: &str) {
    w.tg.on_callback(&json!({"id": "cb", "from": {"id": from}, "data": data, "message": {"message_id": 500}}));
}

fn last_answer(w: &World) -> String {
    calls(w, "answerCallbackQuery").last().unwrap()["text"].as_str().unwrap_or("").to_string()
}

fn with_templates(w: &World) {
    let p = super::sanitize::sanitize_patch(&json!({"templates": [{"id": "a1", "label": "Go on", "text": "yes, go on"}, {"id": "b2", "label": "Stop", "text": "stop here"}]})).unwrap();
    assert_eq!(w.tg.set(&p)["ok"], true);
    assert_eq!(w.tg.state()["templates"][1]["label"], "Stop");
    w.tg.lock().links = vec![json!({"pane": "pty-a", "terminal": "t1", "preset": "claude", "cwd": proj("/p/app"), "name": "app"})];
    w.tg.lock().panes_seen = true;
}

fn wait(w: &World, episode: &str, reason: &str) {
    assert!(w.tg.handle(&json!({"type": "telegram", "episode": episode, "reason": reason, "terminalId": "t1", "name": "app", "cwd": proj("/p/app"), "since": 5, "tool": "Bash"})));
}

#[test]
fn a_template_tap_types_into_the_pane_still_waiting() {
    let w = world();
    setup(&w, true);
    with_templates(&w);
    wait(&w, "w1", "waiting");
    let tp: Vec<String> = keys(&w).into_iter().filter(|k| k.starts_with("tp:")).collect();
    assert_eq!(tp.len(), 2);
    assert!(tp.iter().all(|k| k.len() <= 64));
    reply(&w, "telegram.terminals", json!([{"id": "t1", "status": "waiting", "since": 5, "waitingFor": "input needed"}]));
    reply(&w, "telegram.type", json!(true));
    tap(&w, OWNER, &tp[0]);
    let typed = host(&w, "telegram.type");
    assert_eq!(typed.len(), 1);
    assert_eq!(typed[0]["pane"], "pty-a");
    assert_eq!(typed[0]["submit"], true);
    assert!(typed[0]["data"].as_str().unwrap().contains("yes, go on"));
    assert_eq!(last_answer(&w), "Sent");
    assert!(sent_texts(&w).iter().any(|t| t.contains("Sent template <b>Go on</b> to <b>app</b>")));
    tap(&w, OWNER, &tp[1]);
    assert_eq!(host(&w, "telegram.type").len(), 1);
    w.tg.stop();
}

#[test]
fn a_tap_on_a_newer_wait_or_a_permission_is_no_longer_valid() {
    let w = world();
    setup(&w, true);
    with_templates(&w);
    wait(&w, "w1", "question");
    let tp = keys(&w).into_iter().find(|k| k.starts_with("tp:")).unwrap();
    reply(&w, "telegram.terminals", json!([{"id": "t1", "status": "waiting", "since": 9, "waitingFor": "input needed"}]));
    reply(&w, "telegram.type", json!(true));
    tap(&w, OWNER, &tp);
    assert_eq!(last_answer(&w), "No longer valid");
    wait(&w, "w2", "waiting");
    let tp = keys(&w).into_iter().find(|k| k.starts_with("tp:")).unwrap();
    reply(&w, "telegram.terminals", json!([{"id": "t1", "status": "waiting", "since": 5, "waitingFor": "permission prompt"}]));
    tap(&w, OWNER, &tp);
    assert_eq!(last_answer(&w), "No longer valid");
    assert!(host(&w, "telegram.type").is_empty());
    wait(&w, "w3", "permission");
    assert!(keys(&w).iter().all(|k| !k.starts_with("tp:")));
    w.tg.stop();
}

#[test]
fn only_the_owner_taps_and_a_busy_pane_goes_through_the_page() {
    let w = world();
    setup(&w, true);
    with_templates(&w);
    w.tg.lock().data.members = vec![json!({"id": 8, "name": "Eve", "level": "full"})];
    wait(&w, "w1", "waiting");
    let tp = keys(&w).into_iter().find(|k| k.starts_with("tp:")).unwrap();
    reply(&w, "telegram.terminals", json!([{"id": "t1", "status": "waiting", "since": 5}]));
    tap(&w, 8, &tp);
    assert!(host(&w, "telegram.terminals").is_empty());
    w.tg.lock().links[0]["busy"] = json!(true);
    *w.answer.lock().unwrap() = json!({"ok": true, "action": "answer", "name": "app", "submitted": true});
    tap(&w, OWNER, &tp);
    assert!(host(&w, "telegram.type").is_empty());
    let asked = w.asks.lock().unwrap().clone();
    let last = asked.last().unwrap();
    assert_eq!(last["action"], "answer");
    assert_eq!(last["text"], "yes, go on");
    assert_eq!(last["target"]["sessionId"], "pty-a");
    assert_eq!(last_answer(&w), "Sent");
    w.tg.stop();
}

#[test]
fn a_repeated_run_failure_says_how_often_it_was_seen() {
    let w = world();
    setup(&w, false);
    let fail = |id: &str| json!({"id": id, "cwd": proj("/p/app"), "configName": "app", "state": "failed", "failure": {"code": "build", "detail": format!("Gradle task failed after {id}0 ms")}});
    assert!(w.tg.run_failed_report(&fail("1")));
    assert!(!sent_texts(&w).last().unwrap().contains("Seen"));
    assert!(w.tg.run_failed_report(&fail("2")));
    assert!(sent_texts(&w).last().unwrap().contains("🔁 Seen 2 times, last on"));
    w.tg.stop();
}
