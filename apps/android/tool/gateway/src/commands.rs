use std::collections::{HashMap, HashSet};

use serde_json::{json, Value};

use crate::conn::Conn;
use crate::server::Gateway;
use crate::world::World;

pub const MAX_ATTACH: usize = 4;

pub struct Pending {
    pub kind: String,
    pub re: Value,
    pub arg: Value,
}

pub struct Session {
    pub streams: HashSet<u32>,
    pub confirms: HashMap<String, Pending>,
    pub next_cid: u32,
    pub fs_text: String,
    pub fs_mtime: u64,
    pub fs_watching: bool,
    pub push_token: Option<String>,
}

impl Session {
    pub fn new() -> Self {
        Self {
            streams: HashSet::new(),
            confirms: HashMap::new(),
            next_cid: 1,
            fs_text: "void main() {}\n".into(),
            fs_mtime: 1000,
            fs_watching: false,
            push_token: None,
        }
    }
}

pub fn ask(conn: &mut Conn, session: &mut Session, id: &Value, kind: &str, arg: Value, title: &str, detail: &str, ok: &str, cancel: &str) {
    let cid = format!("cid{}", session.next_cid);
    session.next_cid += 1;
    session.confirms.insert(cid.clone(), Pending { kind: kind.into(), re: id.clone(), arg });
    conn.json(&json!({"re": id, "ok": true, "confirm": cid}));
    conn.json(&json!({"t": "confirm.ask", "cid": cid, "re": id, "title": title, "detail": detail, "ok": ok, "cancel": cancel}));
}

fn attach(conn: &mut Conn, session: &mut Session, command: &Value) {
    let id = &command["id"];
    let Some(stream) = command["stream"].as_u64().filter(|s| *s >= 1) else {
        return conn.fail(id, "invalid");
    };
    let stream = stream as u32;
    if session.streams.contains(&stream) {
        return conn.fail(id, "invalid");
    }
    if session.streams.len() >= MAX_ATTACH {
        return conn.fail(id, "limit");
    }
    session.streams.insert(stream);
    conn.json(&json!({"re": id, "ok": true, "stream": stream}));
    conn.json(&json!({"t": "pty.ready", "stream": stream, "cols": 80, "rows": 24}));
    conn.pty(stream, b"replay\r\n");
    for n in 0..3000u32 {
        let line = format!("\x1b[3{}mline {:05} the quick brown fox jumps over the lazy dog\x1b[0m\r\n", n % 7 + 1, n);
        conn.pty(stream, line.as_bytes());
    }
}

fn chat_items(command: &Value) -> Vec<Value> {
    let _ = command;
    let mut items = vec![];
    for i in 0..12u32 {
        if i % 2 == 0 {
            items.push(json!({"id": format!("m{i}"), "seq": i, "rev": 1, "k": "me", "text": format!("Question {i} xin chao")}));
        } else {
            items.push(json!({"id": format!("a{i}"), "seq": i, "rev": 1, "k": "ai", "text": format!("# Heading {i}\n\n**bold** and `code`\n\n- one\n- two\n\nLong line of text to wrap around the screen width for checking layout and font scale behaviour {i}.")}));
        }
    }
    items
}

fn pane_of<'a>(world: &'a mut World, command: &Value) -> Option<&'a mut crate::world::PaneState> {
    let key = command["paneKey"].as_str()?;
    world.pane_mut(key)
}

