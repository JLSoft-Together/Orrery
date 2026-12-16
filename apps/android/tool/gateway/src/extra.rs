use serde_json::{json, Value};

use crate::commands::{ask, Session};
use crate::conn::Conn;
use crate::data;
use crate::server::Gateway;
use crate::world::{now_ms, Checklist, ROOT};

const MAX_UPLOAD: usize = 8 * 1024 * 1024;
const MAX_CLIP: usize = 64 * 1024;
const ALPHABET: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

pub fn b64_decode(text: &str) -> Option<Vec<u8>> {
    let mut out = Vec::with_capacity(text.len() * 3 / 4);
    let mut acc = 0u32;
    let mut bits = 0;
    for byte in text.bytes().filter(|b| *b != b'=' && !b.is_ascii_whitespace()) {
        let value = ALPHABET.iter().position(|c| *c == byte)? as u32;
        acc = (acc << 6) | value;
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push((acc >> bits) as u8);
            acc &= (1 << bits) - 1;
        }
    }
    Some(out)
}

pub fn b64_encode(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len() * 4 / 3 + 4);
    for chunk in bytes.chunks(3) {
        let n = (chunk[0] as u32) << 16 | (*chunk.get(1).unwrap_or(&0) as u32) << 8 | *chunk.get(2).unwrap_or(&0) as u32;
        for i in 0..4 {
            if i <= chunk.len() {
                out.push(ALPHABET[(n >> (18 - 6 * i) & 63) as usize] as char);
            } else {
                out.push('=');
            }
        }
    }
    out
}

pub fn looks_secret(text: &str) -> bool {
    text.contains("sk-") || text.contains("AKIA") || text.to_lowercase().contains("password=")
}

pub fn check_state(run_at: Option<u64>, now: u64) -> &'static str {
    match run_at {
        None => "idle",
        Some(at) if now < at + 4000 => "running",
        Some(_) => "pass",
    }
}

fn checklist<'a>(world: &'a mut crate::world::World, dir: &str) -> &'a mut Checklist {
    world.checklists.entry(dir.to_owned()).or_insert_with(|| Checklist {
        items: vec![
            ("c1".into(), "Write tests".into(), true, false),
            ("c2".into(), "Update the changelog".into(), false, false),
            ("c3".into(), "Check lint output".into(), false, true),
        ],
        script: "npm run check".into(),
        run_at: None,
        last: "abc1234".into(),
    })
}

fn checklist_json(list: &Checklist) -> Value {
    let state = check_state(list.run_at, now_ms());
    let items: Vec<Value> = list.items.iter().map(|(id, text, done, agent)| json!({"id": id, "text": text, "done": done, "by": if *agent { "agent" } else { "user" }})).collect();
    json!({"ok": true, "items": items, "check": {"script": list.script, "state": state, "head": list.last}, "head": "abc1234"})
}

fn prompts_list(g: &Gateway, command: &Value) -> Value {
    let world = g.world.lock().unwrap();
    let cwd = command["paneKey"].as_str().and_then(|k| world.panes.iter().find(|p| p.key == k)).map(|p| if p.tab == 0 { "/work/demo" } else { "/work/api" });
    let mut hidden = 0;
    let items: Vec<Value> = world
        .prompts
        .iter()
        .filter(|p| {
            let scope = p["scope"].as_str().unwrap_or("all");
            let keep = scope == "all" || cwd.is_none() || Some(scope) == cwd;
            if !keep {
                hidden += 1;
            }
            keep
        })
        .cloned()
        .collect();
    json!({"ok": true, "items": items, "hidden": hidden, "more": 0})
}

