use super::fast::{clean_prompt, clean_send, owns, paste_data, unique_names, with_notice};
use super::tests::{msg, proj, sent_texts, setup, world, World, OWNER};
use serde_json::{json, Value};

const AGENT: &str = "0f8fad5b-d9cb-469f-a165-70867728950e";

fn link(busy: bool) -> Value {
    let mut l = json!({"agent": AGENT, "pane": "P1", "terminal": "T1", "name": "app", "cwd": proj("/p/app"), "preset": "claude"});
    if busy {
        l["busy"] = json!(true);
    }
    l
}

fn reply(w: &World, method: &str, v: Value) {
    w.host_replies.lock().unwrap().insert(method.to_string(), v);
}

fn calls(w: &World, method: &str) -> Vec<Value> {
    w.host_calls.lock().unwrap().iter().filter(|(m, _)| m == method).map(|(_, p)| p.clone()).collect()
}

fn ready_pane(w: &World, status: &str, busy: bool) {
    w.tg.set_panes(&[link(busy)]);
    reply(w, "telegram.terminals", json!([{"id": "T1", "status": status, "since": 1_799_999_000_000i64}]));
    reply(w, "telegram.type", json!(true));
    reply(w, "telegram.ask", json!({"ok": false, "error": "offline"}));
    reply(w, "telegram.ptys", json!([{"id": "P1", "preset": "claude", "cwd": proj("/p/app")}]));
}

#[test]
fn an_agent_pane_not_yet_linked_in_the_project_leaves_the_choice_to_the_page() {
    for text in ["@OrreryBot fix the bug", "@OrreryBot status"] {
        let w = world();
        setup(&w, true);
        ready_pane(&w, "idle", false);
        reply(&w, "telegram.ptys", json!([{"id": "P1", "preset": "claude", "cwd": proj("/p/app")}, {"id": "P2", "preset": "codex", "cwd": proj("/p/app/src")}]));
        w.tg.on_update(&msg(OWNER, text, None));
        assert!(calls(&w, "telegram.type").is_empty(), "{text}");
        assert_eq!(w.asks.lock().unwrap().len(), 1, "{text}");
        w.tg.stop();
    }
}

#[test]
fn other_projects_and_non_agent_panes_do_not_block_the_fast_path() {
    let w = world();
    setup(&w, true);
    ready_pane(&w, "idle", false);
    reply(&w, "telegram.ptys", json!([{"id": "P1", "preset": "claude", "cwd": proj("/p/app")}, {"id": "S1", "preset": "shell", "cwd": proj("/p/app")}, {"id": "D1", "preset": "deepseek", "cwd": proj("/p/app")}, {"id": "O1", "preset": "claude", "cwd": proj("/p/other")}]));
    w.tg.on_update(&msg(OWNER, "@OrreryBot fix the bug", None));
    assert_eq!(calls(&w, "telegram.type").len(), 1);
    assert!(w.asks.lock().unwrap().is_empty());
    w.tg.stop();
}

#[test]
fn an_unknown_pty_list_leaves_the_message_to_the_page() {
    for ptys in [None, Some(json!(null))] {
        let w = world();
        setup(&w, true);
        ready_pane(&w, "idle", false);
        w.host_replies.lock().unwrap().remove("telegram.ptys");
        if let Some(v) = ptys.clone() {
            reply(&w, "telegram.ptys", v);
        }
        w.tg.on_update(&msg(OWNER, "@OrreryBot fix the bug", None));
        assert!(calls(&w, "telegram.type").is_empty(), "{ptys:?}");
        assert_eq!(w.asks.lock().unwrap().len(), 1, "{ptys:?}");
        w.tg.stop();
    }
}

