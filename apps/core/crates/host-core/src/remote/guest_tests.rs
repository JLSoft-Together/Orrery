use std::time::{Duration, Instant};

use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use base64::Engine;
use core_remote_proto::relay::{decode, encode_control, encode_data, Control, ControlKind, Envelope};
use core_remote_proto::session::SessionInitiator;
use core_remote_proto::{StaticKeypair, Transport};
use futures_util::{SinkExt, StreamExt};
use serde_json::{json, Value};
use tokio::net::{TcpListener, TcpStream};
use tokio_tungstenite::tungstenite::Message;
use tokio_tungstenite::WebSocketStream;

use super::config::now_secs;
use super::devices::Device;
use super::chat::{ChatMsg, PollRow};
use super::guest_filter::{gate_chat, guest_allows, guest_snapshot, plan_counts, scrub_item, scrub_paths, GUEST_COMMANDS};
use super::guest_link::{clean_panes, fragment, fresh_secret, read_fragment, Book, Refusal, CREATE_MAX, MAX_LINKS, MAX_TTL, MIN_TTL};
use super::role::{NEEDS, PTY_INPUT};
use super::test_util::*;
use crate::sync::lock;

type Relay = WebSocketStream<TcpStream>;

fn panes(keys: &[&str]) -> Vec<String> {
    keys.iter().map(|k| (*k).to_owned()).collect()
}

#[test]
fn a_link_lives_30_minutes_to_24_hours_and_the_book_has_a_cap_and_a_rate() {
    let mut book = Book::default();
    let at = Instant::now();
    for ttl in [0, MIN_TTL - 1, MAX_TTL + 1] {
        let s = fresh_secret().unwrap();
        assert_eq!(book.add(&s, panes(&["a"]), ttl, 1000, at), Err(Refusal::Invalid));
    }
    let s = fresh_secret().unwrap();
    assert_eq!(book.add(&s, Vec::new(), MIN_TTL, 1000, at), Err(Refusal::Invalid));
    for _ in 0..MAX_LINKS {
        let s = fresh_secret().unwrap();
        assert!(book.add(&s, panes(&["a"]), MIN_TTL, 1000, at).is_ok());
    }
    let s = fresh_secret().unwrap();
    assert_eq!(book.add(&s, panes(&["a"]), MIN_TTL, 1000, at), Err(Refusal::Full));
    assert!(book.prune(1000 + MIN_TTL));
    assert_eq!(book.len(), 0);
    let mut rate = Book::default();
    let mut made = 0;
    for i in 0..CREATE_MAX + 2 {
        rate.prune(u64::MAX);
        let s = fresh_secret().unwrap();
        match rate.add(&s, panes(&["a"]), MIN_TTL, i as u64, at) {
            Ok(_) => {
                made += 1;
                assert!(rate.revoke(&s.id));
            }
            Err(r) => assert_eq!(r, Refusal::Rate),
        }
    }
    assert_eq!(made, CREATE_MAX);
}

#[test]
fn a_ticket_is_single_use_bound_to_its_key_and_dies_at_expiry_or_revoke() {
    let mut book = Book::default();
    let s = fresh_secret().unwrap();
    let exp = book.add(&s, panes(&["p1", "p2"]), MIN_TTL, 1000, Instant::now()).unwrap();
    assert_eq!(exp, 1000 + MIN_TTL);
    let other = StaticKeypair::generate().unwrap();
    assert!(!book.may_admit(&s.id, other.public(), 1001));
    assert!(book.may_admit(&s.id, &s.public, 1001));
    assert!(!book.may_admit(&s.id, &s.public, exp));
    assert_eq!(book.admit(&s.id, &s.public, 1001), Some((panes(&["p1", "p2"]), exp)));
    assert!(!book.may_admit(&s.id, &s.public, 1002));
    assert_eq!(book.admit(&s.id, &s.public, 1002), None);
    let t = book.tickets(1500);
    assert_eq!(t.len(), 1);
    assert!(t[0].used);
    assert_eq!(t[0].ttl, exp - 1500);
    assert_eq!(t[0].hash, s.hash);
    assert_eq!(book.json(1500)[0]["live"], true);
    book.closed(&s.id);
    assert_eq!(book.json(1500)[0]["live"], false);
    assert!(book.revoke(&s.id));
    assert!(book.tickets(1500).is_empty());
}

