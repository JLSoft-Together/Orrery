use e2e_host::{dispatch, Adapter, AppInfo, BoxFuture, Config, Ops};
use e2e_proto::{Cmd, ErrorBody, PhoneSeed, TelegramSeed, WorkspaceSeed};
use serde_json::{json, Value};
use std::sync::Mutex;

fn cfg() -> Config {
    Config::new("t0k3n-abcdef", std::env::temp_dir())
}

fn info() -> AppInfo {
    AppInfo { app: "fake".into(), version: "0".into(), os: "test".into(), build: "debug".into() }
}

struct Plain;

impl Adapter for Plain {
    fn info(&self) -> AppInfo {
        info()
    }

    fn handle(&self, cmd: Cmd) -> BoxFuture<Result<Value, ErrorBody>> {
        Box::pin(async move {
            match cmd {
                Cmd::Seed { fixture, .. } if fixture == "monitor" => Ok(json!({"sessions": 3})),
                _ => Err(ErrorBody::bad_args("adapter reached")),
            }
        })
    }
}

#[derive(Default)]
struct Rec {
    seen: Mutex<Vec<String>>,
    relay: Mutex<String>,
}

impl Rec {
    fn log(&self, s: String) {
        self.seen.lock().expect("lock").push(s);
    }
}

impl Ops for Rec {
    fn open_link(&self, url: String) -> BoxFuture<Result<Value, ErrorBody>> {
        self.log(format!("open-link {url}"));
        Box::pin(async { Ok(json!({})) })
    }

    fn second_instance(&self, args: Vec<String>) -> BoxFuture<Result<Value, ErrorBody>> {
        self.log(format!("second-instance {}", args.join(",")));
        Box::pin(async { Ok(json!({"exited": true, "code": 0})) })
    }

    fn mcp(&self, tool: String, args: Value) -> BoxFuture<Result<Value, ErrorBody>> {
        self.log(format!("mcp {tool} {args}"));
        Box::pin(async move { Ok(json!({"ok": true, "tool": tool, "note": "key sk-abcdef123456789"})) })
    }

    fn seed_telegram(&self, s: TelegramSeed) -> BoxFuture<Result<Value, ErrorBody>> {
        self.log(format!("telegram {} {}", s.api, s.paired_chat_id));
        Box::pin(async { Ok(json!({})) })
    }

    fn seed_phone(&self, s: PhoneSeed) -> BoxFuture<Result<Value, ErrorBody>> {
        self.log(format!("phone {:?}", s.role));
        let url = self.relay.lock().expect("lock").clone();
        Box::pin(async move { Ok(json!({"relayUrl": url, "token": "tok"})) })
    }

    fn seed_workspace(&self, s: WorkspaceSeed) -> BoxFuture<Result<Value, ErrorBody>> {
        self.log(format!("workspace {} {:?} {:?} {}", s.waiting, s.panes, s.menu, s.add_pane));
        Box::pin(async { Ok(json!({"panes": ["p1", "p2"]})) })
    }
}

struct Full(Rec);

impl Adapter for Full {
    fn info(&self) -> AppInfo {
        info()
    }

    fn ops(&self) -> &dyn Ops {
        &self.0
    }

    fn targets_agent_pane(&self, cmd: &Cmd) -> bool {
        matches!(cmd, Cmd::Mcp { args, .. } if args.get("session").and_then(Value::as_str) == Some("agent"))
    }

    fn handle(&self, _cmd: Cmd) -> BoxFuture<Result<Value, ErrorBody>> {
        Box::pin(async { Err(ErrorBody::bad_args("adapter reached")) })
    }
}

async fn code(a: &dyn Adapter, frame: Value) -> (bool, String, Value) {
    let r = dispatch(&cfg(), a, &frame.to_string()).await;
    let code = r.error.as_ref().map(|e| e.code.as_str().to_owned()).unwrap_or_default();
    (r.ok, code, r.result.unwrap_or(Value::Null))
}

#[tokio::test]
async fn default_ops_answer_unsupported() {
    let a = Plain;
    let frames = [
        json!({"id":1,"cmd":"app","args":{"op":"open-link","url":"agent-monitor://focus"}}),
        json!({"id":2,"cmd":"app","args":{"op":"second-instance","args":[]}}),
        json!({"id":3,"cmd":"mcp","args":{"tool":"list_sessions","args":{}}}),
        json!({"id":4,"cmd":"seed","args":{"fixture":"telegram","args":{"api":"http://127.0.0.1:1","token":"t","pairedChatId":1}}}),
        json!({"id":5,"cmd":"seed","args":{"fixture":"phone","args":{"role":"full"}}}),
        json!({"id":6,"cmd":"seed","args":{"fixture":"workspace","args":{"waiting":true}}}),
    ];
    for f in frames {
        let (ok, c, _) = code(&a, f.clone()).await;
        assert!(!ok && c == "unsupported", "{f}: {c}");
    }
}

