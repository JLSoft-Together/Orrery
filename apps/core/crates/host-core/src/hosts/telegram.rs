use std::collections::{HashMap, VecDeque};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;
use std::time::{Duration, SystemTime};

use base64::Engine;
use serde_json::{json, Value};

use crate::config::uuid;
use crate::core::HostCore;
use crate::sync::lock;
use crate::text::host_extra::extra_text;
use crate::workspace::page::ORRERY_EVENT;
use crate::workspace::{Answer, Asked, Caller, WorkspaceAction};

const ASK_FIRST: Duration = Duration::from_secs(6);
const ASK_REST: Duration = Duration::from_secs(60);
const TERMINALS_MAX: usize = 32;
const PTYS_WAIT: Duration = Duration::from_millis(1500);
const LOG_LINES: usize = 200;
const LOG_SESSIONS: usize = 20;
const SHOT_KEEP: Duration = Duration::from_secs(600);

pub fn orrery_action(inbound: &str) -> Option<&'static str> {
    Some(match inbound {
        "status" => "session.status",
        "send" => "session.send",
        "all" => "session.sendAll",
        "keys" => "session.keys",
        "tail" => "session.tail",
        "compact" => "session.compact",
        "close" => "session.closeOwner",
        "focus" => "session.focus",
        "new" => "session.create",
        "resumeList" => "session.resumeList",
        "resume" => "session.resume",
        "answer" => "session.answer",
        _ => return None,
    })
}

fn fail(error: &str) -> Value {
    json!({ "ok": false, "error": error })
}

fn text<'a>(p: &'a Value, key: &str) -> &'a str {
    p.get(key).and_then(Value::as_str).unwrap_or("")
}

pub fn ask_request(id: &str, req: &Value) -> Option<Value> {
    let action = orrery_action(req.get("action")?.as_str()?)?;
    Some(json!({ "id": id, "action": action, "args": req, "caller": Caller::Telegram.to_json() }))
}

pub fn ask_payload(id: &str, req: &Value, now_ms: u64) -> Option<Value> {
    let mut out = ask_request(id, req)?;
    out["expires"] = json!(now_ms + (ASK_FIRST + ASK_REST).as_millis() as u64);
    Some(out)
}

fn now_ms() -> u64 {
    SystemTime::now().duration_since(SystemTime::UNIX_EPOCH).map(|d| d.as_millis() as u64).unwrap_or(0)
}

pub fn answer_value(id: &str, a: Answer) -> Value {
    match a {
        Answer::Reply(v) => v,
        Answer::Slow => json!({ "ok": false, "error": "slow", "ask": id }),
        Answer::Failed(m) => fail(m.code()),
    }
}

fn ask_native(core: &HostCore, req: &Value) -> Value {
    let Some(action) = req["action"].as_str().and_then(WorkspaceAction::parse) else { return fail("unavailable") };
    match core.workspace().ask(action, req["args"].clone(), &Caller::Telegram, ASK_FIRST) {
        Asked::Reply(v) => waking_value(v),
        Asked::Offline => fail("offline"),
    }
}

pub fn waking_value(v: Value) -> Value {
    match v["waking"].as_str() {
        Some(id) => json!({ "ok": false, "error": "slow", "ask": id, "pane": true }),
        None => v,
    }
}

fn ask(core: &HostCore, p: &Value) -> Value {
    let id = uuid();
    let Some(req) = p.get("req").filter(|r| r.is_object()).and_then(|r| ask_payload(&id, r, now_ms())) else { return fail("unavailable") };
    match core.page() {
        Some(page) => answer_value(&id, page.ask_page(&id, ORRERY_EVENT, req, ASK_FIRST, true)),
        None => ask_native(core, &req),
    }
}

fn ask_wait(core: &HostCore, p: &Value) -> Value {
    let id = text(p, "ask");
    if id.is_empty() || id.len() > 64 {
        return fail("noReply");
    }
    match core.page() {
        Some(page) => page.resume_page(id, ORRERY_EVENT, ASK_REST).unwrap_or_else(|m| fail(m.code())),
        None => core.workspace_service().wake_result(id, ASK_REST).unwrap_or_else(|| fail("noReply")),
    }
}

pub fn terminal_row(id: &str, t: Option<&Value>) -> Value {
    let Some(t) = t else { return json!({ "id": id, "status": "unknown" }) };
    let mut row = json!({ "id": id, "status": t["status"].as_str().unwrap_or("unknown") });
    if let Some(ms) = t["statusSince"].as_str().and_then(core_transcript::time::parse_iso) {
        row["since"] = json!(ms);
    }
    if let Some(w) = t.get("waitingFor").filter(|w| !w.is_null()) {
        row["waitingFor"] = w.clone();
    }
    row
}