fn prompts_save(g: &Gateway, command: &Value) -> Value {
    let title = command["title"].as_str().unwrap_or("");
    let body = command["body"].as_str().unwrap_or("");
    if looks_secret(title) || looks_secret(body) {
        return json!({"ok": false, "error": "secret"});
    }
    let mut world = g.world.lock().unwrap();
    let scope = command["scope"].as_str().unwrap_or("all");
    match command["promptId"].as_str() {
        Some(pid) => match world.prompts.iter_mut().find(|p| p["id"] == pid) {
            Some(p) => {
                p["title"] = json!(title);
                p["body"] = json!(body);
                p["scope"] = json!(scope);
            }
            None => return json!({"ok": false, "error": "not-found"}),
        },
        None => {
            if world.prompts.len() >= 12 {
                return json!({"ok": false, "error": "too-many"});
            }
            let id = format!("p{}", world.next_prompt);
            world.next_prompt += 1;
            let mut item = json!({"id": id, "title": title, "body": body, "scope": scope});
            if let Some(kind) = command["kind"].as_str() {
                item["kind"] = json!(kind);
            }
            world.prompts.push(item);
        }
    }
    world.broadcast(json!({"t": "prompts"}));
    json!({"ok": true})
}

fn fs_put(g: &Gateway, command: &Value) -> Result<Value, &'static str> {
    let up = command["up"].as_str().filter(|u| !u.is_empty() && u.len() <= 64).ok_or("invalid")?.to_owned();
    let root = command["root"].as_str().ok_or("invalid")?.to_owned();
    let seq = command["seq"].as_u64().ok_or("invalid")?;
    let bytes = b64_decode(command["b64"].as_str().ok_or("invalid")?).ok_or("invalid")?;
    let mut world = g.world.lock().unwrap();
    let entry = world.uploads.entry(up.clone()).or_insert_with(|| (root.clone(), Vec::new(), 0));
    if entry.2 != seq {
        world.uploads.remove(&up);
        return Err("order");
    }
    entry.1.extend_from_slice(&bytes);
    entry.2 += 1;
    if entry.1.len() > MAX_UPLOAD {
        world.uploads.remove(&up);
        return Err("size");
    }
    if command["last"] != true {
        return Ok(json!({"ok": true, "done": false, "next": seq + 1}));
    }
    let (root, data, _) = world.uploads.remove(&up).unwrap();
    let image = data.starts_with(&[0xFF, 0xD8]) || data.starts_with(&[0x89, b'P', b'N', b'G']);
    if !image {
        return Err("image");
    }
    let name = format!("upload-{}.{}", up, if data[0] == 0xFF { "jpg" } else { "png" });
    world.note(format!("fs.put stored {} bytes as {name}", data.len()));
    Ok(json!({"ok": true, "done": true, "path": format!("{root}/.orrery/uploads/{name}"), "name": name}))
}

