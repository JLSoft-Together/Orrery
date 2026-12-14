mod common;
mod pv;

use common::{fixture, roundtrip};
use core_desk::preview::{history::LocalHistory, ipc_tools};
use core_desk::Desk;
use pv::{desks, run_both, serial, write_fixture};
use serde_json::{json, Value};
use std::io::{Read, Write};
use std::net::TcpListener;
use std::sync::Arc;
use ui_api::tools::*;

type Check = fn(&Value) -> Vec<String>;

fn both() -> (Desk, Desk) {
    desks(
        |d, env| ipc_tools::register(d, env, Arc::new(LocalHistory::new(env.data_dir.clone()))),
        ui_api::tools::register,
    )
}

fn case(old: &Desk, new: &Desk, channel: &str, args: Value, confirm: bool, fix: bool, rt: Check) {
    if let Some(out) = run_both(old, new, confirm, channel, args.clone()) {
        assert_eq!(rt(&out), Vec::<String>::new(), "{channel} {args}");
        if fix {
            write_fixture(&format!("{}.json", channel.replace(':', "_")), &args, &out);
        }
    }
}

fn serve(times: usize) -> u16 {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    std::thread::spawn(move || {
        for _ in 0..times {
            let Ok((mut s, _)) = listener.accept() else { return };
            let mut got: Vec<u8> = Vec::new();
            let mut buf = [0u8; 2048];
            loop {
                let Ok(n) = s.read(&mut buf) else { break };
                if n == 0 {
                    break;
                }
                got.extend_from_slice(&buf[..n]);
                let Some(end) = got.windows(4).position(|w| w == b"\r\n\r\n") else { continue };
                let head = String::from_utf8_lossy(&got[..end]).to_ascii_lowercase();
                let want = head.lines().find_map(|l| l.strip_prefix("content-length:")).and_then(|v| v.trim().parse::<usize>().ok()).unwrap_or(0);
                if got.len() >= end + 4 + want {
                    break;
                }
            }
            let _ = s.write_all(b"HTTP/1.1 200 OK\r\nContent-Type: text/plain\r\nContent-Length: 2\r\nConnection: close\r\n\r\nok");
        }
    });
    port
}

#[test]
fn every_channel_is_registered_and_typed() {
    let (_, new) = both();
    let mut got = new.channels();
    got.sort();
    let mut want: Vec<String> = CHANNELS.iter().map(|c| c.to_string()).collect();
    want.sort();
    assert_eq!(got, want);
    assert_eq!(want.len(), 15);
}

#[test]
fn fixtures_roundtrip_through_the_typed_responses() {
    let list: Vec<(&str, Check)> = vec![
        ("ccm_env-check.json", roundtrip::<EnvCheckResp>),
        ("ccm_env-reveal.json", roundtrip::<EnvValueResp>),
        ("ccm_i18n-scan.json", roundtrip::<I18nScanResp>),
        ("ccm_scripts.json", roundtrip::<Option<ToolsScripts>>),
        ("ccm_format.json", roundtrip::<FormatResp>),
        ("ccm_check-run.json", roundtrip::<CheckRunResp>),
        ("ccm_check-cancel.json", roundtrip::<bool>),
        ("ccm_perm-read.json", roundtrip::<PermReadResp>),
        ("ccm_perm-allow.json", roundtrip::<RulesAddedResp>),
        ("ccm_sensitive-deny.json", roundtrip::<RulesAddedResp>),
        ("ccm_replace-files.json", roundtrip::<ReplaceResp>),
        ("ccm_http-send.json", roundtrip::<HttpSendResp>),
        ("ccm_http-cancel.json", roundtrip::<bool>),
        ("ccm_ctx-sources.json", roundtrip::<CtxSourcesResp>),
        ("ccm_memory-doctor.json", roundtrip::<MemoryDoctorResp>),
    ];
    for (name, f) in list {
        let (args, output) = fixture(name);
        assert!(args.is_array(), "{name}");
        assert_eq!(f(&output), Vec::<String>::new(), "{name}");
    }
}