fn terminals(core: &HostCore, p: &Value) -> Value {
    let ids = p.get("ids").and_then(Value::as_array).map(|a| a.iter().filter_map(Value::as_str).filter(|s| !s.is_empty() && s.len() <= 128).take(TERMINALS_MAX).collect::<Vec<_>>()).unwrap_or_default();
    let Some(tap) = core.serve_tap() else { return json!([]) };
    Value::Array(ids.into_iter().map(|id| terminal_row(id, tap.terminal(id).as_ref())).collect())
}

pub fn type_args(p: &Value) -> Option<(&str, &str, bool)> {
    let pane = p.get("pane").and_then(Value::as_str).filter(|s| !s.is_empty() && s.len() <= 128)?;
    let data = p.get("data").and_then(Value::as_str).filter(|d| !d.is_empty() && d.len() <= core_desk::telegram::fast::TYPE_MAX)?;
    Some((pane, data, p.get("submit") == Some(&Value::Bool(true))))
}

pub fn pty_rows(census: Option<Vec<Value>>) -> Value {
    let Some(rows) = census else { return Value::Null };
    Value::Array(
        rows.iter()
            .filter(|r| r["alive"] == true)
            .filter_map(|r| {
                let id = r["id"].as_str().filter(|s| !s.is_empty() && s.len() <= 128)?;
                let cwd = r["liveCwd"].as_str().filter(|s| !s.is_empty()).or_else(|| r["cwd"].as_str())?;
                Some(json!({ "id": id, "preset": r["preset"].as_str().unwrap_or(""), "cwd": cwd }))
            })
            .collect(),
    )
}

fn type_into(core: &HostCore, p: &Value) -> Value {
    let Some((pane, data, submit)) = type_args(p) else { return json!(false) };
    if !core.pty.input(pane, data) {
        return json!(false);
    }
    if submit {
        std::thread::sleep(crate::term_hub::SUBMIT_DELAY);
        return json!(core.pty.input(pane, "\r"));
    }
    json!(true)
}

pub fn pick_device(snapshot: &Value, serial: Option<&str>) -> Option<(String, String)> {
    snapshot["devices"].as_array()?.iter().find_map(|d| {
        let id = d["id"].as_str()?;
        let ready = d["online"] == Value::Bool(true) && d["state"] == "ready";
        (ready && serial.is_none_or(|s| s == id)).then(|| (id.to_owned(), d["name"].as_str().unwrap_or(id).to_owned()))
    })
}

pub fn png_bytes(raw: &str) -> Option<Vec<u8>> {
    let b64 = raw.strip_prefix("data:image/png;base64,").unwrap_or(raw);
    base64::engine::general_purpose::STANDARD.decode(b64).ok().filter(|b| b.starts_with(&[0x89, 0x50, 0x4e, 0x47]))
}

fn shot_dir() -> PathBuf {
    std::env::temp_dir().join("orrery-telegram")
}

fn sweep(dir: &Path, keep: Duration) {
    let Ok(entries) = std::fs::read_dir(dir) else { return };
    let now = SystemTime::now();
    for e in entries.flatten() {
        let old = e.metadata().and_then(|m| m.modified()).ok().and_then(|t| now.duration_since(t).ok()).is_some_and(|age| age > keep);
        if old {
            let _ = std::fs::remove_file(e.path());
        }
    }
}

pub fn save_shot(dir: &Path, png: &[u8]) -> Option<PathBuf> {
    std::fs::create_dir_all(dir).ok()?;
    sweep(dir, SHOT_KEEP);
    let file = dir.join(format!("{}.png", uuid()));
    std::fs::write(&file, png).ok()?;
    Some(file)
}

fn screenshot(core: &HostCore, p: &Value) -> Value {
    let serial = p.get("serial").and_then(Value::as_str).filter(|s| !s.is_empty());
    let Ok(snapshot) = core.call_inside("ccm:dev-snapshot", json!([])) else { return fail("none") };
    let Some((id, name)) = pick_device(&snapshot, serial) else { return fail("none") };
    let cap = core.call_inside("ccm:dev-screencap", json!([id])).unwrap_or_else(|_| fail("failed"));
    let png = (cap["ok"] == Value::Bool(true)).then(|| cap["png"].as_str().and_then(png_bytes)).flatten();
    match png.and_then(|b| save_shot(&shot_dir(), &b)) {
        Some(file) => json!({ "ok": true, "png": file.to_string_lossy(), "device": name }),
        None => fail("failed"),
    }
}

pub fn trusted_configs(list: &Value) -> Vec<Value> {
    list.as_array()
        .map(|a| {
            a.iter()
                .filter(|c| !core_desk::run::configs::needs_trust(c))
                .filter_map(|c| Some(json!({ "id": c["id"].as_str()?, "name": c["name"].as_str()? })))
                .collect()
        })
        .unwrap_or_default()
}

fn configs(core: &HostCore, project: &str) -> Value {
    core.call_inside_allowing("ccm:run-configs", json!([project]), project).unwrap_or_else(|_| json!([]))
}

pub fn wants_device(cfg: &Value) -> bool {
    cfg["type"] != "custom" && cfg["device"] == "selected"
}