pub fn run(conn: &mut Conn, g: &Gateway, session: &mut Session, command: &Value) -> bool {
    let id = &command["id"];
    match command["t"].as_str().unwrap_or("") {
        "machine.state" => conn.data(id, data::machine_state(&g.world.lock().unwrap())),
        "pipeline.get" => conn.data(id, data::pipeline(&g.world.lock().unwrap())),
        "prompts.list" => conn.data(id, prompts_list(g, command)),
        "prompts.save" => conn.data(id, prompts_save(g, command)),
        "prompts.delete" => {
            let pid = command["promptId"].clone();
            let mut world = g.world.lock().unwrap();
            world.prompts.retain(|p| p["id"] != pid);
            world.broadcast(json!({"t": "prompts"}));
            drop(world);
            conn.data(id, json!({"ok": true}));
        }
        "checklist.get" | "checklist.toggle" | "checklist.run" => {
            let dir = command["dir"].as_str().unwrap_or(ROOT).to_owned();
            let mut world = g.world.lock().unwrap();
            let list = checklist(&mut world, &dir);
            match command["t"].as_str().unwrap_or("") {
                "checklist.toggle" => {
                    let done = command["done"] == true;
                    if let Some(item) = list.items.iter_mut().find(|i| command["id"].as_str() == Some(i.0.as_str()) || command["id"] == i.0.as_str()) {
                        item.2 = done;
                    }
                }
                "checklist.run" => list.run_at = Some(now_ms()),
                _ => {}
            }
            let body = checklist_json(list);
            drop(world);
            conn.data(id, body);
        }
        "clip.push" => {
            let text = command["text"].as_str().unwrap_or("");
            if text.is_empty() {
                conn.fail(id, "invalid");
            } else if text.len() > MAX_CLIP {
                conn.fail(id, "limit");
            } else if looks_secret(text) {
                conn.fail(id, "secret");
            } else {
                g.world.lock().unwrap().clipboard.push(text.to_owned());
                conn.ok(id);
            }
        }
        "fs.put" => match fs_put(g, command) {
            Ok(body) => conn.data(id, body),
            Err(code) => conn.fail(id, code),
        },
        "qa.devices" => conn.data(id, data::qa_devices(&g.world.lock().unwrap())),
        "qa.shot" => {
            let world = g.world.lock().unwrap();
            let jpeg = b64_encode(&world.jpeg);
            conn.data(id, json!({"jpeg": jpeg, "w": 360, "h": 800, "bytes": world.jpeg.len(), "at": now_ms()}));
        }
        "qa.act" => {
            let action = command["action"].as_str().unwrap_or("");
            let device = command["device"].as_str().unwrap_or("");
            if device == "R58M99999ZZ" {
                conn.data(id, json!({"ok": false, "error": "not-connected"}));
            } else if let Some(c) = qa_confirm(action) {
                ask(conn, session, id, c.kind, command.clone(), c.title, c.detail, c.ok, "Cancel");
            } else {
                g.world.lock().unwrap().note(format!("qa.act {action} on {device}"));
                conn.data(id, json!({"ok": true}));
            }
        }
        "history.get" | "tool-spans.get" => conn.data(id, json!([])),
        _ => return false,
    }
    true
}

pub struct QaConfirm {
    pub kind: &'static str,
    pub title: &'static str,
    pub detail: &'static str,
    pub ok: &'static str,
}

pub fn qa_confirm(action: &str) -> Option<QaConfirm> {
    match action {
        "install" => Some(QaConfirm { kind: "qa.install", title: "Install on Galaxy Test?", detail: "dev.demo.app (debug)", ok: "Install" }),
        "clear" => Some(QaConfirm { kind: "qa.clear", title: "Clear app data on Galaxy Test?", detail: "dev.demo.app", ok: "Clear" }),
        "reinstall" => Some(QaConfirm { kind: "qa.reinstall", title: "Uninstall and reinstall on Galaxy Test?", detail: "dev.demo.app (debug), app data is wiped", ok: "Reinstall" }),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn destructive_qa_actions_ask_first() {
        for (action, kind) in [("install", "qa.install"), ("clear", "qa.clear"), ("reinstall", "qa.reinstall")] {
            assert_eq!(qa_confirm(action).map(|c| c.kind), Some(kind), "{action}");
        }
        assert!(qa_confirm("launch").is_none());
        assert!(qa_confirm("unknown").is_none());
    }

    #[test]
    fn base64_round_trips() {
        for sample in [&b""[..], b"a", b"ab", b"abc", b"hello world \xff\xd8"] {
            assert_eq!(b64_decode(&b64_encode(sample)).unwrap(), sample);
        }
        assert_eq!(b64_encode(b"Man"), "TWFu");
    }

    #[test]
    fn check_runs_then_passes() {
        assert_eq!(check_state(None, 10_000), "idle");
        assert_eq!(check_state(Some(10_000), 12_000), "running");
        assert_eq!(check_state(Some(10_000), 15_000), "pass");
    }

    #[test]
    fn secrets_are_spotted() {
        assert!(looks_secret("key sk-abc123"));
        assert!(!looks_secret("plain text"));
    }
}
