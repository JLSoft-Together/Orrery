use std::collections::HashSet;

use serde_json::{json, Map, Value};

pub const LIST: &str = "ccm:remote-qa-devices";
pub const ACT: &str = "ccm:remote-qa-act";
pub const SHOT: &str = "ccm:remote-qa-shot";
pub const MAX_DEVICES: usize = 16;
pub const MAX_APPS: usize = 8;
pub const MAX_NAME: usize = 60;
pub const MAX_CODE: usize = 40;
const SERIAL_MAX: usize = 128;
const SESSION_MAX: usize = 64;
const PKG_MAX: usize = 255;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Action {
    Install,
    Launch,
    Clear,
    Reinstall,
}

impl Action {
    pub fn parse(raw: &str) -> Option<Action> {
        match raw {
            "install" => Some(Action::Install),
            "launch" => Some(Action::Launch),
            "clear" => Some(Action::Clear),
            "reinstall" => Some(Action::Reinstall),
            _ => None,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Action::Install => "install",
            Action::Launch => "launch",
            Action::Clear => "clear",
            Action::Reinstall => "reinstall",
        }
    }

    pub fn channel(self) -> &'static str {
        match self {
            Action::Install => "ccm:dev-install",
            Action::Launch => "ccm:dev-open-app",
            Action::Clear => "ccm:dev-clear-data",
            Action::Reinstall => "ccm:dev-reinstall",
        }
    }

    pub fn needs_apk(self) -> bool {
        matches!(self, Action::Install | Action::Reinstall)
    }

    pub fn why(self) -> &'static str {
        match self {
            Action::Install => "qa_install",
            Action::Launch => "qa_launch",
            Action::Clear => "qa_clear",
            Action::Reinstall => "qa_reinstall",
        }
    }
}

pub const SHOT_WHY: &str = "qa_shot";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Target {
    pub pkg: String,
    pub apk: Option<String>,
    pub variant: String,
}

pub fn valid_serial(s: &str) -> bool {
    !s.is_empty() && s.len() <= SERIAL_MAX && !s.starts_with('-') && s.bytes().all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'.' | b':' | b'@' | b'%' | b'[' | b']' | b'-'))
}

pub fn valid_session(s: &str) -> bool {
    !s.is_empty() && s.len() <= SESSION_MAX && s.bytes().all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_'))
}

pub fn valid_pkg(s: &str) -> bool {
    if s.is_empty() || s.len() > PKG_MAX {
        return false;
    }
    let parts: Vec<&str> = s.split('.').collect();
    parts.len() >= 2 && parts.iter().all(|p| p.chars().next().is_some_and(|c| c.is_ascii_alphabetic()) && p.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_'))
}

fn is_apk(path: &str) -> bool {
    path.rsplit_once('.').is_some_and(|(_, ext)| ext.eq_ignore_ascii_case("apk"))
}

fn clip(s: &str, n: usize) -> String {
    s.chars().filter(|c| !c.is_control()).take(n).collect()
}

fn field<'a>(v: &'a Value, key: &str) -> Option<&'a str> {
    v.get(key).and_then(Value::as_str).filter(|s| !s.is_empty())
}

pub fn args(t: &str, cmd: &Value) -> Option<Value> {
    match t {
        "qa.devices" => Some(json!([{}])),
        "qa.shot" => {
            let device = field(cmd, "device").filter(|d| valid_serial(d))?;
            Some(json!([{ "device": device }]))
        }
        "qa.act" => {
            let device = field(cmd, "device").filter(|d| valid_serial(d))?;
            let action = Action::parse(field(cmd, "action")?)?;
            let session = field(cmd, "session").filter(|s| valid_session(s))?;
            Some(json!([{ "device": device, "action": action.as_str(), "session": session }]))
        }
        _ => None,
    }
}

pub fn with_full(mut args: Value, full: bool) -> Value {
    if let Some(req) = args.get_mut(0).and_then(Value::as_object_mut) {
        req.insert("full".into(), Value::Bool(full));
    }
    args
}

fn is_emulator(id: &str) -> bool {
    id.starts_with("emulator-")
}

pub fn devices_of(snapshot: &Value) -> Vec<Value> {
    let Some(rows) = snapshot.get("devices").and_then(Value::as_array) else { return Vec::new() };
    rows.iter()
        .filter(|d| d.get("online") == Some(&Value::Bool(true)))
        .filter_map(|d| {
            let id = field(d, "id").filter(|i| valid_serial(i))?;
            let name = field(d, "name").map_or_else(|| id.to_owned(), |n| clip(n, MAX_NAME));
            let state = field(d, "state").unwrap_or("offline");
            Some(json!({ "id": id, "name": name, "state": clip(state, 20), "ready": state == "ready", "emulator": is_emulator(id), "transport": clip(field(d, "transport").unwrap_or("usb"), 10) }))
        })
        .take(MAX_DEVICES)
        .collect()
}

