use serde_json::{json, Value};

pub const VERSION: u64 = 1;
pub const LINE_MAX: usize = 16 * 1024;
pub const URL_MAX: usize = 4096;
pub const QUIT_TIMEOUT_MAX_MS: u64 = 120_000;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Op {
    Hello,
    Quit { reason: String, timeout_ms: u64 },
    Link { url: String },
    Show,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Request {
    pub op: Op,
    pub token: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HelloReply {
    pub channel: String,
    pub version: String,
    pub pid: u32,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Reply {
    Hello(HelloReply),
    Quitting,
    Done,
    Error(String),
}

pub const ERR_TOKEN: &str = "token";
pub const ERR_BAD: &str = "bad-request";
pub const ERR_DECLINED: &str = "declined";
pub const ERR_VERSION: &str = "version";
pub const ERR_CLOSING: &str = "closing";

pub fn encode_request(req: &Request) -> String {
    let mut v = json!({"v": VERSION, "token": req.token});
    let m = v.as_object_mut().expect("object");
    match &req.op {
        Op::Hello => {
            m.insert("op".into(), "hello".into());
        }
        Op::Quit { reason, timeout_ms } => {
            m.insert("op".into(), "quit".into());
            m.insert("reason".into(), reason.as_str().into());
            m.insert("timeoutMs".into(), (*timeout_ms).into());
        }
        Op::Link { url } => {
            m.insert("op".into(), "link".into());
            m.insert("url".into(), url.as_str().into());
        }
        Op::Show => {
            m.insert("op".into(), "show".into());
        }
    }
    v.to_string()
}

fn text(v: &Value, key: &str) -> Option<String> {
    v.get(key)?.as_str().map(str::to_owned)
}

pub fn decode_request(line: &str) -> Result<Request, &'static str> {
    let v: Value = serde_json::from_str(line.trim_end()).map_err(|_| ERR_BAD)?;
    if v.get("v").and_then(Value::as_u64) != Some(VERSION) {
        return Err(ERR_VERSION);
    }
    let token = text(&v, "token").ok_or(ERR_BAD)?;
    let op = match v.get("op").and_then(Value::as_str).ok_or(ERR_BAD)? {
        "hello" => Op::Hello,
        "show" => Op::Show,
        "quit" => Op::Quit {
            reason: text(&v, "reason").unwrap_or_default().chars().filter(|c| !c.is_control()).take(64).collect(),
            timeout_ms: v.get("timeoutMs").and_then(Value::as_u64).unwrap_or(30_000).min(QUIT_TIMEOUT_MAX_MS),
        },
        "link" => {
            let url = text(&v, "url").ok_or(ERR_BAD)?;
            if url.is_empty() || url.len() > URL_MAX || url.chars().any(char::is_control) {
                return Err(ERR_BAD);
            }
            Op::Link { url }
        }
        _ => return Err(ERR_BAD),
    };
    Ok(Request { op, token })
}

pub fn encode_reply(reply: &Reply) -> String {
    match reply {
        Reply::Hello(h) => json!({"v": VERSION, "ok": true, "channel": h.channel, "version": h.version, "pid": h.pid}),
        Reply::Quitting => json!({"v": VERSION, "ok": true, "state": "quitting"}),
        Reply::Done => json!({"v": VERSION, "ok": true}),
        Reply::Error(e) => json!({"v": VERSION, "ok": false, "error": e}),
    }
    .to_string()
}

pub fn decode_reply(line: &str) -> Option<Reply> {
    let v: Value = serde_json::from_str(line.trim_end()).ok()?;
    if v.get("v").and_then(Value::as_u64) != Some(VERSION) {
        return None;
    }
    if !v.get("ok").and_then(Value::as_bool)? {
        return Some(Reply::Error(text(&v, "error").unwrap_or_default()));
    }
    if v.get("state").and_then(Value::as_str) == Some("quitting") {
        return Some(Reply::Quitting);
    }
    if let (Some(channel), Some(version)) = (text(&v, "channel"), text(&v, "version")) {
        let pid = v.get("pid").and_then(Value::as_u64).and_then(|p| u32::try_from(p).ok()).unwrap_or(0);
        return Some(Reply::Hello(HelloReply { channel, version, pid }));
    }
    Some(Reply::Done)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn req(op: Op) -> Request {
        Request { op, token: "t0k".into() }
    }

    #[test]
    fn requests_round_trip_and_match_spec_shape() {
        let ops = [Op::Hello, Op::Show, Op::Link { url: "agent-monitor://focus?k=a&t=b".into() }, Op::Quit { reason: "channel-switch".into(), timeout_ms: 30_000 }];
        for op in ops {
            let line = encode_request(&req(op.clone()));
            assert!(!line.contains('\n'));
            assert_eq!(decode_request(&line), Ok(req(op)));
        }
        let spec = r#"{"v":1,"op":"quit","token":"x","reason":"channel-switch","timeoutMs":30000}"#;
        assert_eq!(decode_request(spec).unwrap().op, Op::Quit { reason: "channel-switch".into(), timeout_ms: 30_000 });
    }

    #[test]
    fn bad_requests_are_rejected() {
        assert_eq!(decode_request("nope"), Err(ERR_BAD));
        assert_eq!(decode_request(r#"{"v":2,"op":"show","token":"x"}"#), Err(ERR_VERSION));
        assert_eq!(decode_request(r#"{"v":1,"op":"show"}"#), Err(ERR_BAD));
        assert_eq!(decode_request(r#"{"v":1,"op":"exec","token":"x"}"#), Err(ERR_BAD));
        assert_eq!(decode_request(r#"{"v":1,"op":"link","token":"x","url":"a\u0007b"}"#), Err(ERR_BAD));
        let big = format!(r#"{{"v":1,"op":"link","token":"x","url":"{}"}}"#, "a".repeat(URL_MAX + 1));
        assert_eq!(decode_request(&big), Err(ERR_BAD));
        let slow = r#"{"v":1,"op":"quit","token":"x","timeoutMs":999999999}"#;
        assert_eq!(decode_request(slow).unwrap().op, Op::Quit { reason: String::new(), timeout_ms: QUIT_TIMEOUT_MAX_MS });
    }

    #[test]
    fn replies_round_trip() {
        let hello = Reply::Hello(HelloReply { channel: "preview".into(), version: "5.0.0-preview.3".into(), pid: 4120 });
        for r in [hello, Reply::Quitting, Reply::Done, Reply::Error(ERR_DECLINED.into())] {
            assert_eq!(decode_reply(&encode_reply(&r)), Some(r));
        }
        assert_eq!(decode_reply(r#"{"v":1,"ok":false,"error":"declined"}"#), Some(Reply::Error(ERR_DECLINED.into())));
        assert_eq!(decode_reply(r#"{"v":1,"ok":true,"state":"quitting"}"#), Some(Reply::Quitting));
        assert_eq!(decode_reply("{}"), None);
    }
}
