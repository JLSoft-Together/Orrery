use super::message::{command_of, read_message, Command};
use super::tests::{sent_texts, setup, world, OWNER};
use serde_json::{json, Value};

const TOKEN: &str = "12345:ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789";

fn private(from: i64, text: &str) -> Value {
    json!({"update_id": 2, "message": {"message_id": 11, "chat": {"id": from, "type": "private"}, "from": {"id": from, "first_name": if from == OWNER { "Jin" } else { "Eve" }}, "text": text, "date": 1_800_000_000}})
}

fn group(text: &str) -> Value {
    json!({"update_id": 3, "message": {"message_id": 12, "chat": {"id": -1009, "type": "supergroup"}, "from": {"id": OWNER, "first_name": "Jin"}, "text": text, "date": 1_800_000_000}})
}

fn parse(update: &Value) -> Option<Command> {
    command_of(&read_message(update, Some(99)).unwrap(), "OrreryBot")
}

#[test]
fn start_with_a_code_pairs_only_in_a_private_chat() {
    assert_eq!(parse(&private(OWNER, "/start 123456")), Some(Command::Pair("123456".into())));
    assert_eq!(parse(&private(OWNER, "/start")), Some(Command::Help));
    assert_eq!(parse(&private(OWNER, "/start 12345")), None);
    assert_eq!(parse(&private(OWNER, "/start abcdef")), None);
    assert_eq!(parse(&group("/start@OrreryBot 123456")), Some(Command::Help));
    assert_eq!(parse(&group("/start@OrreryBot orrery")), Some(Command::Help));
    assert_eq!(parse(&group("@OrreryBot pair 123456")), Some(Command::Pair("123456".into())));
}

#[test]
fn deep_link_start_pairs_with_the_same_rules_as_pair() {
    let w = world();
    setup(&w, false);
    w.tg.lock().data.owner = None;
    let code = w.tg.pair(true)["state"]["pairCode"].as_str().unwrap().to_string();
    let wrong = if code == "000000" { "111111" } else { "000000" };
    w.tg.on_update(&group(&format!("/start@OrreryBot {code}")));
    assert!(w.tg.lock().data.owner.is_none());
    for _ in 0..5 {
        w.tg.on_update(&private(8, &format!("/start {wrong}")));
    }
    w.tg.on_update(&private(8, &format!("/start {code}")));
    assert!(w.tg.lock().data.owner.is_none());
    w.tg.on_update(&private(OWNER, &format!("/start {code}")));
    assert_eq!(w.tg.lock().data.owner, Some((OWNER, "Jin".into())));
    assert!(sent_texts(&w).iter().any(|t| t.starts_with("🔗 Paired with Jin.")));
    assert!(w.tg.state()["pairCode"].is_null());
    w.tg.stop();
}

#[test]
fn an_expired_code_does_not_pair() {
    let w = world();
    setup(&w, false);
    w.tg.lock().data.owner = None;
    let code = w.tg.pair(true)["state"]["pairCode"].as_str().unwrap().to_string();
    w.tg.lock().pair_until = Some(0);
    w.tg.on_update(&private(OWNER, &format!("/start {code}")));
    assert!(w.tg.lock().data.owner.is_none());
    w.tg.stop();
}

#[test]
fn a_new_token_is_checked_saved_and_switched_on() {
    let w = world();
    let p = super::sanitize::sanitize_patch(&json!({"token": TOKEN})).unwrap();
    let res = w.tg.set(&p);
    assert_eq!(res["ok"], true);
    assert_eq!(res["state"]["bot"], "OrreryBot");
    assert_eq!(res["state"]["enabled"], true);
    assert!(!res.to_string().contains(TOKEN));
    let get_me = w.http.calls.lock().unwrap().iter().filter(|(m, _)| m == "getMe").count();
    assert_eq!(get_me, 1);
    w.tg.stop();
}

#[test]
fn a_token_telegram_refuses_is_not_saved() {
    let w = world();
    *w.http.reply.lock().unwrap() = Box::new(|m: &str, _b: &Value| if m == "getMe" { (401, json!({"ok": false, "description": "Unauthorized"})) } else { (200, json!({"ok": true, "result": true})) });
    let p = super::sanitize::sanitize_patch(&json!({"token": TOKEN})).unwrap();
    assert_eq!(w.tg.set(&p), json!({"ok": false, "error": "invalid-token"}));
    assert!(w.tg.token().is_none());
    assert!(!w.tg.lock().data.enabled);
    w.tg.stop();
}

#[test]
fn a_token_saved_offline_stays_off_until_checked() {
    let w = world();
    *w.http.reply.lock().unwrap() = Box::new(|m: &str, _b: &Value| if m == "getMe" { (500, json!({"ok": false})) } else { (200, json!({"ok": true, "result": true})) });
    let p = super::sanitize::sanitize_patch(&json!({"token": TOKEN})).unwrap();
    let res = w.tg.set(&p);
    assert_eq!(res["state"]["configured"], true);
    assert_eq!(res["state"]["enabled"], false);
    w.tg.stop();
}
