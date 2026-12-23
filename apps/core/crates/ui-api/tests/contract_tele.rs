#[allow(dead_code)]
mod common;
#[allow(dead_code)]
mod rd;

use core_desk::{DeskError, HostFn};
use rd::{assert_rows, assert_same, check_fixtures, record, run_pairs_host, s, Row, Step};
use serde_json::{json, Value};
use std::sync::{Arc, Mutex};
use ui_api::git::fwd::NoArgs;
use ui_api::telegram::*;
use ui_api::wire::StrArg;

fn sealed() -> &'static Mutex<Vec<String>> {
    static S: Mutex<Vec<String>> = Mutex::new(Vec::new());
    &S
}

fn host(confirm: bool) -> HostFn {
    Arc::new(move |method: &str, params: Value| -> Result<Value, DeskError> {
        Ok(match method {
            "keychain.available" => json!(true),
            "keychain.seal" => {
                let mut all = sealed().lock().unwrap();
                all.push(params["plain"].as_str().unwrap_or("").to_string());
                json!(format!("sealed:{}", all.len() - 1))
            }
            "keychain.unseal" => {
                let idx = params["sealed"].as_str().and_then(|s| s.strip_prefix("sealed:")).and_then(|n| n.parse::<usize>().ok());
                idx.and_then(|i| sealed().lock().unwrap().get(i).cloned()).map(Value::from).unwrap_or(Value::Null)
            }
            "telegram.locale" => json!("en"),
            "telegram.confirmCommand" => json!(confirm),
            _ => Value::Null,
        })
    })
}

const SESSION: &str = "0123abcd-0000-4000-8000-00000000abcd";
const OTHER: &str = "0123abcd-0000-4000-8000-00000000beef";

fn prep() {
    std::env::set_var("CCM_TELEGRAM_URL_OVERRIDE", "http://127.0.0.1:1");
    std::env::remove_var("CCM_TELEGRAM_MTPROTO");
}

fn steps() -> Vec<Step> {
    vec![
        s("ccm:telegram-state", json!([])),
        s("ccm:telegram-set", json!([{"includeReply": false, "digest": true, "waiting": true, "doneMinutes": 3, "quiet": {"enabled": true, "from": "22:00", "to": "06:00"}, "summary": {"enabled": true, "at": "20:30"}, "alerts": false, "pinStatus": true, "topicIcons": true, "bigFiles": true, "apiId": 12345, "stranger": {"enabled": false, "text": "hi"}, "members": [{"id": 111, "name": "Alice", "level": "read"}, {"id": 222, "name": "Bob", "level": "full"}]}])),
        s("ccm:telegram-state", json!([])),
        s("ccm:telegram-set", json!([{"apiId": null}])),
        s("ccm:telegram-set", json!([{"doneMinutes": 7}])),
        s("ccm:telegram-set", json!([{"enabled": "yes"}])),
        s("ccm:telegram-set", json!([{"token": "bad-token"}])),
        s("ccm:telegram-set", json!([{"apiHash": "00112233445566778899aabbccddeeff"}])),
        s("ccm:telegram-set", json!([{"apiHash": "zz"}])),
        s("ccm:telegram-set", json!(["x"])),
        s("ccm:telegram-route-set", json!([{"project": "<BASE>/proj", "link": "-1001234567:12", "label": "Demo"}])),
        s("ccm:telegram-route-set", json!([{"project": "<BASE>/droid", "chatId": "-1001234567", "threadId": 5}])),
        s("ccm:telegram-route-set", json!([{"project": "<BASE>/proj", "link": "https://evil.example/c/1"}])),
        s("ccm:telegram-route-set", json!([{"project": "", "link": "-1001234567"}])),
        s("ccm:telegram-session-route-set", json!([{"session": SESSION, "name": "Main", "project": "<BASE>/proj", "chatId": "-1001234567", "threadId": 20, "keep": true}])),
        s("ccm:telegram-session-route-set", json!([{"session": OTHER, "project": "<BASE>/proj", "link": "-1001234567:21"}])),
        s("ccm:telegram-session-route-set", json!([{"session": "nope", "project": "<BASE>/proj", "chatId": "-1001234567"}])),
        s("ccm:telegram-state", json!([])),
        s("ccm:telegram-panes", json!([[{"agent": SESSION, "pane": "p1", "terminal": "t1", "name": "Main", "cwd": "<BASE>/proj"}, {"agent": "bad"}]])),
        s("ccm:telegram-panes", json!(["x"])),
        s("ccm:telegram-test", json!(["<BASE>/proj", null])),
        s("ccm:telegram-test", json!([null, SESSION])),
        s("ccm:telegram-discover", json!([true])),
        s("ccm:telegram-discover", json!([false])),
        s("ccm:telegram-create-topic", json!([{"chatId": "-1001234567", "project": "<BASE>/proj", "name": "Build"}])),
        s("ccm:telegram-create-topic", json!([{"chatId": "bad", "project": "<BASE>/proj", "name": "Build"}])),
        s("ccm:telegram-user", json!([{"action": "code", "phone": "+84901234567"}])),
        s("ccm:telegram-user", json!([{"action": "signin", "code": "12345"}])),
        s("ccm:telegram-user", json!([{"action": "password", "password": "fake-pass"}])),
        s("ccm:telegram-user", json!([{"action": "logout"}])),
        s("ccm:telegram-user", json!([{"action": "code", "phone": "x"}])),
        s("ccm:telegram-pair", json!([false])),
        s("ccm:telegram-pair", json!([true])),
        s("ccm:telegram-unpair", json!([])),
        s("ccm:telegram-check-token", json!(["bad"])),
        s("ccm:telegram-check-token", json!(["123456:FAKEFAKEFAKEFAKEFAKEFAKEFAKEFAKE0"])),
        s("ccm:telegram-route-remove", json!(["<BASE>/droid"])),
        s("ccm:telegram-route-remove", json!([""])),
        s("ccm:telegram-session-route-remove", json!([OTHER])),
        s("ccm:telegram-session-route-remove", json!(["nope"])),
        s("ccm:telegram-state", json!([])),
    ]
}