#[test]
fn hand_written_shapes_roundtrip() {
    let shapes: Vec<(&str, Check, Value)> = vec![
        ("format done", roundtrip::<FormatResp>, json!({"ok": true, "text": "a", "tool": "prettier", "local": true})),
        ("format failed", roundtrip::<FormatResp>, json!({"ok": false, "error": "failed", "tool": "prettier", "detail": "bad"})),
        ("check done", roundtrip::<CheckRunResp>, json!({"ok": true, "code": 1, "ms": 12, "errors": [{"file": "/p/a.ts", "line": 1, "col": 2, "message": "m", "severity": "error"}], "errorsTruncated": false, "tail": "t"})),
        ("check null code", roundtrip::<CheckRunResp>, json!({"ok": true, "code": null, "ms": 12, "errors": [], "errorsTruncated": true, "tail": ""})),
        ("http done", roundtrip::<HttpSendResp>, json!({"ok": true, "status": 200, "statusText": "OK", "headers": [["a", "b"]], "body": "x", "binary": false, "truncated": false, "size": 1, "timeMs": 3, "url": "http://x/"})),
        ("http failed", roundtrip::<HttpSendResp>, json!({"ok": false, "error": "network", "detail": "refused"})),
        ("scripts", roundtrip::<Option<ToolsScripts>>, json!({"dir": "/p", "groups": [{"source": "npm", "file": "/p/package.json", "items": [{"name": "build", "detail": "tsc", "run": "npm run build"}]}, {"source": "make", "file": null, "items": [{"name": "x", "run": "make x"}]}]})),
        ("scripts null", roundtrip::<Option<ToolsScripts>>, Value::Null),
        ("deny done", roundtrip::<RulesAddedResp>, json!({"ok": true, "scope": "project", "added": ["Read(./.env)"]})),
        ("allow done", roundtrip::<RulesAddedResp>, json!({"ok": true, "added": []})),
    ];
    for (name, f, v) in shapes {
        assert_eq!(f(&v), Vec::<String>::new(), "{name}");
    }
}

#[test]
fn read_only_tools_answer_like_the_old_ones() {
    let _g = serial();
    let (old, new) = both();
    let r = "<ROOT>";
    case(&old, &new, "ccm:env-check", json!([r]), true, true, roundtrip::<EnvCheckResp>);
    case(&old, &new, "ccm:env-check", json!([null]), true, false, roundtrip::<EnvCheckResp>);
    case(&old, &new, "ccm:env-check", json!(["<ROOT>/nope"]), true, false, roundtrip::<EnvCheckResp>);
    case(&old, &new, "ccm:env-reveal", json!([{"root": r, "file": ".env", "key": "A"}]), true, true, roundtrip::<EnvValueResp>);
    case(&old, &new, "ccm:env-reveal", json!([{"root": r, "file": ".env", "key": "ZZ"}]), true, false, roundtrip::<EnvValueResp>);
    case(&old, &new, "ccm:env-reveal", json!([{"root": r, "file": 5, "key": null}]), true, false, roundtrip::<EnvValueResp>);
    case(&old, &new, "ccm:i18n-scan", json!([r]), true, true, roundtrip::<I18nScanResp>);
    case(&old, &new, "ccm:scripts", json!([r]), true, true, roundtrip::<Option<ToolsScripts>>);
    case(&old, &new, "ccm:scripts", json!(["<ROOT>/nope"]), true, false, roundtrip::<Option<ToolsScripts>>);
    case(&old, &new, "ccm:scripts", json!([]), true, false, roundtrip::<Option<ToolsScripts>>);
    case(&old, &new, "ccm:perm-read", json!([r]), true, true, roundtrip::<PermReadResp>);
    case(&old, &new, "ccm:perm-read", json!([5]), true, false, roundtrip::<PermReadResp>);
    case(&old, &new, "ccm:ctx-sources", json!([r]), true, true, roundtrip::<CtxSourcesResp>);
    case(&old, &new, "ccm:ctx-sources", json!([null]), true, false, roundtrip::<CtxSourcesResp>);
    case(&old, &new, "ccm:memory-doctor", json!([r]), true, false, roundtrip::<MemoryDoctorResp>);
    case(&old, &new, "ccm:memory-doctor", json!(["<ROOT>/nope"]), true, false, roundtrip::<MemoryDoctorResp>);
    case(&old, &new, "ccm:format", json!([{"text": "a", "path": "<ROOT>/a.txt"}]), true, true, roundtrip::<FormatResp>);
    case(&old, &new, "ccm:format", json!([{"text": 5, "path": "<ROOT>/a.txt"}]), true, false, roundtrip::<FormatResp>);
    case(&old, &new, "ccm:format", json!([{"text": "a", "path": "<ROOT>/nope.ts"}]), true, false, roundtrip::<FormatResp>);
    case(&old, &new, "ccm:check-cancel", json!([r]), true, true, roundtrip::<bool>);
    case(&old, &new, "ccm:check-cancel", json!([null]), true, false, roundtrip::<bool>);
    case(&old, &new, "ccm:http-cancel", json!(["abc"]), true, true, roundtrip::<bool>);
    case(&old, &new, "ccm:http-cancel", json!([5]), true, false, roundtrip::<bool>);
}

