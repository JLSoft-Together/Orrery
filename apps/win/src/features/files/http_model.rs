use crate::vm::channels::{Channels, Reply};
use crate::vm::status::Status;
use core_vm::http_file::{BuiltRequest, HttpEnvs, MASK, is_secret_name, parse_env_file, pretty_json, status_tone};
use serde_json::{Value, json};
use std::time::{SystemTime, UNIX_EPOCH};

pub const ENV_FILES: [&str; 2] = ["http-client.env.json", "http-client.private.env.json"];
pub const ENV_LEVELS: usize = 8;
pub const BODY_SHOWN_MAX: usize = 20_000;

pub fn dynamic(name: &str) -> Option<String> {
    let now = SystemTime::now().duration_since(UNIX_EPOCH).ok()?;
    match name {
        "$timestamp" => Some(now.as_secs().to_string()),
        "$randomInt" => Some((now.subsec_nanos() % 1000).to_string()),
        "$guid" | "$uuid" => {
            let n = now.as_nanos();
            let (a, b) = ((n >> 64) as u64, n as u64);
            Some(format!("{:08x}-{:04x}-4{:03x}-a{:03x}-{:012x}", (b >> 32) as u32, (b >> 16) as u16, (a & 0xfff) as u16, (b & 0xfff) as u16, b.wrapping_mul(0x9e37_79b9_7f4a_7c15) & 0xffff_ffff_ffff))
        }
        _ => None,
    }
}

pub fn send_args(b: &BuiltRequest, id: &str) -> Vec<Value> {
    let headers: Vec<Value> = b.headers.iter().map(|(k, v)| json!([k, v])).collect();
    vec![json!({"id": id, "method": b.method, "url": b.url, "headers": headers, "body": b.body})]
}

pub fn env_dirs(path: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = super::entry_model::parent_of(path).to_owned();
    for _ in 0..ENV_LEVELS {
        out.push(cur.clone());
        let up = super::entry_model::parent_of(&cur).to_owned();
        if up == cur {
            break;
        }
        cur = up;
    }
    out
}

pub fn load_envs(hub: &dyn Channels, path: &str) -> (Option<HttpEnvs>, Option<HttpEnvs>) {
    for dir in env_dirs(path) {
        let read = |name: &str| super::edit_model::read_disk(hub, &crate::vm::files::join(&dir, name)).filter(|v| v.is_text()).and_then(|v| parse_env_file(&v.text));
        let (public, private) = (read(ENV_FILES[0]), read(ENV_FILES[1]));
        if public.is_some() || private.is_some() {
            return (public, private);
        }
    }
    (None, None)
}

#[derive(Clone, Debug, PartialEq)]
pub struct HttpReply {
    pub status: u64,
    pub status_text: String,
    pub headers: Vec<(String, String)>,
    pub body: String,
    pub binary: bool,
    pub truncated: bool,
    pub size: u64,
    pub time_ms: u64,
}

#[derive(Clone, Debug, PartialEq)]
pub enum HttpOutcome {
    Reply(HttpReply),
    Failed(&'static str),
}

pub fn parse_outcome(reply: &Reply) -> HttpOutcome {
    let Ok(v) = reply else { return HttpOutcome::Failed("files.http.err.failed") };
    if v.get("ok") != Some(&Value::Bool(true)) {
        return HttpOutcome::Failed(match v.get("error").and_then(Value::as_str) {
            Some("declined") => "files.http.err.declined",
            Some("bad-request") => "files.http.err.badRequest",
            Some("get-body") => "files.http.err.getBody",
            Some("cancelled" | "canceled") => "files.http.err.cancelled",
            Some("timeout") => "files.http.err.timeout",
            _ => "files.http.err.failed",
        });
    }
    let num = |k: &str| v.get(k).and_then(Value::as_u64).unwrap_or(0);
    let headers = v
        .get("headers")
        .and_then(Value::as_array)
        .map(|a| a.iter().filter_map(|p| p.as_array().and_then(|p| Some((p.first()?.as_str()?.to_owned(), p.get(1)?.as_str()?.to_owned())))).collect())
        .unwrap_or_default();
    HttpOutcome::Reply(HttpReply {
        status: num("status"),
        status_text: v.get("statusText").and_then(Value::as_str).unwrap_or_default().to_owned(),
        headers,
        body: v.get("body").and_then(Value::as_str).unwrap_or_default().to_owned(),
        binary: v.get("binary").and_then(Value::as_bool).unwrap_or(false),
        truncated: v.get("truncated").and_then(Value::as_bool).unwrap_or(false),
        size: num("size"),
        time_ms: num("timeMs"),
    })
}

impl HttpReply {
    pub fn tone(&self) -> Status {
        match status_tone(self.status as f64) {
            "error" => Status::Error,
            "warning" => Status::Waiting,
            "redirect" => Status::Idle,
            _ => Status::Done,
        }
    }

