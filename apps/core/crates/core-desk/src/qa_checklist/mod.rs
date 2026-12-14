pub mod parse;

use crate::preview::checklist;
use crate::release_build::{fail, root_of};
use crate::util::{now_ms, write_atomic};
use crate::{arg, Caller, Ctx, Desk, DeskEnv};
use base64::Engine;
use parse::{fail_line, is_stamp, parse_json, parse_md, report_md, template, template_file};
use serde_json::{json, Value};
use std::path::{Path, PathBuf};

pub const MODULE: &str = "qaChecklist";
const FILE_MAX: u64 = 512 * 1024;
const SHOT_MAX: usize = 24 * 1024 * 1024;

fn qa_dir(root: &str) -> PathBuf {
    Path::new(root).join(".jin").join("qa")
}

fn read_small(p: &Path) -> Option<String> {
    let m = std::fs::metadata(p).ok()?;
    if !m.is_file() || m.len() > FILE_MAX {
        return None;
    }
    std::fs::read_to_string(p).ok()
}

fn load(root: &str, vi: bool) -> Value {
    let dir = qa_dir(root);
    let json_file = dir.join("checklist.json");
    let md_file = dir.join("checklist.md");
    if json_file.exists() {
        return match read_small(&json_file).and_then(|t| parse_json(&t)) {
            Some(items) => json!({"ok": true, "exists": true, "source": "json", "file": json_file.to_string_lossy(), "items": items}),
            None => json!({"ok": false, "error": "parse", "file": json_file.to_string_lossy()}),
        };
    }
    if let Some(t) = read_small(&md_file) {
        return json!({"ok": true, "exists": true, "source": "md", "file": md_file.to_string_lossy(), "items": parse_md(&t)});
    }
    json!({"ok": true, "exists": false, "source": "template", "file": json_file.to_string_lossy(), "items": template(vi)})
}

fn vi_of(req: &Value) -> bool {
    req["lang"].as_str() == Some("vi")
}

fn safe_name(id: &str) -> String {
    let s: String = id.chars().map(|c| if c.is_ascii_alphanumeric() || c == '-' || c == '_' { c } else { '-' }).take(64).collect();
    if s.is_empty() { "item".into() } else { s }
}

fn shot(ctx: &Ctx, caller: &Caller, device: &str, dir: &Path, name: &str) -> Option<String> {
    let res = caller.call(ctx, "ccm:dev-screencap", json!([device])).ok()?;
    let data = res["png"].as_str()?.strip_prefix("data:image/png;base64,")?;
    if data.len() > SHOT_MAX * 4 / 3 + 4 {
        return None;
    }
    let bytes = base64::engine::general_purpose::STANDARD.decode(data).ok()?;
    std::fs::create_dir_all(dir).ok()?;
    let file = dir.join(format!("{}.png", safe_name(name)));
    std::fs::write(&file, bytes).ok()?;
    Some(file.to_string_lossy().to_string())
}

fn on_fail(ctx: &Ctx, caller: &Caller, req: &Value) -> Value {
    let root = match root_of(ctx, req.get("root").unwrap_or(&Value::Null)) {
        Ok(r) => r,
        Err(v) => return v,
    };
    let Some(stamp) = req["stamp"].as_str().filter(|s| is_stamp(s)) else { return fail("invalid") };
    let item = &req["item"];
    let (Some(id), Some(screen), Some(step)) = (item["id"].as_str(), item["screen"].as_str(), item["step"].as_str()) else { return fail("invalid") };
    let line = fail_line(screen, step, req["note"].as_str().unwrap_or(""));
    let dir = qa_dir(&root).join("runs").join(stamp);
    let device = req["device"].as_str().filter(|d| !d.is_empty() && d.len() <= 128 && !d.chars().any(char::is_control));
    let shot = device.and_then(|d| shot(ctx, caller, d, &dir, id));
    let todo = checklist::data_dir().and_then(|data| checklist::add(&data, &checklist::toplevel(&root), "owner", &line, now_ms()).ok()).and_then(|i| i["id"].as_str().map(String::from));
    json!({"ok": true, "line": line, "shot": shot, "todo": todo, "shotTried": device.is_some()})
}

fn on_export(ctx: &Ctx, req: &Value) -> Value {
    let root = match root_of(ctx, req.get("root").unwrap_or(&Value::Null)) {
        Ok(r) => r,
        Err(v) => return v,
    };
    let Some(stamp) = req["stamp"].as_str().filter(|s| is_stamp(s)) else { return fail("invalid") };
    let loaded = load(&root, vi_of(req));
    let Some(items) = loaded["items"].as_array() else { return fail("parse") };
    let build = req["build"].as_str().unwrap_or("");
    let when = req["when"].as_str().unwrap_or(stamp);
    let (md, fails, done) = report_md(build, when, items, &req["results"]);
    let dir = qa_dir(&root).join("runs").join(stamp);
    if std::fs::create_dir_all(&dir).is_err() {
        return fail("write-failed");
    }
    let file = dir.join("QA.md");
    if write_atomic(&file, &md).is_err() {
        return fail("write-failed");
    }
    json!({"ok": true, "file": file.to_string_lossy(), "fails": fails, "checked": done, "total": items.len()})
}

pub fn register(desk: &mut Desk, _env: &DeskEnv) {
    desk.on(MODULE, "ccm:qa-checklist-load", |ctx, args| {
        let req = arg(args, 0);
        Ok(match root_of(ctx, req.get("root").unwrap_or(&Value::Null)) {
            Ok(root) => load(&root, vi_of(req)),
            Err(v) => v,
        })
    });
    desk.on(MODULE, "ccm:qa-checklist-create", |ctx, args| {
        let req = arg(args, 0);
        let root = match root_of(ctx, req.get("root").unwrap_or(&Value::Null)) {
            Ok(r) => r,
            Err(v) => return Ok(v),
        };
        let dir = qa_dir(&root);
        if !dir.join("checklist.json").exists() && !dir.join("checklist.md").exists() {
            if std::fs::create_dir_all(&dir).is_err() || write_atomic(&dir.join("checklist.json"), &template_file(vi_of(req))).is_err() {
                return Ok(fail("write-failed"));
            }
        }
        Ok(load(&root, vi_of(req)))
    });
    let caller = desk.caller();
    desk.on(MODULE, "ccm:qa-fail", move |ctx, args| Ok(on_fail(ctx, &caller, arg(args, 0))));
    desk.on(MODULE, "ccm:qa-export", |ctx, args| Ok(on_export(ctx, arg(args, 0))));
}