#[test]
fn running_tools_answer_like_the_old_ones() {
    let _g = serial();
    let (old, new) = both();
    let r = "<ROOT>";
    case(&old, &new, "ccm:check-run", json!([{"dir": r, "check": {"source": "make", "name": "hi"}}]), true, false, roundtrip::<CheckRunResp>);
    case(&old, &new, "ccm:check-run", json!([{"dir": r, "check": {"source": "make", "name": "nope"}}]), true, true, roundtrip::<CheckRunResp>);
    case(&old, &new, "ccm:check-run", json!([{"dir": r, "check": 5}]), true, false, roundtrip::<CheckRunResp>);
    case(&old, &new, "ccm:check-run", json!([{"check": {"source": "make", "name": "hi"}}]), true, false, roundtrip::<CheckRunResp>);
    let port = serve(8);
    let url = format!("http://127.0.0.1:{port}/x");
    case(&old, &new, "ccm:http-send", json!([{"method": "get", "url": url, "headers": [["x-a", "b"]], "id": "i1"}]), true, false, roundtrip::<HttpSendResp>);
    case(&old, &new, "ccm:http-send", json!([{"method": "post", "url": url, "headers": [], "body": "data"}]), true, false, roundtrip::<HttpSendResp>);
    case(&old, &new, "ccm:http-send", json!([{"method": "get", "url": "ftp://x", "headers": []}]), true, true, roundtrip::<HttpSendResp>);
    case(&old, &new, "ccm:http-send", json!([{"method": "get", "url": url, "headers": [], "body": null}]), true, false, roundtrip::<HttpSendResp>);
    case(&old, &new, "ccm:http-send", json!([{"method": "get", "url": "https://example.invalid/", "headers": []}]), false, false, roundtrip::<HttpSendResp>);
}

#[test]
fn writing_tools_answer_like_the_old_ones() {
    let _g = serial();
    let (old, new) = both();
    let r = "<ROOT>";
    for confirm in [true, false] {
        case(&old, &new, "ccm:perm-allow", json!([{"root": r, "rules": ["Bash(ls:*)"]}]), confirm, confirm, roundtrip::<RulesAddedResp>);
        case(&old, &new, "ccm:perm-allow", json!([{"root": r, "rules": []}]), confirm, false, roundtrip::<RulesAddedResp>);
        case(&old, &new, "ccm:perm-allow", json!([{"root": r, "rules": "x"}]), confirm, false, roundtrip::<RulesAddedResp>);
        case(&old, &new, "ccm:perm-allow", json!([{"rules": ["Bash(ls:*)"]}]), confirm, false, roundtrip::<RulesAddedResp>);
        case(&old, &new, "ccm:sensitive-deny", json!([{"project": r, "rule": ".env*", "tool": "Edit", "scope": "project"}]), confirm, confirm, roundtrip::<RulesAddedResp>);
        case(&old, &new, "ccm:sensitive-deny", json!([{"project": r, "rule": ".env", "tool": "Edit", "scope": "bogus"}]), confirm, false, roundtrip::<RulesAddedResp>);
        case(&old, &new, "ccm:sensitive-deny", json!([{"project": "rel", "rule": "x", "scope": "project"}]), confirm, false, roundtrip::<RulesAddedResp>);
        let args = json!([{"dir": r, "query": {"q": "needle"}, "replacement": "pin", "files": [{"path": "sub/c.txt", "lines": [{"line": 1, "text": "needle here"}]}]}]);
        case(&old, &new, "ccm:replace-files", args, confirm, confirm, roundtrip::<ReplaceResp>);
    }
    case(&old, &new, "ccm:replace-files", json!([{"dir": r, "query": {"q": "zzz"}, "replacement": "pin", "files": [{"path": "sub/c.txt", "lines": [{"line": 1, "text": "needle here"}]}]}]), true, false, roundtrip::<ReplaceResp>);
    case(&old, &new, "ccm:replace-files", json!([{"dir": r, "query": {"q": "needle"}, "replacement": "a\nb", "files": []}]), true, false, roundtrip::<ReplaceResp>);
    case(&old, &new, "ccm:replace-files", json!([{"dir": r, "query": {"q": "needle"}, "replacement": "pin", "files": [{"path": "../x", "lines": [{"line": 1, "text": "t"}]}]}]), true, false, roundtrip::<ReplaceResp>);
    case(&old, &new, "ccm:replace-files", json!([]), true, false, roundtrip::<ReplaceResp>);
}