fn command_steps() -> Vec<Step> {
    vec![s("ccm:telegram-command", json!([])), s("ccm:telegram-receive-command", json!([]))]
}

fn table() -> Vec<Row> {
    vec![
        row!("ccm:telegram-state", NoArgs, TelegramState),
        row!("ccm:telegram-set", TelegramSetReq, TelegramOutcome<TelegramStateOk>),
        row!("ccm:telegram-route-set", TelegramRouteSetReq, TelegramOutcome<TelegramStateOk>),
        row!("ccm:telegram-route-remove", StrArg, TelegramOutcome<TelegramStateOk>),
        row!("ccm:telegram-test", TelegramTestReq, TelegramOutcome<TelegramTestOk>),
        row!("ccm:telegram-command", NoArgs, TelegramOutcome<TelegramStateOk>),
        row!("ccm:telegram-discover", TelegramDiscoverReq, TelegramOutcome<TelegramChatsOk>),
        row!("ccm:telegram-user", TelegramUserReq, TelegramOutcome<TelegramUserOk>),
        row!("ccm:telegram-create-topic", TelegramCreateTopicReq, TelegramOutcome<TelegramTopicOk>),
        row!("ccm:telegram-pair", TelegramPairReq, TelegramOutcome<TelegramStateOk>),
        row!("ccm:telegram-unpair", NoArgs, TelegramOutcome<TelegramStateOk>),
        row!("ccm:telegram-receive-command", NoArgs, TelegramOutcome<TelegramStateOk>),
        row!("ccm:telegram-session-route-set", TelegramSessionRouteSetReq, TelegramOutcome<TelegramStateOk>),
        row!("ccm:telegram-session-route-remove", StrArg, TelegramOutcome<TelegramStateOk>),
        row!("ccm:telegram-panes", TelegramPanesReq, bool),
        row!("ccm:telegram-check-token", StrArg, TelegramOutcome<TelegramTestOk>),
    ]
}