pub fn ready_name(snapshot: &Value, serial: &str) -> Option<String> {
    devices_of(snapshot).into_iter().find(|d| d["id"] == serial && d["ready"] == Value::Bool(true)).and_then(|d| d["name"].as_str().map(str::to_owned))
}

fn pkg_of(s: &Value) -> Option<&str> {
    s.get("apk").and_then(|a| field(a, "applicationId")).or_else(|| field(s, "appId")).filter(|p| valid_pkg(p))
}

fn at_of(s: &Value) -> i64 {
    s.get("endedAt").and_then(Value::as_i64).or_else(|| s.get("startedAt").and_then(Value::as_i64)).unwrap_or(0)
}

fn target(s: &Value) -> Option<Target> {
    let pkg = pkg_of(s)?.to_owned();
    let apk = s.get("apk").and_then(|a| field(a, "path")).filter(|p| is_apk(p)).map(str::to_owned);
    let variant = s.get("apk").and_then(|a| field(a, "variant")).map(|v| clip(v, 30)).unwrap_or_default();
    Some(Target { pkg, apk, variant })
}

fn newest(sessions: &Value) -> Vec<&Value> {
    let mut list: Vec<&Value> = sessions.as_array().map(|a| a.iter().filter(|s| field(s, "id").is_some_and(valid_session)).collect()).unwrap_or_default();
    list.sort_by_key(|s| std::cmp::Reverse(at_of(s)));
    list
}

pub fn apps_of(sessions: &Value) -> Vec<Value> {
    let mut seen = HashSet::new();
    let mut out = Vec::new();
    for s in newest(sessions) {
        let Some(t) = target(s) else { continue };
        if !seen.insert(t.pkg.clone()) {
            continue;
        }
        let size = s.get("apk").and_then(|a| a.get("size")).and_then(Value::as_u64);
        let name = field(s, "configName").map(|n| clip(n, MAX_NAME)).unwrap_or_default();
        let mut row = Map::new();
        row.insert("session".into(), json!(field(s, "id")));
        row.insert("pkg".into(), json!(t.pkg));
        row.insert("name".into(), json!(name));
        row.insert("variant".into(), json!(t.variant));
        row.insert("install".into(), json!(t.apk.is_some()));
        row.insert("at".into(), json!(at_of(s)));
        row.insert("cwd".into(), json!(field(s, "cwd").unwrap_or("")));
        if let (Some(size), true) = (size, t.apk.is_some()) {
            row.insert("size".into(), json!(size));
        }
        out.push(Value::Object(row));
        if out.len() >= MAX_APPS {
            break;
        }
    }
    out
}

pub fn target_of(sessions: &Value, session: &str) -> Option<Target> {
    newest(sessions).into_iter().find(|s| field(s, "id") == Some(session)).and_then(target)
}

pub fn key_of(title: &str, detail: &str) -> String {
    crate::remote::scope::key_of(title, detail)
}

pub fn install_needs(locale: &str, t: &Target, device: &str) -> Value {
    let vi = locale != "en";
    let app = if t.variant.is_empty() { t.pkg.clone() } else { format!("{} ({})", t.pkg, t.variant) };
    let (title, ok, cancel) = if vi { ("Cài bản mới nhất?", "Cài", "Huỷ") } else { ("Install the latest build?", "Install", "Cancel") };
    let detail = if vi { format!("{app}\nlên {device}. Dữ liệu trong app được giữ.") } else { format!("{app}\non {device}. Data in the app is kept.") };
    let key = key_of(title, &detail);
    json!({ "title": title, "detail": detail, "ok": ok, "cancel": cancel, "key": key })
}

pub fn slim(raw: &Value) -> Value {
    if raw.get("ok") == Some(&Value::Bool(true)) {
        return json!({ "ok": true });
    }
    let code = raw.get("error").and_then(Value::as_str).filter(|c| c.len() <= MAX_CODE && c.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')).unwrap_or("failed");
    json!({ "ok": false, "error": code })
}

pub fn refusal(code: &str) -> Value {
    json!({ "raw": { "ok": false, "error": code } })
}

pub fn log_of(action: &str, cmd: &Value, reply: &Value) -> Option<(&'static str, &'static str)> {
    let why = match action {
        "qa.shot" => SHOT_WHY,
        "qa.act" => Action::parse(cmd.get("action").and_then(Value::as_str)?)?.why(),
        _ => return None,
    };
    if reply.get("needsConfirm").is_some() || reply.get("cancelled") == Some(&Value::Bool(true)) {
        return None;
    }
    let ok = reply.get("ok") == Some(&Value::Bool(true)) && reply.get("data").and_then(|d| d.get("ok")) != Some(&Value::Bool(false));
    Some((if ok { "ok" } else { "fail" }, why))
}