#[test]
fn the_fragment_carries_the_session_key_and_ticket_but_the_list_never_does() {
    let s = fresh_secret().unwrap();
    let mkey = [9u8; 32];
    let code = fragment("machine-1", &mkey, &s, 2000);
    assert!(code.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_'));
    let v = read_fragment(&code).unwrap();
    assert_eq!(v["m"], "machine-1");
    assert_eq!(v["d"], s.id.as_str());
    assert_eq!(v["t"], s.ticket.as_str());
    assert_eq!(v["e"], 2000);
    assert_eq!(URL_SAFE_NO_PAD.decode(v["k"].as_str().unwrap()).unwrap(), mkey);
    let private = URL_SAFE_NO_PAD.decode(v["s"].as_str().unwrap()).unwrap();
    assert_eq!(StaticKeypair::from_private(&private).unwrap().public(), &s.public);
    let mut book = Book::default();
    book.add(&s, panes(&["a"]), MIN_TTL, 1000, Instant::now()).unwrap();
    let listed = book.json(1000).to_string();
    assert!(!listed.contains(&s.ticket));
    assert!(!listed.contains(v["s"].as_str().unwrap()));
    assert_eq!(clean_panes(&json!(["a", "a", "b"])), Some(panes(&["a", "b"])));
    assert_eq!(clean_panes(&json!([])), None);
    assert_eq!(clean_panes(&json!(["a", 1])), None);
    assert_eq!(clean_panes(&json!(["bad\u{7}"])), None);
}

#[test]
fn the_guest_gate_refuses_every_command_but_the_read_list() {
    for (t, _) in NEEDS {
        assert_eq!(guest_allows(t), GUEST_COMMANDS.contains(&t), "{t}");
    }
    for t in [PTY_INPUT, "ws.send", "ws.open", "fs.read", "fs.write", "git.status", "clip.push", "push.register", "access.mine", "pty.attach", "relay.renew", "resync", "history.get", "confirm.answer", "run.log", "nope"] {
        assert!(!guest_allows(t), "{t}");
    }
    for t in GUEST_COMMANDS {
        assert!(NEEDS.iter().any(|(n, _)| *n == t), "{t}");
    }
}

fn summary() -> Value {
    json!({
        "rev": 7,
        "closedCount": 0,
        "inbox": true,
        "tabs": [
            { "key": "t1", "name": "Orrery", "project": "/Users/x/work/orrery", "tree": { "pane": "p1" }, "groups": [{ "project": "/Users/x/work/orrery", "panes": ["p1", "p2"] }], "panes": [
                { "key": "p1", "kind": "term", "preset": "claude", "agent": "claude", "title": "Claude in /Users/x/work/orrery/apps", "cwd": "/Users/x/work/orrery", "branch": "main", "state": "waiting", "rail": "waiting", "waitText": "Edit /Users/x/work/orrery/src/a.rs?", "attention": "waiting", "subagents": 1, "sessionId": "s1", "terminalId": "term-1", "dirty": false, "busy": true, "inbox": { "reason": "clash", "file": "src/a.rs" }, "menu": { "sig": "x", "items": [] }, "question": "q" },
                { "key": "p2", "kind": "term", "agent": "codex", "title": "codex", "cwd": "C:\\Users\\x", "state": "idle", "rail": "idle", "subagents": 0, "dirty": false, "busy": false }
            ]},
            { "key": "t2", "name": "Secret", "panes": [{ "key": "p3", "kind": "term", "title": "other", "state": "idle", "rail": "idle", "subagents": 0, "dirty": false, "busy": false }, { "key": "p4", "kind": "browser", "title": "Docs", "state": "running", "rail": "idle", "subagents": 0, "dirty": false, "busy": false }, { "key": "p5", "kind": "term", "preset": "shell", "agent": "deepseek", "title": "ds", "state": "idle", "rail": "idle", "subagents": 0, "dirty": false, "busy": false }, { "key": "p6", "kind": "term", "preset": "shell", "agent": "shell", "title": "zsh", "state": "idle", "rail": "idle", "subagents": 0, "dirty": false, "busy": false }] }
        ]
    })
}

#[test]
fn the_guest_snapshot_keeps_only_picked_panes_and_drops_paths_ids_and_menus() {
    let snap = guest_snapshot(&summary(), &panes(&["p1"]), 5000);
    assert_eq!(snap["t"], "ws.snapshot");
    assert_eq!(snap["guest"], true);
    assert_eq!(snap["exp"], 5000);
    assert_eq!(snap["rev"], 7);
    let tabs = snap["tabs"].as_array().unwrap();
    assert_eq!(tabs.len(), 1);
    assert_eq!(tabs[0]["name"], "Orrery");
    let ps = tabs[0]["panes"].as_array().unwrap();
    assert_eq!(ps.len(), 1);
    let p = &ps[0];
    assert_eq!(p["key"], "p1");
    assert_eq!(p["state"], "waiting");
    assert_eq!(p["busy"], true);
    for gone in ["cwd", "branch", "sessionId", "terminalId", "inbox", "menu", "question", "dirty"] {
        assert!(p.get(gone).is_none(), "{gone}");
    }
    for gone in ["project", "tree", "groups"] {
        assert!(tabs[0].get(gone).is_none(), "{gone}");
    }
    let text = snap.to_string();
    assert!(!text.contains("/Users/x"), "{text}");
    assert!(!text.contains("term-1"));
    assert!(text.contains("a.rs"));
    let none = guest_snapshot(&summary(), &panes(&["zz"]), 5000);
    assert_eq!(none["tabs"], json!([]));
}

#[test]
fn absolute_paths_collapse_to_their_last_part() {
    assert_eq!(scrub_paths("open /Users/jin/work/a.rs now"), "open …/a.rs now");
    assert_eq!(scrub_paths("cd C:\\Users\\jin\\proj"), "cd …/proj");
    assert_eq!(scrub_paths("see ~/notes/x.md"), "see …/x.md");
    assert_eq!(scrub_paths("path=\"/etc/hosts\""), "path=\"…/hosts\"");
    assert_eq!(scrub_paths("ratio 1/2 and a/b/c and /tmp"), "ratio 1/2 and a/b/c and /tmp");
    assert_eq!(scrub_paths("\\\\server\\share\\f.txt"), "…/f.txt");
    assert_eq!(scrub_paths("no path"), "no path");
    let mut item = json!({ "k": "files", "root": "/Users/x/p", "files": [{ "path": "/Users/x/p/src/a.rs" }, { "path": "src/b.rs" }] });
    scrub_item(&mut item);
    assert!(item.get("root").is_none());
    assert_eq!(item["files"][0]["path"], "a.rs");
    assert_eq!(item["files"][1]["path"], "b.rs");
    let mut tools = json!({ "k": "tools", "items": [{ "tool": "Read", "target": "/Users/x/p/secret.txt" }] });
    scrub_item(&mut tools);
    assert_eq!(tools["items"][0]["target"], "…/secret.txt");
    let mut ai = json!({ "k": "ai", "text": "I changed /home/u/p/main.rs" });
    scrub_item(&mut ai);
    assert_eq!(ai["text"], "I changed …/main.rs");
}

#[test]
fn windows_home_file_urls_mentions_and_spaced_paths_are_scrubbed() {
    assert_eq!(scrub_paths("in ~\\proj\\src\\a.rs"), "in …/a.rs");
    assert_eq!(scrub_paths("open file:///Users/jin/secret/x.txt"), "open file:…/x.txt");
    assert_eq!(scrub_paths("read @/Users/jin/work/plan.md"), "read @…/plan.md");
    assert_eq!(scrub_paths("see **/home/u/p/a.rs**"), "see **…/a.rs**");
    assert_eq!(scrub_paths("at /Volumes/My Drive/secret/x.txt done"), "at …/x.txt done");
    assert_eq!(scrub_paths("at C:\\Program Files\\Acme\\tool.exe ok"), "at …/tool.exe ok");
    assert_eq!(scrub_paths("```\n/Users/jin/a/b.rs\n```"), "```\n…/b.rs\n```");
    assert_eq!(scrub_paths("\\\\nas\\share\\team\\q.xlsx"), "…/q.xlsx");
    assert_eq!(scrub_paths("https://example.com/a/b/c"), "https://example.com/a/b/c");
    assert_eq!(scrub_paths("ratio 1/2 and a/b/c and /tmp"), "ratio 1/2 and a/b/c and /tmp");
    let home = std::env::var(if cfg!(windows) { "USERPROFILE" } else { "HOME" }).unwrap_or_default();
    if home.len() > 1 {
        let line = super::guest_filter::safe_line(&format!("Claude, {home}/My Project/src"), 120);
        assert!(!line.contains(&home), "{line}");
        assert!(!line.contains("My Project"), "{line}");
    }
}

async fn recv_env(ws: &mut Relay) -> (u16, Vec<u8>) {
    loop {
        let msg = tokio::time::timeout(Duration::from_secs(10), ws.next()).await.unwrap().unwrap().unwrap();
        if let Message::Binary(b) = msg {
            if let Ok(Envelope::Data { conn, bytes }) = decode(&b) {
                return (conn, bytes.to_vec());
            }
        }
    }
}

async fn recv_any(ws: &mut Relay, want: impl Fn(u16, &[u8]) -> bool) -> Vec<u8> {
    loop {
        let msg = tokio::time::timeout(Duration::from_secs(10), ws.next()).await.unwrap().unwrap().unwrap();
        if let Message::Binary(b) = msg {
            if b.len() >= 2 && want(u16::from_be_bytes([b[0], b[1]]), &b[2..]) {
                return b.to_vec();
            }
        }
    }
}

async fn reply_on(ws: &mut Relay, conn: u16, t: &mut Transport, want: impl Fn(&Value) -> bool) -> Value {
    loop {
        let (c, bytes) = recv_env(ws).await;
        if c != conn {
            continue;
        }
        if let Some(v) = open_json(t, &bytes) {
            if want(&v) {
                return v;
            }
        }
    }
}

async fn open_conn(ws: &mut Relay, conn: u16, guest: bool) {
    let c = Control { guest, ip: Some("203.0.113.9".into()), ..Control::new(ControlKind::Open, conn) };
    ws.send(Message::Binary(encode_control(&c).unwrap().into())).await.unwrap();
}

async fn handshake(ws: &mut Relay, conn: u16, key: &StaticKeypair, desktop: &[u8; 32], id: &str) -> Option<Transport> {
    let (init, msg1) = SessionInitiator::start(key, desktop, id).unwrap();
    ws.send(Message::Binary(encode_data(conn, &msg1).unwrap().into())).await.unwrap();
    loop {
        let msg = tokio::time::timeout(Duration::from_secs(10), ws.next()).await.unwrap().unwrap().unwrap();
        let Message::Binary(b) = msg else { continue };
        match decode(&b) {
            Ok(Envelope::Data { conn: c, bytes }) if c == conn => return init.finish(bytes).ok(),
            _ if b.len() > 2 && b[..2] == [0, 0] => {
                let v: Value = serde_json::from_slice(&b[2..]).unwrap_or(Value::Null);
                if v["t"] == "close" && v["conn"] == conn {
                    return None;
                }
            }
            _ => {}
        }
    }
}

fn control_close(conn: u16, code: u16) -> impl Fn(u16, &[u8]) -> bool {
    move |c, body| c == 0 && serde_json::from_slice::<Value>(body).is_ok_and(|v| v["t"] == "close" && v["conn"] == conn && v["code"] == code)
}

#[test]
fn a_guest_link_opens_a_read_only_session_that_revoke_cuts_with_4401() {
    let rt = runtime();
    let listener = rt.block_on(TcpListener::bind("127.0.0.1:0")).unwrap();
    let port = listener.local_addr().unwrap().port();
    let rig = rig("guest", &format!("http://127.0.0.1:{port}"), true);
    let ctx = rig.remote.ctx().unwrap();
    let phone = Phone::new("phone-a");
    assert!(lock(&ctx.devices).add(Device::new(&phone.id, &phone.id, phone.key.public(), now_secs())));
    let desktop = rig.desktop_key();
    rig.remote.enable(true);
    assert!(rig.remote.publish(&summary()));
    assert_eq!(rig.remote.call("ccm:remote-guest", &[json!({ "op": "create", "panes": ["p1"], "ttl": 60 })]).unwrap()["error"], "invalid");
    assert_eq!(rig.remote.call("ccm:remote-guest", &[json!({ "op": "create", "panes": ["nope"], "ttl": MIN_TTL })]).unwrap()["error"], "invalid");
    let made = rig.remote.call("ccm:remote-guest", &[json!({ "op": "create", "panes": ["p1"], "ttl": MIN_TTL })]).unwrap();
    assert_eq!(made["ok"], true, "{made}");
    let url = made["url"].as_str().unwrap().to_owned();
    let (base, code) = url.split_once("/app/g#").unwrap();
    assert_eq!(base, format!("http://127.0.0.1:{port}"));
    let frag = read_fragment(code).unwrap();
    let id = frag["d"].as_str().unwrap().to_owned();
    let guest_key = StaticKeypair::from_private(&URL_SAFE_NO_PAD.decode(frag["s"].as_str().unwrap()).unwrap()).unwrap();
    let listed = made["links"].to_string();
    assert!(!listed.contains(frag["t"].as_str().unwrap()));
    rt.block_on(async {
        let (stream, _) = tokio::time::timeout(Duration::from_secs(10), listener.accept()).await.unwrap().unwrap();
        let mut ws = tokio_tungstenite::accept_async(stream).await.unwrap();
        let set = recv_any(&mut ws, |c, body| c == 0 && serde_json::from_slice::<Value>(body).is_ok_and(|v| v["t"] == "guest.set")).await;
        let set: Value = serde_json::from_slice(&set[2..]).unwrap();
        assert_eq!(set["list"].as_array().unwrap().len(), 1);
        assert!(set["list"][0]["used"].is_null());

        open_conn(&mut ws, 1, false).await;
        assert!(handshake(&mut ws, 1, &guest_key, &desktop, &id).await.is_none());

        open_conn(&mut ws, 2, true).await;
        assert!(handshake(&mut ws, 2, &phone.key, &desktop, &phone.id).await.is_none());

        open_conn(&mut ws, 3, true).await;
        let mut t = handshake(&mut ws, 3, &guest_key, &desktop, &id).await.expect("guest session");
        ws.send(Message::Binary(encode_data(3, &seal_json(&mut t, &json!({ "id": "h", "t": "hello", "proto": 1, "app": "orrery-guest" }))).unwrap().into())).await.unwrap();
        let hello = reply_on(&mut ws, 3, &mut t, |v| v["re"] == "h").await;
        assert_eq!(hello["ok"], true);
        assert_eq!(hello["guest"], true);
        assert_eq!(hello["control"], false);
        assert!(hello.get("relay").is_none());
        assert!(hello.get("dangerRules").is_none());
        let snap = reply_on(&mut ws, 3, &mut t, |v| v["t"] == "ws.snapshot").await;
        assert_eq!(snap["guest"], true);
        let text = snap.to_string();
        assert!(text.contains("\"p1\""));
        assert!(!text.contains("\"p2\"") && !text.contains("\"p3\""));
        assert!(!text.contains("/Users/x"));

        for (n, cmd) in [("ws.send", json!({ "paneKey": "p1", "text": "hi" })), ("fs.read", json!({ "root": "/", "path": "a" })), ("pty.attach", json!({ "stream": 1, "sessionId": "s1", "cols": 80, "rows": 24 })), ("clip.push", json!({ "text": "x" })), ("resync", json!({}))] {
            let mut body = cmd.clone();
            body["id"] = Value::from(n);
            body["t"] = Value::from(n);
            ws.send(Message::Binary(encode_data(3, &seal_json(&mut t, &body)).unwrap().into())).await.unwrap();
            let r = reply_on(&mut ws, 3, &mut t, |v| v["re"] == n).await;
            assert_eq!(r["ok"], false, "{n}");
            assert_eq!(r["error"], "denied", "{n}");
            assert_eq!(r["detail"], "guest", "{n}");
        }
        ws.send(Message::Binary(encode_data(3, &seal_json(&mut t, &json!({ "id": "c", "t": "chat.page", "paneKey": "p2" }))).unwrap().into())).await.unwrap();
        let r = reply_on(&mut ws, 3, &mut t, |v| v["re"] == "c").await;
        assert_eq!(r["error"], "notFound");

        let rows = ctx.guard.access.rows();
        assert!(rows.iter().any(|r| r.dev.as_deref() == Some(id.as_str()) && r.result == "ok" && r.why == "guest"));
        assert!(rows.iter().any(|r| r.dev.as_deref() == Some(id.as_str()) && r.result == "denied" && r.why == "guest"));

        open_conn(&mut ws, 4, true).await;
        assert!(handshake(&mut ws, 4, &guest_key, &desktop, &id).await.is_none());

        let listed = rig.remote.call("ccm:remote-guest", &[json!({ "op": "list" })]).unwrap();
        assert_eq!(listed["links"][0]["used"], true);
        assert_eq!(listed["links"][0]["live"], true);

        let gone = rig.remote.call("ccm:remote-guest", &[json!({ "op": "revoke", "id": id })]).unwrap();
        assert_eq!(gone["ok"], true);
        assert_eq!(gone["links"], json!([]));
        let ev = reply_on(&mut ws, 3, &mut t, |v| v["t"] == "device.revoked").await;
        assert_eq!(ev["t"], "device.revoked");
        recv_any(&mut ws, control_close(3, 4401)).await;
        for _ in 0..50 {
            if ctx.live_count() == 0 {
                break;
            }
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
        assert_eq!(ctx.live_count(), 0);
        let rows = ctx.guard.access.rows();
        assert!(rows.iter().any(|r| r.dev.as_deref() == Some(id.as_str()) && r.result == "closed" && r.why == "guest_end"));
    });
    rig.remote.enable(false);
}

#[test]
fn guest_ops_need_a_registered_relay_and_a_running_remote() {
    let rig = rig("guest-off", "", false);
    assert_eq!(rig.remote.call("ccm:remote-guest", &[json!({ "op": "list" })]).unwrap()["error"], "off");
    rig.remote.enable(true);
    assert!(rig.remote.publish(&summary()));
    assert!(rig.remote.guest_summary().is_some_and(|s| s["tabs"][0]["panes"][0]["key"] == "p1"));
    let r = rig.remote.call("ccm:remote-guest", &[json!({ "op": "create", "panes": ["p1"], "ttl": MIN_TTL })]).unwrap();
    assert_eq!(r["error"], "no_relay");
    assert_eq!(rig.remote.call("ccm:remote-guest", &[json!({ "op": "revoke", "id": "guest-x" })]).unwrap()["error"], "notFound");
    assert_eq!(rig.remote.call("ccm:remote-guest", &[json!({ "op": "zap" })]).unwrap()["error"], "invalid");
    rig.remote.enable(false);
    assert_eq!(rig.remote.guest_summary(), None);
}

#[test]
fn an_open_guest_session_is_cut_with_4401_when_the_link_expires() {
    let rt = runtime();
    let listener = rt.block_on(TcpListener::bind("127.0.0.1:0")).unwrap();
    let port = listener.local_addr().unwrap().port();
    let rig = rig("guest-exp", &format!("http://127.0.0.1:{port}"), true);
    let ctx = rig.remote.ctx().unwrap();
    let desktop = rig.desktop_key();
    rig.remote.enable(true);
    assert!(rig.remote.publish(&summary()));
    let made = rig.remote.call("ccm:remote-guest", &[json!({ "op": "create", "panes": ["p1", "p2"], "ttl": MAX_TTL })]).unwrap();
    let code = made["url"].as_str().unwrap().split_once('#').unwrap().1.to_owned();
    let frag = read_fragment(&code).unwrap();
    let id = frag["d"].as_str().unwrap().to_owned();
    let guest_key = StaticKeypair::from_private(&URL_SAFE_NO_PAD.decode(frag["s"].as_str().unwrap()).unwrap()).unwrap();
    lock(&ctx.guests.book).expire_at(&id, now_secs() + 2);
    rt.block_on(async {
        let (stream, _) = tokio::time::timeout(Duration::from_secs(10), listener.accept()).await.unwrap().unwrap();
        let mut ws = tokio_tungstenite::accept_async(stream).await.unwrap();
        open_conn(&mut ws, 7, true).await;
        let mut t = handshake(&mut ws, 7, &guest_key, &desktop, &id).await.expect("guest session");
        ws.send(Message::Binary(encode_data(7, &seal_json(&mut t, &json!({ "id": "h", "t": "hello", "proto": 1 }))).unwrap().into())).await.unwrap();
        let snap = reply_on(&mut ws, 7, &mut t, |v| v["t"] == "ws.snapshot").await;
        assert_eq!(snap["tabs"][0]["panes"].as_array().unwrap().len(), 2);
        let started = Instant::now();
        reply_on(&mut ws, 7, &mut t, |v| v["t"] == "device.revoked").await;
        recv_any(&mut ws, control_close(7, 4401)).await;
        assert!(started.elapsed() < Duration::from_secs(5));
    });
    rig.remote.enable(false);
}

#[test]
fn a_link_revoked_between_handshake_and_hello_never_gets_a_session() {
    let rt = runtime();
    let listener = rt.block_on(TcpListener::bind("127.0.0.1:0")).unwrap();
    let port = listener.local_addr().unwrap().port();
    let rig = rig("guest-race", &format!("http://127.0.0.1:{port}"), true);
    let ctx = rig.remote.ctx().unwrap();
    let desktop = rig.desktop_key();
    rig.remote.enable(true);
    assert!(rig.remote.publish(&summary()));
    let made = rig.remote.call("ccm:remote-guest", &[json!({ "op": "create", "panes": ["p1"], "ttl": MIN_TTL })]).unwrap();
    let code = made["url"].as_str().unwrap().split_once('#').unwrap().1.to_owned();
    let frag = read_fragment(&code).unwrap();
    let id = frag["d"].as_str().unwrap().to_owned();
    let guest_key = StaticKeypair::from_private(&URL_SAFE_NO_PAD.decode(frag["s"].as_str().unwrap()).unwrap()).unwrap();
    rt.block_on(async {
        let (stream, _) = tokio::time::timeout(Duration::from_secs(10), listener.accept()).await.unwrap().unwrap();
        let mut ws = tokio_tungstenite::accept_async(stream).await.unwrap();
        open_conn(&mut ws, 5, true).await;
        let mut t = handshake(&mut ws, 5, &guest_key, &desktop, &id).await.expect("guest session");
        let gone = rig.remote.call("ccm:remote-guest", &[json!({ "op": "revoke", "id": id })]).unwrap();
        assert_eq!(gone["ok"], true);
        ws.send(Message::Binary(encode_data(5, &seal_json(&mut t, &json!({ "id": "h", "t": "hello", "proto": 1 }))).unwrap().into())).await.unwrap();
        recv_any(&mut ws, control_close(5, 4401)).await;
        assert_eq!(ctx.live_count(), 0);
    });
    rig.remote.enable(false);
}

#[test]
fn only_claude_codex_and_shell_terminals_can_be_shared_and_revoke_all_kills_every_link() {
    let rig = rig("guest-kind", "http://127.0.0.1:9", true);
    let ctx = rig.remote.ctx().unwrap();
    rig.remote.enable(true);
    assert!(rig.remote.publish(&summary()));
    let create = |panes: Value| rig.remote.call("ccm:remote-guest", &[json!({ "op": "create", "panes": panes, "ttl": MIN_TTL })]).unwrap();
    for bad in ["p3", "p4", "p5"] {
        let r = create(json!(["p1", bad]));
        assert_eq!(r["ok"], false, "{bad}");
        assert_eq!(r["error"], "kind", "{bad}");
    }
    assert_eq!(create(json!(["p1", "zz"]))["error"], "invalid");
    assert_eq!(create(json!(["p1", "p2"]))["ok"], true);
    assert_eq!(create(json!(["p6"]))["ok"], true);
    assert_eq!(lock(&ctx.guests.book).len(), 2);
    let rev = ctx.guests.rev();
    assert_eq!(rig.remote.call("ccm:remote-revoke-all", &[]).unwrap(), json!(true));
    assert_eq!(lock(&ctx.guests.book).len(), 0);
    assert!(ctx.guests.rev() > rev);
    assert_eq!(rig.remote.call("ccm:remote-guest", &[json!({ "op": "list" })]).unwrap()["links"], json!([]));
    rig.remote.enable(false);
}

#[test]
fn plan_cards_keep_only_counts_for_view_and_guest() {
    let card = json!({ "k": "plan", "source": "desktop", "items": [{ "text": "step", "status": "done" }], "done": 1, "total": 3, "recap": "r", "subagents_running": 1 });
    let mut view = card.clone();
    plan_counts(&mut view);
    assert_eq!(view, json!({ "k": "plan", "source": "desktop", "done": 1, "total": 3, "subagents_running": 1 }));
    let mut guest = card;
    scrub_item(&mut guest);
    assert_eq!(guest, view);
    let mut tools = json!({ "k": "tools", "items": [{ "tool": "Read" }] });
    plan_counts(&mut tools);
    assert_eq!(tools["items"][0]["tool"], "Read");
}

#[test]
fn chat_gate_drops_plan_items_and_recap_for_view_on_reply_and_polled() {
    let card = || json!({ "k": "plan", "source": "desktop", "items": [{ "text": "step", "status": "done" }], "done": 1, "total": 3, "recap": "r", "subagents_running": 1 });
    let counts = json!({ "k": "plan", "source": "desktop", "done": 1, "total": 3, "subagents_running": 1 });
    let reply = ChatMsg::Reply { id: "a".into(), result: Ok(json!({ "items": [card(), { "k": "ai", "text": "hi" }] })), watch: None };
    match gate_chat(reply, false, true) {
        ChatMsg::Reply { result: Ok(v), .. } => {
            assert_eq!(v["items"][0], counts);
            assert_eq!(v["items"][1]["text"], "hi");
        }
        _ => panic!("reply"),
    }
    let polled = ChatMsg::Polled { rows: vec![PollRow::Items { pane: "p1".into(), gen: "g".into(), items: vec![card()] }] };
    match gate_chat(polled, false, true) {
        ChatMsg::Polled { rows } => match &rows[0] {
            PollRow::Items { items, .. } => assert_eq!(items[0], counts),
            _ => panic!("row"),
        },
        _ => panic!("polled"),
    }
    let full = ChatMsg::Reply { id: "b".into(), result: Ok(json!({ "items": [card()] })), watch: None };
    match gate_chat(full, false, false) {
        ChatMsg::Reply { result: Ok(v), .. } => assert_eq!(v["items"][0], card()),
        _ => panic!("reply"),
    }
}