pub fn run(conn: &mut Conn, g: &Gateway, session: &mut Session, command: &Value) -> bool {
    let id = &command["id"];
    match command["t"].as_str().unwrap_or("") {
        "pty.attach" => attach(conn, session, command),
        "pty.detach" => {
            if let Some(stream) = command["stream"].as_u64() {
                session.streams.remove(&(stream as u32));
            }
            conn.ok(id);
        }
        "pty.resize" => conn.ok(id),
        "push.register" => {
            let token = command["token"].as_str().unwrap_or("");
            let plain = (16..=512).contains(&token.len()) && token.bytes().all(|b| b.is_ascii_alphanumeric() || matches!(b, b':' | b'_' | b'.' | b'-'));
            let locale = command["locale"].as_str().unwrap_or("");
            if !plain || !matches!(locale, "vi" | "en") || !matches!(command["platform"].as_str(), Some("android" | "ios")) {
                conn.fail(id, "invalid");
                return true;
            }
            session.push_token = Some(token.to_owned());
            conn.json(&json!({"re": id, "ok": true, "stored": token}));
        }
        "push.unregister" => {
            session.push_token = None;
            conn.json(&json!({"re": id, "ok": true, "stored": null}));
        }
        "chat.watch" | "chat.page" => {
            conn.json(&json!({"re": id, "ok": true, "paneKey": command["paneKey"], "agent": "claude", "gen": "g1", "items": chat_items(command), "older": null}));
        }
        "chat.unwatch" => conn.ok(id),
        "ws.send" => {
            conn.json(&json!({"re": id, "ok": true, "submitted": true}));
            let text = command["text"].as_str().unwrap_or("").to_owned();
            let mut world = g.world.lock().unwrap();
            world.seq += 1;
            let n = world.seq;
            let key = command["paneKey"].clone();
            world.broadcast(json!({"t": "chat.items", "paneKey": key, "gen": "g1", "items": [{"id": format!("u{n}"), "seq": 100 + n, "rev": 1, "k": "me", "text": text}]}));
        }
        "ws.reply" => reply(conn, g, command),
        "ws.snooze" | "terminal.snooze" => {
            let minutes = command["minutes"].clone();
            {
                let mut world = g.world.lock().unwrap();
                if let Some(p) = pane_of(&mut world, command) {
                    p.snoozed = !minutes.is_null();
                }
                world.push_workspace();
            }
            conn.json(&json!({"re": id, "ok": true, "minutes": minutes}));
        }
        "ws.menu" => menu(conn, g, command),
        "ws.keys" => {
            let key = command["paneKey"].as_str().unwrap_or("").to_owned();
            conn.ok(id);
            g.world.lock().unwrap().settle(&key);
        }
        "ws.get" => {
            conn.ok(id);
            let world = g.world.lock().unwrap();
            conn.json(&crate::data::workspace(&world));
        }
        "ws.open" => conn.json(&json!({"re": id, "ok": true, "paneKey": "pane1"})),
        "ws.rename" | "ws.move" | "ws.reopen" | "ws.compact" | "terminal.alias" | "terminal.note" | "terminal.dismiss" => conn.ok(id),
        "ws.handoff" | "ws.merge" => conn.json(&json!({"re": id, "ok": true, "prefilled": true})),
        "ws.close" => {
            let key = command["paneKey"].as_str().unwrap_or("pane1").to_owned();
            ask(conn, session, id, "close", json!({"paneKey": key}), "Close this pane?", "The agent in it stops.", "Close", "Keep");
        }
        "confirm.answer" => answer(conn, g, session, command),
        _ => return false,
    }
    true
}

fn reply(conn: &mut Conn, g: &Gateway, command: &Value) {
    let id = &command["id"];
    let text = command["text"].as_str().unwrap_or("");
    let rules = g.world.lock().unwrap().rules.clone();
    if command["authed"] != true {
        if let Some(rule) = crate::danger::matching(&rules, text) {
            conn.json(&json!({"re": id, "ok": false, "error": "needsAuth", "rule": rule, "message": "This command needs device authentication on the phone", "detail": "needsAuth"}));
            return;
        }
    }
    let key = command["paneKey"].as_str().unwrap_or("").to_owned();
    let asked = g.world.lock().unwrap().pane_mut(&key).is_some_and(|p| p.asked());
    if !asked {
        return conn.fail(id, "notWaiting");
    }
    conn.json(&json!({"re": id, "ok": true, "submitted": true}));
    g.world.lock().unwrap().settle(&key);
}

fn menu(conn: &mut Conn, g: &Gateway, command: &Value) {
    let id = &command["id"];
    let key = command["paneKey"].as_str().unwrap_or("").to_owned();
    let sig = command["sig"].as_str().unwrap_or("");
    let index = command["index"].as_u64().unwrap_or(0);
    let outcome = {
        let mut world = g.world.lock().unwrap();
        match world.pane_mut(&key).and_then(|p| p.menu.clone()) {
            None => Err("notFound"),
            Some(m) if m["sig"] != sig => Err("busy"),
            Some(m) => match m["items"].as_array().and_then(|items| items.iter().find(|i| i["index"] == index)) {
                None => Err("notFound"),
                Some(item) if item["other"] == true => Err("invalid"),
                Some(_) => Ok(()),
            },
        }
    };
    match outcome {
        Ok(()) => {
            conn.ok(id);
            g.world.lock().unwrap().settle(&key);
        }
        Err(code) => conn.fail(id, code),
    }
}

fn answer(conn: &mut Conn, g: &Gateway, session: &mut Session, command: &Value) {
    let id = &command["id"];
    let cid = command["cid"].as_str().unwrap_or("").to_owned();
    let Some(pending) = session.confirms.remove(&cid) else {
        return conn.fail(id, "notFound");
    };
    if command["ok"] != true {
        return conn.json(&json!({"re": id, "ok": true, "cancelled": true}));
    }
    if crate::viewer::holds_secret(&pending.kind, &pending.arg) {
        return crate::viewer::ask_secret(conn, session, id, &pending.kind, pending.arg);
    }
    conn.json(&json!({"re": id, "ok": true, "data": {"ok": true}}));
    let mut world = g.world.lock().unwrap();
    world.note(format!("confirmed {} {}", pending.kind, pending.arg));
    if pending.kind == "close" {
        let key = pending.arg["paneKey"].as_str().unwrap_or("").to_owned();
        world.panes.retain(|p| p.key != key);
        world.push_workspace();
    } else {
        let _ = &pending.re;
        crate::viewer::confirmed(&mut world, &pending.kind, &pending.arg);
    }
}
