use super::tests::{proj, sent_texts, setup, world, World, OWNER};
use serde_json::{json, Value};

fn calls(w: &World, method: &str) -> Vec<Value> {
    w.http.calls.lock().unwrap().iter().filter(|(m, _)| m == method).map(|(_, b)| b.clone()).collect()
}

fn adopt_ops(w: &World) -> Vec<String> {
    w.host_calls.lock().unwrap().iter().filter(|(m, _)| m == "telegram.adopt").map(|(_, p)| p["op"].as_str().unwrap_or("").to_owned()).collect()
}

fn reply(w: &World, v: Value) {
    w.host_replies.lock().unwrap().insert("telegram.adopt".into(), v);
}

fn all_keys(w: &World) -> Vec<String> {
    calls(w, "sendMessage").iter().filter_map(|b| b["reply_markup"]["inline_keyboard"].as_array().cloned()).flatten().flat_map(|r| r.as_array().cloned().unwrap_or_default()).filter_map(|c| c["callback_data"].as_str().map(str::to_owned)).collect()
}

fn tap(w: &World, from: i64, data: &str) {
    w.tg.on_callback(&json!({"id": "cb", "from": {"id": from}, "data": data, "message": {"message_id": 500}}));
}

fn wait(w: &World, episode: &str) {
    assert!(w.tg.handle(&json!({"type": "telegram", "episode": episode, "reason": "waiting", "terminalId": "t1", "name": "app", "cwd": proj("/p/app"), "since": 5, "tool": "Bash"})));
}

fn linked(w: &World) {
    w.tg.lock().links = vec![json!({"pane": "pty-a", "terminal": "t9", "preset": "claude", "cwd": proj("/p/app"), "name": "app"})];
    w.tg.lock().panes_seen = true;
}

#[test]
fn an_external_session_gets_open_in_orrery_and_yes_confirms_once() {
    let w = world();
    setup(&w, true);
    linked(&w);
    reply(&w, json!({"ok": true, "external": true, "plan": "idle", "title": "app", "stamp": "s1", "flow": "f1", "stage": "open"}));
    wait(&w, "e1");
    let oa = all_keys(&w).into_iter().find(|k| k.starts_with("oa:")).expect("oa button");
    tap(&w, OWNER, &oa);
    assert!(sent_texts(&w).iter().any(|t| t.contains("Close the agent in the outside terminal and open <b>app</b> in Orrery?")));
    let keys = all_keys(&w);
    let yes = keys.iter().find(|k| k.starts_with("oy:")).cloned().unwrap();
    assert!(keys.iter().any(|k| k.starts_with("on:")));
    assert_eq!(adopt_ops(&w).iter().filter(|o| *o == "confirm").count(), 0);
    tap(&w, OWNER, &yes);
    let confirm: Vec<Value> = w.host_calls.lock().unwrap().iter().filter(|(m, p)| m == "telegram.adopt" && p["op"] == "confirm").map(|(_, p)| p.clone()).collect();
    assert_eq!(confirm, vec![json!({"op": "confirm", "terminalId": "t1", "stamp": "s1"})]);
    assert!(sent_texts(&w).iter().any(|t| t.contains("Opened <b>app</b> in Orrery.")));
    tap(&w, OWNER, &yes);
    assert_eq!(adopt_ops(&w).iter().filter(|o| *o == "confirm").count(), 1);
    w.tg.stop();
}

#[test]
fn no_cancels_and_a_session_in_a_pane_gets_no_button() {
    let w = world();
    setup(&w, true);
    linked(&w);
    reply(&w, json!({"ok": true, "external": true, "plan": "busy", "title": "app", "stamp": "s1"}));
    wait(&w, "e1");
    let oa = all_keys(&w).into_iter().find(|k| k.starts_with("oa:")).unwrap();
    tap(&w, OWNER, &oa);
    assert!(sent_texts(&w).iter().any(|t| t.contains("is running a turn. Orrery waits until it is idle")));
    let no = all_keys(&w).into_iter().find(|k| k.starts_with("on:")).unwrap();
    tap(&w, OWNER, &no);
    assert!(!adopt_ops(&w).iter().any(|o| o == "confirm"));
    reply(&w, json!({"ok": true, "external": false}));
    let before = all_keys(&w).iter().filter(|k| k.starts_with("oa:")).count();
    wait(&w, "e2");
    assert_eq!(all_keys(&w).iter().filter(|k| k.starts_with("oa:")).count(), before);
    w.tg.stop();
}

#[test]
fn only_the_owner_may_open_in_orrery_and_refusals_carry_the_reason() {
    let w = world();
    setup(&w, true);
    linked(&w);
    w.tg.lock().data.members = vec![json!({"id": 8, "name": "Eve", "level": "full"})];
    reply(&w, json!({"ok": true, "external": true}));
    wait(&w, "e1");
    let oa = all_keys(&w).into_iter().find(|k| k.starts_with("oa:")).unwrap();
    tap(&w, 8, &oa);
    assert!(!adopt_ops(&w).iter().any(|o| o == "start"));
    reply(&w, json!({"ok": false, "error": "inPane"}));
    tap(&w, OWNER, &oa);
    let last = calls(&w, "answerCallbackQuery").last().unwrap()["text"].as_str().unwrap_or("").to_owned();
    assert_eq!(last, "the session is already in an Orrery pane");
    assert!(!all_keys(&w).iter().any(|k| k.starts_with("oy:")));
    w.tg.stop();
}

#[test]
fn a_session_without_messages_is_never_told_its_history_stays() {
    use super::adopt::ask_text;
    for plan in ["idle", "gone"] {
        for vi in [true, false] {
            let text = ask_text(vi, plan, "a<b", true);
            assert!(text.contains("<b>a&lt;b</b>") && !text.contains("Lịch sử") && !text.contains("History"), "{text}");
        }
    }
    assert!(ask_text(true, "idle", "a", false).contains("Lịch sử giữ nguyên"));
}

#[test]
fn result_texts_cover_waiting_and_failures() {
    use super::adopt::{is_final, result_html};
    assert!(result_html(true, "a", &json!({"ok": true, "stage": "open"})).contains("Đã mở <b>a</b> trong Orrery"));
    assert!(result_html(false, "a", &json!({"ok": true, "stage": "failed", "reason": "timeout"})).contains("waited too long"));
    assert!(result_html(true, "a", &json!({"ok": false, "error": "newTurn"})).contains("turn mới"));
    assert!(super::adopt::fresh_note(false).contains("new agent") && super::adopt::fresh_note(true).contains("agent mới"));
    assert!(!is_final(&json!({"ok": true, "stage": "waiting"})));
    assert!(is_final(&json!({"ok": true, "stage": "canceled"})));
    assert!(is_final(&json!({"ok": false})));
    for vi in [true, false] {
        for kind in super::adopt::KINDS {
            let l = super::adopt::label(vi, kind).unwrap();
            assert!(!l.contains('\u{2014}') && !l.contains('\u{00b7}'));
        }
    }
}