#[test]
fn a_message_is_typed_into_the_pane_without_asking_the_page() {
    let w = world();
    setup(&w, true);
    ready_pane(&w, "working", false);
    w.tg.on_update(&msg(OWNER, "@OrreryBot fix the bug", None));
    assert!(w.asks.lock().unwrap().is_empty());
    let typed = calls(&w, "telegram.type");
    assert_eq!(typed.len(), 1);
    assert_eq!(typed[0]["pane"], "P1");
    assert_eq!(typed[0]["submit"], true);
    let data = typed[0]["data"].as_str().unwrap();
    assert!(data.starts_with("\x1b[200~fix the bug\r\r(Sent from Telegram.") && data.ends_with("\x1b[201~"), "{data:?}");
    assert!(sent_texts(&w).iter().any(|t| t.contains("Sent to <b>app</b>")));
    let events = w.events.lock().unwrap().clone();
    assert!(events.iter().any(|e| e["typed"]["pane"] == "P1" && e["typed"]["from"] == "Jin"));
    w.tg.stop();
}

#[test]
fn status_is_answered_from_the_pane_list() {
    let w = world();
    setup(&w, true);
    ready_pane(&w, "idle", false);
    w.tg.on_update(&msg(OWNER, "@OrreryBot status", None));
    assert!(w.asks.lock().unwrap().is_empty());
    assert!(sent_texts(&w).iter().any(|t| t.contains("app")));
    assert_eq!(calls(&w, "telegram.terminals")[0]["ids"], json!(["T1"]));
    w.tg.stop();
}

#[test]
fn a_busy_or_waiting_pane_is_left_to_the_page() {
    for (status, busy) in [("idle", true), ("waiting", false)] {
        let w = world();
        setup(&w, true);
        ready_pane(&w, status, busy);
        w.tg.on_update(&msg(OWNER, "@OrreryBot fix the bug", None));
        assert!(calls(&w, "telegram.type").is_empty(), "{status} {busy}");
        assert_eq!(w.asks.lock().unwrap().len(), 1, "{status} {busy}");
        assert!(sent_texts(&w).iter().any(|t| t.contains("no window right now")), "{status} {busy}");
        w.tg.stop();
    }
}

#[test]
fn an_answer_button_types_without_the_page() {
    let w = world();
    setup(&w, true);
    ready_pane(&w, "idle", false);
    let req = json!({"action": "answer", "project": proj("/p/app"), "target": {"kind": "pane", "sessionId": "P1"}, "text": " yes\r\nplease\u{7} ", "from": "Jin"});
    let res = w.tg.answer_here(&req).unwrap();
    assert_eq!(res, json!({"ok": true, "action": "answer", "name": "app", "submitted": true}));
    assert_eq!(calls(&w, "telegram.type")[0]["data"], "\x1b[200~yes\rplease\x1b[201~");
    let gone = json!({"action": "answer", "project": proj("/p/app"), "target": {"kind": "pane", "sessionId": "P9"}, "text": "yes"});
    assert!(w.tg.answer_here(&gone).is_none());
    w.tg.stop();
}

#[test]
fn a_slow_page_gets_a_notice_and_then_the_result() {
    let w = world();
    setup(&w, true);
    reply(&w, "telegram.ask", json!({"ok": false, "error": "slow", "ask": "A1"}));
    reply(&w, "telegram.askWait", json!({"ok": true, "action": "send", "name": "app", "queued": false, "terminalId": "t1"}));
    w.tg.on_update(&msg(OWNER, "@OrreryBot fix the bug", None));
    assert_eq!(calls(&w, "telegram.askWait"), vec![json!({"ask": "A1"})]);
    let texts = sent_texts(&w);
    let notice = texts.iter().position(|t| t.starts_with("⏳ Opening Orrery")).unwrap();
    let done = texts.iter().position(|t| t.contains("Sent to <b>app</b>")).unwrap();
    assert!(notice < done);
    w.tg.stop();
}