    pub fn content_type(&self) -> Option<&str> {
        self.headers.iter().find(|(k, _)| k.eq_ignore_ascii_case("content-type")).map(|(_, v)| v.as_str())
    }

    pub fn shown_body(&self) -> String {
        let text = pretty_json(&self.body, self.content_type()).unwrap_or_else(|| self.body.clone());
        match text.char_indices().nth(BODY_SHOWN_MAX) {
            Some((at, _)) => text[..at].to_owned(),
            None => text,
        }
    }

    pub fn shown_headers(&self) -> Vec<(String, String)> {
        self.headers.iter().map(|(k, v)| (k.clone(), if is_secret_name(k) || k.eq_ignore_ascii_case("set-cookie") { MASK.to_owned() } else { v.clone() })).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::vm::channels::ChannelError;

    #[test]
    fn dynamic_variables_are_known_or_absent() {
        assert!(dynamic("$timestamp").is_some_and(|t| t.parse::<u64>().is_ok()));
        assert_eq!(dynamic("$guid").map(|g| g.len()), Some(36));
        assert!(dynamic("$nope").is_none());
    }

    #[test]
    fn env_lookup_walks_up_at_most_eight_levels() {
        let d = env_dirs("/a/b/c/d/e/f/g/h/i/j/file.http");
        assert_eq!(d.len(), ENV_LEVELS);
        assert_eq!(d[0], "/a/b/c/d/e/f/g/h/i/j");
        assert_eq!(env_dirs("/f.http").len(), 1);
    }

    #[test]
    fn send_args_pair_up_headers() {
        let b = BuiltRequest {
            method: "GET".into(),
            url: "http://x".into(),
            headers: vec![("A".into(), "1".into())],
            body: String::new(),
            shown: core_vm::http_file::Shown { url: "http://x".into(), headers: vec![], body: String::new() },
            missing: vec![],
        };
        let a = send_args(&b, "id1");
        assert_eq!(a[0]["headers"], json!([["A", "1"]]));
        assert_eq!(a[0]["id"], json!("id1"));
    }

    #[test]
    fn outcomes_parse_success_and_error_codes() {
        let ok = parse_outcome(&Ok(json!({"ok": true, "status": 404, "statusText": "Not Found", "headers": [["Content-Type", "application/json"], ["X-Api-Key", "k"]], "body": "{\"a\":1}", "binary": false, "truncated": false, "size": 7, "timeMs": 12, "url": "http://x"})));
        let HttpOutcome::Reply(r) = ok else { panic!("reply") };
        assert_eq!((r.status, r.time_ms, r.size), (404, 12, 7));
        assert_eq!(r.tone(), Status::Waiting);
        assert!(r.shown_body().contains("\"a\": 1"));
        assert_eq!(r.shown_headers()[1].1, MASK);
        assert_eq!(r.shown_headers()[0].1, "application/json");
        assert_eq!(parse_outcome(&Ok(json!({"ok": false, "error": "declined"}))), HttpOutcome::Failed("files.http.err.declined"));
        assert_eq!(parse_outcome(&Ok(json!({"ok": false, "error": "get-body"}))), HttpOutcome::Failed("files.http.err.getBody"));
        assert_eq!(parse_outcome(&Ok(json!({"ok": false, "error": "ENOTFOUND"}))), HttpOutcome::Failed("files.http.err.failed"));
        assert_eq!(parse_outcome(&Err(ChannelError::Offline)), HttpOutcome::Failed("files.http.err.failed"));
    }

    #[test]
    fn long_bodies_are_cut_for_display() {
        let r = HttpReply { status: 200, status_text: String::new(), headers: vec![], body: "é".repeat(BODY_SHOWN_MAX + 50), binary: false, truncated: false, size: 1, time_ms: 1 };
        assert_eq!(r.shown_body().chars().count(), BODY_SHOWN_MAX);
        assert_eq!(r.tone(), Status::Done);
    }
}
