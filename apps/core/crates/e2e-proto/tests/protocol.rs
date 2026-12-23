use e2e_proto::{app_ext, check_phone_link, schema, validate, Cmd, ErrorBody, ErrorCode, NodeInfo, Reply, Request, CMD_NAMES, ROLES};
use serde_json::json;
use std::path::PathBuf;

fn schema_path() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("schema.json")
}

fn parse(text: &str) -> Request {
    Request::parse(text).unwrap_or_else(|e| panic!("{e:?}"))
}

fn canonical(v: &serde_json::Value) -> serde_json::Value {
    match v {
        serde_json::Value::Object(m) => {
            let mut keys: Vec<&String> = m.keys().collect();
            keys.sort();
            let mut out = serde_json::Map::new();
            for k in keys {
                out.insert(k.clone(), canonical(&m[k]));
            }
            serde_json::Value::Object(out)
        }
        serde_json::Value::Array(a) => serde_json::Value::Array(a.iter().map(canonical).collect()),
        other => other.clone(),
    }
}

#[test]
fn schema_json_matches_generated() {
    let want = canonical(&schema());
    if std::env::var("UPDATE_SCHEMA").is_ok() {
        std::fs::write(schema_path(), format!("{}\n", serde_json::to_string_pretty(&want).expect("json"))).expect("write");
    }
    let text = std::fs::read_to_string(schema_path()).expect("schema.json missing, run UPDATE_SCHEMA=1 cargo test -p e2e-proto");
    let got: serde_json::Value = serde_json::from_str(&text).expect("schema.json parse");
    assert_eq!(got, want, "schema.json stale, run UPDATE_SCHEMA=1 cargo test -p e2e-proto");
}