#[test]
fn a_sleeping_session_gets_its_own_notice_and_a_failure_is_told() {
    let w = world();
    setup(&w, true);
    reply(&w, "telegram.ask", json!({"ok": false, "error": "slow", "ask": "wake-1", "pane": true}));
    reply(&w, "telegram.askWait", json!({"ok": false, "error": "asleep"}));
    w.tg.on_update(&msg(OWNER, "@OrreryBot fix the bug", None));
    let texts = sent_texts(&w);
    assert!(texts.iter().any(|t| t.contains("That session was asleep")), "{texts:?}");
    assert!(texts.iter().any(|t| t.contains("was not ready in time")), "{texts:?}");
    assert!(!texts.iter().any(|t| t.contains("Opening Orrery")));
    w.tg.stop();
}

#[test]
fn a_page_that_never_answers_says_why() {
    for (error, text) in [("noReply", "did not answer within 60 seconds"), ("loading", "still loading after 60 seconds"), ("offline", "no window right now"), ("dup", "reloaded while running this command")] {
        let w = world();
        setup(&w, true);
        reply(&w, "telegram.ask", json!({"ok": false, "error": "slow", "ask": "A2"}));
        reply(&w, "telegram.askWait", json!({"ok": false, "error": error}));
        w.tg.on_update(&msg(OWNER, "@OrreryBot fix the bug", None));
        let texts = sent_texts(&w);
        assert!(texts.iter().any(|t| t.contains(text)), "{error}: {texts:?}");
        assert!(!texts.iter().any(|t| t.contains("window closed?")));
        w.tg.stop();
    }
}

#[test]
fn a_background_ask_does_not_wait_for_a_slow_page() {
    let w = world();
    setup(&w, true);
    reply(&w, "telegram.ask", json!({"ok": false, "error": "slow", "ask": "A3"}));
    let res = w.tg.ask(json!({"id": "x", "action": "status", "project": proj("/p/app")}));
    assert_eq!(res, json!({"ok": false, "error": "noReply"}));
    assert!(calls(&w, "telegram.askWait").is_empty());
    let inside = with_notice("-100", Some(5), || w.tg.ask(json!({"id": "y", "action": "status", "project": proj("/p/app")})));
    assert_eq!(inside["ok"], false);
    assert_eq!(calls(&w, "telegram.askWait").len(), 1);
    w.tg.stop();
}

#[test]
fn text_helpers_match_the_page() {
    assert_eq!(paste_data("/compact"), "/compact");
    assert_eq!(paste_data("/compact\nnow"), "\x1b[200~/compact\rnow\x1b[201~");
    assert_eq!(paste_data("a\r\nb"), "\x1b[200~a\rb\x1b[201~");
    assert_eq!(clean_send("a\u{1b}[31mb\tc\n"), "a[31mb\tc\n");
    assert_eq!(clean_prompt("  hi\r\nthere\u{0}  "), "hi\nthere");
    assert_eq!(clean_prompt(&"x".repeat(9000)).len(), 8000);
    let (p, n) = (proj("/p/app"), proj("/p/app/sub"));
    assert!(owns(&proj("/p/app/src"), &p, &[]));
    assert!(!owns(&proj("/p/app/sub/x"), &p, std::slice::from_ref(&n)));
    assert!(!owns(&proj("/p/other"), &p, &[]));
    let mut panes = vec![json!({"name": "a"}), json!({"name": "a"}), json!({"name": "b"})];
    unique_names(&mut panes);
    assert_eq!(panes, vec![json!({"name": "a #1"}), json!({"name": "a #2"}), json!({"name": "b"})]);
}

#[test]
fn pane_links_keep_preset_and_busy_only_when_valid() {
    let raw = json!([
        {"agent": AGENT, "pane": "P1", "terminal": "T1", "preset": "claude", "busy": true},
        {"agent": AGENT, "pane": "P2", "preset": "rm -rf", "busy": "yes"}
    ]);
    let links = super::sanitize::sanitize_pane_links(&raw).unwrap();
    assert_eq!(links[0]["preset"], "claude");
    assert_eq!(links[0]["busy"], true);
    assert!(links[1].get("preset").is_none() && links[1].get("busy").is_none());
}