fn full_state() -> Value {
    json!({
        "receiving": true,
        "owner": {"id": 777, "name": "Owner"},
        "pairCode": "123456",
        "pairUntil": 1700000300000.0,
        "ignored": 2,
        "receiveInstalled": true,
        "enabled": true,
        "configured": true,
        "keychain": true,
        "bot": "demo_bot",
        "includeReply": true,
        "digest": false,
        "waiting": true,
        "doneMinutes": 5,
        "routes": [{"project": "/p", "label": "P", "chatId": "-1001234567", "threadId": 12, "where": "G > T", "broken": true, "lastSentAt": 1700000000000.0, "lastError": "chat"}, {"project": "/q", "label": "Q", "chatId": "@grp", "threadId": null}],
        "commandInstalled": true,
        "lastError": "network",
        "pollConflict": true,
        "quiet": {"enabled": true, "from": "22:00", "to": "06:00"},
        "summary": {"enabled": false, "at": "21:00"},
        "alerts": true,
        "pinStatus": false,
        "topicIcons": true,
        "health": {"lastSentAt": 1, "lastReceivedAt": 2, "lastPollAt": 3, "sentToday": 4, "errorsToday": 5},
        "userAccount": "Alice",
        "bigFiles": {"enabled": true, "apiId": 12345, "hasHash": true},
        "sessionRoutes": [{"session": "0123abcd-0000-4000-8000-00000000abcd", "name": "Main", "project": "/p", "chatId": "-1001234567", "threadId": 20, "keep": true, "where": "G > T2", "broken": false, "lastSentAt": 5, "lastError": "rate"}],
        "stranger": {"enabled": true, "text": ""},
        "members": [{"id": 111, "name": "Alice", "level": "read"}],
        "recentStrangers": [{"id": 9, "name": "Eve", "at": 1700000000000.0, "chat": "-1001234567"}],
        "brief": {"morning": true, "hours": 3},
        "templates": [{"id": "a1", "label": "Go on", "text": "yes, go on"}]
    })
}

fn inline() -> Vec<(&'static str, Value, Value)> {
    let st = full_state();
    let chat = json!({"chatId": "-1001234567", "title": "Group", "isForum": true, "botAdmin": true, "canManageTopics": false, "topics": [{"threadId": 5, "name": "Build"}]});
    vec![
        ("ccm:telegram-state", json!([]), st.clone()),
        ("ccm:telegram-set", json!([{"token": "123456:FAKEFAKEFAKEFAKEFAKEFAKEFAKEFAKE0", "apiHash": "", "apiId": null, "members": []}]), json!({"ok": true, "state": st.clone()})),
        ("ccm:telegram-test", json!(["/p", null]), json!({"ok": true, "bot": "demo_bot"})),
        ("ccm:telegram-test", json!([null, null]), json!({"ok": false, "error": "network"})),
        ("ccm:telegram-discover", json!([false]), json!({"ok": true, "chats": [chat]})),
        ("ccm:telegram-user", json!([{"action": "code", "phone": "+84901234567"}]), json!({"ok": true, "state": st.clone(), "next": "code"})),
        ("ccm:telegram-user", json!([{"action": "signin", "code": "12345"}]), json!({"ok": true, "state": st.clone()})),
        ("ccm:telegram-create-topic", json!([{"chatId": "-1001234567", "project": "/p", "name": "Build"}]), json!({"ok": true, "state": st.clone(), "topic": {"threadId": 7, "name": "Build"}})),
        ("ccm:telegram-pair", json!([true]), json!({"ok": true, "state": st})),
        ("ccm:telegram-check-token", json!(["123456:FAKEFAKEFAKEFAKEFAKEFAKEFAKEFAKE0"]), json!({"ok": true, "bot": "demo_bot"})),
    ]
}

#[test]
fn typed_handlers_match_the_old_ones() {
    prep();
    let mut outs = run_pairs_host(&steps(), false, Some(host(true)), ui_api::telegram::register);
    outs.extend(run_pairs_host(&command_steps(), false, Some(host(true)), ui_api::telegram::register));
    assert_same(&outs);
    record(&outs);
    let cancelled = run_pairs_host(&command_steps(), false, Some(host(false)), ui_api::telegram::register);
    assert_same(&cancelled);
    record(&cancelled);
}

#[test]
fn fixtures_roundtrip_through_the_typed_structs() {
    let checked = check_fixtures(&table(), &inline());
    assert!(checked >= 15, "only {checked} fixtures");
}

#[test]
fn every_telegram_channel_has_a_typed_row() {
    assert_rows(ui_api::telegram::channels(), &table(), 16);
}

#[test]
fn secrets_never_reach_state_or_debug() {
    let patch = ui_api::lenient::Lenient::<TelegramPatch>::from_value(&json!({"token": "123456:FAKEFAKEFAKEFAKEFAKEFAKEFAKEFAKE0", "apiHash": "00112233445566778899aabbccddeeff"}));
    let shown = format!("{patch:?} {:?}", patch.typed);
    assert!(!shown.contains("FAKEFAKE") && !shown.contains("00112233"));
    let user = ui_api::lenient::Lenient::<TelegramUserInput>::from_value(&json!({"action": "password", "password": "fake-pass"}));
    assert!(!format!("{user:?} {:?}", user.typed).contains("fake-pass"));
    let state = serde_json::to_string(&full_state()).unwrap();
    assert!(!state.contains("token") && !state.contains("apiHash") && !state.contains("password"));
}