#[test]
fn spec_example_frames_parse() {
    let r = parse(r#"{"id":12,"cmd":"click","args":{"id":"rail.row.s-42"}}"#);
    assert_eq!(r.id, 12);
    assert_eq!(r.cmd.name(), "click");
    let r = parse(r#"{"id":13,"cmd":"find","args":{"role":"button","text":"Mở"}}"#);
    assert!(matches!(r.cmd, Cmd::Find { all: false, .. }));
    let r = parse(r#"{"id":1,"cmd":"notify-log"}"#);
    assert_eq!(r.cmd, Cmd::NotifyLog { since: None });
}

#[test]
fn every_command_name_round_trips() {
    let samples = [
        json!({"cmd":"hello","args":{"client":"t","proto":1}}),
        json!({"cmd":"tree","args":{"depth":3}}),
        json!({"cmd":"find","args":{"id":"a"}}),
        json!({"cmd":"click","args":{"id":"a"}}),
        json!({"cmd":"type","args":{"text":"x"}}),
        json!({"cmd":"key","args":{"combo":"Ctrl+K"}}),
        json!({"cmd":"scroll","args":{"id":"a","dy":4}}),
        json!({"cmd":"text","args":{"id":"a"}}),
        json!({"cmd":"screenshot","args":{"target":"window","name":"w"}}),
        json!({"cmd":"waitFor","args":{"cond":{"id":"a","visible":true},"timeoutMs":500}}),
        json!({"cmd":"metrics","args":{"window":1000}}),
        json!({"cmd":"prefs.get","args":{"key":"k"}}),
        json!({"cmd":"prefs.set","args":{"key":"k","value":1}}),
        json!({"cmd":"seed","args":{"fixture":"monitor","args":{}}}),
        json!({"cmd":"window","args":{"op":"resize","w":800,"h":600}}),
        json!({"cmd":"terminal.text","args":{"paneId":"p"}}),
        json!({"cmd":"terminal.grid","args":{"paneId":"p"}}),
        json!({"cmd":"terminal.feed","args":{"paneId":"p","base64":"aGk="}}),
        json!({"cmd":"latency.key","args":{"paneId":"p","text":"a","n":10}}),
        json!({"cmd":"app","args":{"op":"crash","where":"ui"}}),
        json!({"cmd":"ime.replay","args":{"id":"a","script":[]}}),
        json!({"cmd":"vm","args":{"slice":"monitor"}}),
        json!({"cmd":"menu","args":{"path":["File","Open"]}}),
        json!({"cmd":"status-item","args":{"op":"read"}}),
        json!({"cmd":"answer","args":{"dialog":"d","value":"ok"}}),
        json!({"cmd":"notify-log","args":{}}),
        json!({"cmd":"toast-reply","args":{"id":"t","text":"hi"}}),
        json!({"cmd":"mcp","args":{"tool":"list_sessions","args":{}}}),
    ];
    assert_eq!(samples.len(), CMD_NAMES.len());
    for (i, s) in samples.iter().enumerate() {
        let mut frame = s.clone();
        frame["id"] = json!(i as u64 + 1);
        let req = parse(&frame.to_string());
        assert_eq!(req.cmd.name(), CMD_NAMES[i], "{frame}");
        assert!(validate(&req.cmd).is_ok(), "{frame}: {:?}", validate(&req.cmd));
        let again = parse(&serde_json::to_string(&req).expect("ser"));
        assert_eq!(again, req, "{frame}");
    }
}

#[test]
fn parse_errors_carry_the_right_code() {
    let (id, e) = Request::parse(r#"{"id":5,"cmd":"nope"}"#).unwrap_err();
    assert_eq!((id, e.code), (Some(5), ErrorCode::Unsupported));
    let (id, e) = Request::parse(r#"{"id":6,"cmd":"click","args":{"id":3}}"#).unwrap_err();
    assert_eq!((id, e.code), (Some(6), ErrorCode::BadArgs));
    let (id, e) = Request::parse("not json").unwrap_err();
    assert_eq!((id, e.code), (None, ErrorCode::BadArgs));
    let (_, e) = Request::parse(r#"{"cmd":"tree"}"#).unwrap_err();
    assert_eq!(e.code, ErrorCode::BadArgs);
}

#[test]
fn validate_rejects_bad_args() {
    let bad = [
        r#"{"id":1,"cmd":"hello","args":{"client":"t","proto":99}}"#,
        r#"{"id":1,"cmd":"find","args":{}}"#,
        r#"{"id":1,"cmd":"find","args":{"role":"blob"}}"#,
        r#"{"id":1,"cmd":"click","args":{}}"#,
        r#"{"id":1,"cmd":"click","args":{"id":"a","node":"b"}}"#,
        r#"{"id":1,"cmd":"click","args":{"id":"a","count":9}}"#,
        r#"{"id":1,"cmd":"key","args":{"combo":"Ctrl+"}}"#,
        r#"{"id":1,"cmd":"key","args":{"combo":"Hyper+K"}}"#,
        r#"{"id":1,"cmd":"screenshot","args":{"target":"window","name":"../x"}}"#,
        r#"{"id":1,"cmd":"screenshot","args":{"target":"element","name":"x"}}"#,
        r#"{"id":1,"cmd":"waitFor","args":{"cond":{"id":"a"},"timeoutMs":10}}"#,
        r#"{"id":1,"cmd":"waitFor","args":{"cond":{"idle":5},"timeoutMs":0}}"#,
        r#"{"id":1,"cmd":"seed","args":{"fixture":"real-data"}}"#,
        r#"{"id":1,"cmd":"window","args":{"op":"resize"}}"#,
        r#"{"id":1,"cmd":"app","args":{"op":"clock"}}"#,
        r#"{"id":1,"cmd":"menu","args":{"path":[]}}"#,
        r#"{"id":1,"cmd":"latency.key","args":{"paneId":"p","text":"a","n":0}}"#,
        r#"{"id":1,"cmd":"mcp","args":{"tool":""}}"#,
        r#"{"id":1,"cmd":"mcp","args":{"tool":"a b"}}"#,
        r#"{"id":1,"cmd":"mcp","args":{"tool":"x","args":[1]}}"#,
        r#"{"id":1,"cmd":"seed","args":{"fixture":"telegram","args":{"api":"https://api.telegram.org","token":"t","pairedChatId":1}}}"#,
        r#"{"id":1,"cmd":"seed","args":{"fixture":"telegram","args":{"api":"http://evil.example:80","token":"t","pairedChatId":1}}}"#,
        r#"{"id":1,"cmd":"seed","args":{"fixture":"telegram","args":{"api":"http://127.0.0.1@evil.example","token":"t","pairedChatId":1}}}"#,
        r#"{"id":1,"cmd":"seed","args":{"fixture":"telegram","args":{"api":"http://127.0.0.1:1","token":"t"}}}"#,
        r#"{"id":1,"cmd":"seed","args":{"fixture":"telegram","args":{"api":"http://127.0.0.1:1","token":"t","pairedChatId":null}}}"#,
        r#"{"id":1,"cmd":"seed","args":{"fixture":"phone","args":{"role":"root"}}}"#,
        r#"{"id":1,"cmd":"seed","args":{"fixture":"workspace","args":{"panes":0}}}"#,
        r#"{"id":1,"cmd":"seed","args":{"fixture":"workspace","args":{"panes":99}}}"#,
        r#"{"id":1,"cmd":"seed","args":{"fixture":"workspace","args":{"menu":"a b"}}}"#,
        r#"{"id":1,"cmd":"seed","args":{"fixture":"workspace","args":{"waiting":"yes"}}}"#,
    ];
    for b in bad {
        let req = parse(b);
        let e = validate(&req.cmd).expect_err(b);
        assert_eq!(e.code, ErrorCode::BadArgs, "{b}");
    }
}

#[test]
fn reply_and_error_shapes_match_spec() {
    let ok = serde_json::to_value(Reply::ok(12, json!({"hit":{"x":412,"y":188}}))).expect("ser");
    assert_eq!(ok, json!({"id":12,"ok":true,"result":{"hit":{"x":412,"y":188}}}));
    let err = serde_json::to_value(Reply::err(13, ErrorBody::new(ErrorCode::NotFound, "no node"))).expect("ser");
    assert_eq!(err, json!({"id":13,"ok":false,"error":{"code":"not_found","message":"no node","timeoutMs":0}}));
    for c in ErrorCode::ALL {
        assert_eq!(serde_json::to_value(c).expect("ser"), json!(c.as_str()));
    }
}

#[test]
fn node_info_round_trips_and_roles_are_closed() {
    let text = r#"{"id":"a","role":"button","label":"Mở","value":"","bounds":{"x":1,"y":2,"w":3,"h":4},"enabled":true,"focused":false,"visible":true,"children":[]}"#;
    let n: NodeInfo = serde_json::from_str(text).expect("node");
    assert!(n.is_known_role());
    assert_eq!(ROLES.len(), 20);
    let mut odd = n.clone();
    odd.role = "blob".into();
    assert!(!odd.is_known_role());
}

#[test]
fn new_seed_and_mcp_args_validate() {
    let good = [
        r#"{"id":1,"cmd":"mcp","args":{"tool":"telegram_send","args":{"text":"x"}}}"#,
        r#"{"id":1,"cmd":"mcp","args":{"tool":"list_sessions"}}"#,
        r#"{"id":1,"cmd":"seed","args":{"fixture":"telegram","args":{"api":"http://127.0.0.1:5000","token":"fake-token","pairedChatId":42}}}"#,
        r#"{"id":1,"cmd":"seed","args":{"fixture":"telegram","args":{"api":"http://localhost:5000/bot","token":"fake-token","pairedChatId":"42"}}}"#,
        r#"{"id":1,"cmd":"seed","args":{"fixture":"telegram","args":{"api":"http://[::1]:5000","token":"fake-token","pairedChatId":42}}}"#,
        r#"{"id":1,"cmd":"seed","args":{"fixture":"phone"}}"#,
        r#"{"id":1,"cmd":"seed","args":{"fixture":"phone","args":{"role":"full"}}}"#,
        r#"{"id":1,"cmd":"seed","args":{"fixture":"workspace"}}"#,
        r#"{"id":1,"cmd":"seed","args":{"fixture":"workspace","args":{"waiting":true,"panes":2,"menu":"permission","addPane":true}}}"#,
    ];
    for g in good {
        let req = parse(g);
        assert!(validate(&req.cmd).is_ok(), "{g}: {:?}", validate(&req.cmd));
    }
}

#[test]
fn mcp_send_paths_count_as_input() {
    assert!(parse(r#"{"id":1,"cmd":"mcp","args":{"tool":"send_to_session","args":{}}}"#).cmd.sends_input());
    assert!(parse(r#"{"id":1,"cmd":"mcp","args":{"tool":"open_session","args":{"submit":true}}}"#).cmd.sends_input());
    assert!(!parse(r#"{"id":1,"cmd":"mcp","args":{"tool":"open_session","args":{"submit":false}}}"#).cmd.sends_input());
    assert!(!parse(r#"{"id":1,"cmd":"mcp","args":{"tool":"list_sessions"}}"#).cmd.sends_input());
    assert!(parse(r#"{"id":1,"cmd":"mcp","args":{"tool":"list_sessions"}}"#).cmd.masks_result());
}

#[test]
fn app_ext_ops_parse_and_validate() {
    let f = |s: &str| app_ext(&serde_json::from_str(s).expect("json"));
    assert!(f(r#"{"id":1,"cmd":"app","args":{"op":"quit"}}"#).is_none());
    let ok = f(r#"{"id":1,"cmd":"app","args":{"op":"open-link","url":"agent-monitor://focus?k=a&t=b"}}"#).expect("some").expect("ok");
    assert_eq!(ok, e2e_proto::AppExt::OpenLink { url: "agent-monitor://focus?k=a&t=b".into() });
    for bad in [
        r#"{"id":1,"cmd":"app","args":{"op":"open-link"}}"#,
        r#"{"id":1,"cmd":"app","args":{"op":"open-link","url":"https://example.com/x"}}"#,
        r#"{"id":1,"cmd":"app","args":{"op":"open-link","url":"file:///etc/passwd"}}"#,
        r#"{"id":1,"cmd":"app","args":{"op":"open-link","url":"orrery://x\ny"}}"#,
        r#"{"id":1,"cmd":"app","args":{"op":"second-instance","args":"x"}}"#,
        r#"{"id":1,"cmd":"app","args":{"op":"second-instance","args":[1]}}"#,
    ] {
        let e = f(bad).expect("some").expect_err(bad);
        assert_eq!(e.code, ErrorCode::BadArgs, "{bad}");
    }
    let many = format!(r#"{{"id":1,"cmd":"app","args":{{"op":"second-instance","args":{}}}}}"#, serde_json::to_string(&vec!["a"; 33]).expect("json"));
    assert!(f(&many).expect("some").is_err());
    let none = f(r#"{"id":1,"cmd":"app","args":{"op":"second-instance"}}"#).expect("some").expect("ok");
    assert_eq!(none, e2e_proto::AppExt::SecondInstance { args: vec![] });
}

#[test]
fn phone_link_must_be_loopback() {
    assert!(check_phone_link(&json!({"relayUrl":"ws://127.0.0.1:9000/relay","token":"abc"})).is_ok());
    assert!(check_phone_link(&json!({"relayUrl":"ws://[::1]:9000","token":"abc"})).is_ok());
    assert_eq!(check_phone_link(&json!({"relayUrl":"wss://relay.example.com","token":"abc"})).unwrap_err().code, ErrorCode::Forbidden);
    assert_eq!(check_phone_link(&json!({"relayUrl":"ws://127.0.0.1:1"})).unwrap_err().code, ErrorCode::BadArgs);
    assert_eq!(check_phone_link(&json!({"token":"abc"})).unwrap_err().code, ErrorCode::BadArgs);
}

#[test]
fn a_telegram_seed_token_may_be_a_bot_token() {
    let seed = |token: &str| e2e_proto::seed_telegram(&json!({"api":"http://127.0.0.1:1","token":token,"pairedChatId":1}));
    assert!(seed("900900:AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA-_").is_ok());
    assert_eq!(seed("a b").unwrap_err().code, ErrorCode::BadArgs);
}