pub fn first_ready(devices: &Value) -> Option<String> {
    devices.as_array()?.iter().find(|d| d["state"] == "ready").and_then(|d| d["id"].as_str()).map(str::to_owned)
}

pub fn start_result(res: &Value) -> Value {
    match (res["ok"].as_bool(), res["sessionId"].as_str()) {
        (Some(true), Some(id)) => json!({ "ok": true, "sessionId": id }),
        (Some(true), None) => fail("failed"),
        _ => fail(res["error"]["code"].as_str().or_else(|| res["error"].as_str()).unwrap_or("failed")),
    }
}

fn run_start(core: &HostCore, p: &Value) -> Value {
    let (project, config_id) = (text(p, "project"), text(p, "configId"));
    let list = configs(core, project);
    let Some(cfg) = list.as_array().and_then(|a| a.iter().find(|c| c["id"] == config_id)).cloned() else { return fail("config-missing") };
    if core_desk::run::configs::needs_trust(&cfg) {
        return fail("config-missing");
    }
    let device = if wants_device(&cfg) { core.call_inside("ccm:run-devices", json!([])).ok().as_ref().and_then(first_ready) } else { None };
    match core.call_inside_allowing("ccm:run-start", json!([{ "root": project, "configId": config_id, "deviceId": device }]), project) {
        Ok(res) => start_result(&res),
        Err(_) => fail("failed"),
    }
}

#[derive(Default)]
pub struct RunLogs {
    order: VecDeque<String>,
    lines: HashMap<String, Vec<String>>,
}

impl RunLogs {
    pub fn push(&mut self, id: &str, add: &[Value]) {
        if !self.lines.contains_key(id) {
            self.order.push_back(id.to_owned());
        }
        let list = self.lines.entry(id.to_owned()).or_default();
        list.extend(add.iter().filter_map(|l| l.as_str().or_else(|| l["text"].as_str())).map(str::to_owned));
        if list.len() > LOG_LINES {
            list.drain(..list.len() - LOG_LINES);
        }
        while self.order.len() > LOG_SESSIONS {
            if let Some(old) = self.order.pop_front() {
                self.lines.remove(&old);
            }
        }
    }

    pub fn get(&self, id: &str) -> Vec<String> {
        self.lines.get(id).cloned().unwrap_or_default()
    }
}

#[derive(Default)]
pub struct Feed {
    on: AtomicBool,
    logs: Mutex<RunLogs>,
}

pub fn listen(core: &HostCore) {
    core.hosts.telegram.on.store(true, Ordering::Relaxed);
}

pub fn on_run_event(core: &HostCore, event: &Value) {
    if !core.hosts.telegram.on.load(Ordering::Relaxed) {
        return;
    }
    match event["type"].as_str() {
        Some("log") => {
            if let (Some(id), Some(lines)) = (event["sessionId"].as_str(), event["lines"].as_array()) {
                lock(&core.hosts.telegram.logs).push(id, lines);
            }
        }
        Some("session") if event["session"].is_object() => {
            let Some(me) = core.arc() else { return };
            let session = event["session"].clone();
            std::thread::spawn(move || {
                let _ = me.call_inside("desk:tg-run-state", json!([{ "session": session }]));
                if session["state"] == "failed" {
                    let _ = me.call_inside("desk:tg-run-failed", json!([{ "session": session }]));
                }
            });
        }
        _ => {}
    }
}

fn confirm_command(core: &HostCore, p: &Value) -> bool {
    let t = extra_text(&core.locale());
    let (title, detail, ok) = t.tg_command(text(p, "kind") == "receive", text(p, "file"));
    core.ask_ok(&title, &detail, &ok, &t.cancel())
}

pub fn call(core: &HostCore, method: &str, p: &Value) -> Option<Result<Value, String>> {
    let v = match method {
        "telegram.locale" => json!(if core.locale() == "en" { "en" } else { "vi" }),
        "telegram.ask" => ask(core, p),
        "telegram.askWait" => ask_wait(core, p),
        "telegram.adopt" => crate::adopt::dispatch(core, crate::adopt::plan::Origin::Telegram, std::slice::from_ref(p)),
        "telegram.terminals" => terminals(core, p),
        "telegram.type" => type_into(core, p),
        "telegram.ptys" => pty_rows(core.pty.census(PTYS_WAIT)),
        "telegram.load" => crate::disk::sys_sample::sample(),
        "telegram.focus" => {
            core.ui().show_main();
            json!(true)
        }
        "telegram.screenshot" => screenshot(core, p),
        "telegram.runConfigs" => json!(trusted_configs(&configs(core, text(p, "project")))),
        "telegram.runStart" => run_start(core, p),
        "telegram.runLog" => json!(lock(&core.hosts.telegram.logs).get(text(p, "sessionId"))),
        "telegram.confirmCommand" => json!(confirm_command(core, p)),
        "telegram.bigUpload" => json!({ "result": fail("failed") }),
        "telegram.user" => fail("failed"),
        _ => return None,
    };
    Some(Ok(v))
}

#[cfg(test)]
mod tests;