#[tokio::test]
async fn existing_seed_and_app_ops_still_reach_the_adapter() {
    let a = Plain;
    let (ok, _, v) = code(&a, json!({"id":1,"cmd":"seed","args":{"fixture":"monitor"}})).await;
    assert!(ok);
    assert_eq!(v, json!({"sessions": 3}));
    let (ok, c, _) = code(&a, json!({"id":2,"cmd":"app","args":{"op":"quit"}})).await;
    assert!(!ok && c == "bad_args");
}

#[tokio::test]
async fn bad_args_are_rejected_before_ops() {
    let a = Full(Rec::default());
    let bad = [
        json!({"id":1,"cmd":"app","args":{"op":"open-link","url":"https://example.com"}}),
        json!({"id":2,"cmd":"app","args":{"op":"second-instance","args":[1]}}),
        json!({"id":3,"cmd":"mcp","args":{"tool":"bad tool"}}),
        json!({"id":4,"cmd":"seed","args":{"fixture":"telegram","args":{"api":"https://api.telegram.org","token":"t","pairedChatId":1}}}),
        json!({"id":5,"cmd":"seed","args":{"fixture":"phone","args":{"role":"root"}}}),
        json!({"id":6,"cmd":"seed","args":{"fixture":"workspace","args":{"panes":100}}}),
    ];
    for f in bad {
        let (ok, c, _) = code(&a, f.clone()).await;
        assert!(!ok && c == "bad_args", "{f}: {c}");
    }
    assert!(a.0.seen.lock().expect("lock").is_empty());
}

#[tokio::test]
async fn ops_receive_typed_args() {
    let a = Full(Rec::default());
    *a.0.relay.lock().expect("lock") = "ws://127.0.0.1:9000/relay".into();
    let (ok, _, _) = code(&a, json!({"id":1,"cmd":"app","args":{"op":"open-link","url":"agent-monitor://focus?k=a&t=b"}})).await;
    assert!(ok);
    let (ok, _, v) = code(&a, json!({"id":2,"cmd":"app","args":{"op":"second-instance","args":["--x","y"]}})).await;
    assert!(ok);
    assert_eq!(v, json!({"exited": true, "code": 0}));
    let (ok, _, _) = code(&a, json!({"id":3,"cmd":"seed","args":{"fixture":"telegram","args":{"api":"http://127.0.0.1:7000","token":"fake-token","pairedChatId":9}}})).await;
    assert!(ok);
    let (ok, _, v) = code(&a, json!({"id":4,"cmd":"seed","args":{"fixture":"phone","args":{"role":"view"}}})).await;
    assert!(ok);
    assert_eq!(v["relayUrl"], json!("ws://127.0.0.1:9000/relay"));
    let (ok, _, v) = code(&a, json!({"id":5,"cmd":"seed","args":{"fixture":"workspace","args":{"waiting":true,"panes":2,"menu":"permission"}}})).await;
    assert!(ok);
    assert_eq!(v["panes"], json!(["p1", "p2"]));
    let seen = a.0.seen.lock().expect("lock").clone();
    assert_eq!(
        seen,
        vec![
            "open-link agent-monitor://focus?k=a&t=b",
            "second-instance --x,y",
            "telegram http://127.0.0.1:7000 9",
            "phone Some(\"view\")",
            "workspace true Some(2) Some(\"permission\") false",
        ]
    );
}

#[tokio::test]
async fn mcp_result_is_masked_and_agent_target_is_gated() {
    let a = Full(Rec::default());
    let (ok, _, v) = code(&a, json!({"id":1,"cmd":"mcp","args":{"tool":"list_sessions","args":{}}})).await;
    assert!(ok);
    assert!(!v["note"].as_str().unwrap_or("").contains("sk-abcdef123456789"), "{v}");
    let (ok, c, _) = code(&a, json!({"id":2,"cmd":"mcp","args":{"tool":"send_to_session","args":{"session":"agent","text":"x"}}})).await;
    assert!(!ok && c == "forbidden");
    let (ok, _, _) = code(&a, json!({"id":3,"cmd":"mcp","args":{"tool":"send_to_session","args":{"session":"missing-session","text":"x"}}})).await;
    assert!(ok);
}

#[tokio::test]
async fn phone_seed_with_non_loopback_relay_is_refused() {
    let a = Full(Rec::default());
    *a.0.relay.lock().expect("lock") = "wss://relay.example.com".into();
    let (ok, c, _) = code(&a, json!({"id":1,"cmd":"seed","args":{"fixture":"phone"}})).await;
    assert!(!ok && c == "forbidden");
}
