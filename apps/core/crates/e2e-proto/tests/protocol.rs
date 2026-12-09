use e2e_proto::{schema, validate, Cmd, ErrorBody, ErrorCode, NodeInfo, Reply, Request, CMD_NAMES, ROLES};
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
