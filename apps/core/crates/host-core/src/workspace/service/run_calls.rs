use std::sync::{Arc, Mutex};
use std::time::Duration;

use core_desk::mcp::parse_run::{is_mcp_log_cursor, run_phase, MCP_LOG_LINES_MAX, MCP_LOG_MATCH_MAX};
use regex::{Regex, RegexBuilder};
use serde_json::{json, Map, Value};

use super::io::{desk_within, ServiceIo};
use super::run::{is_live, state_of, RunCache};
use super::run_pick::{device_for, devices_for, selected_config, selected_device, selection, str_of, DevicePick, Selection, SELECTED_KEY};
use crate::sync::lock;

pub const RUN_REPLY: Duration = Duration::from_secs(4);
const SESSIONS_MAX: usize = 5;
const ERRORS_MAX: usize = 20;

fn error_line(l: &Value) -> bool {
    static RE: std::sync::OnceLock<Regex> = std::sync::OnceLock::new();
    let re = RE.get_or_init(|| RegexBuilder::new(r"\b(error|exception|fatal|failed|failure)\b").case_insensitive(true).build().expect("regex"));
    matches!(str_of(l, "level"), "E" | "F") || re.is_match(str_of(l, "text"))
}

pub fn compile_match(m: &str, ignore_case: bool) -> Option<Regex> {
    if m.is_empty() || m.encode_utf16().count() > MCP_LOG_MATCH_MAX {
        return None;
    }
    RegexBuilder::new(m).case_insensitive(ignore_case).build().ok()
}

fn js_num(v: Option<&Value>) -> String {
    match v {
        Some(Value::Number(n)) => match (n.as_i64(), n.as_f64()) {
            (Some(i), _) => i.to_string(),
            (None, Some(f)) if f.fract() == 0.0 && f.abs() < 1e15 => format!("{}", f as i64),
            (None, Some(f)) => f.to_string(),
            _ => String::new(),
        },
        Some(Value::String(s)) => s.clone(),
        _ => "undefined".to_owned(),
    }
}

pub struct RunCalls<'a> {
    pub io: &'a Arc<dyn ServiceIo>,
    pub cache: &'a Mutex<RunCache>,
    pub wait: Duration,
}

impl RunCalls<'_> {
    fn desk(&self, channel: &str, args: Value, root: Option<&str>) -> Option<Value> {
        self.io.desk(channel, args, root)
    }

    fn ensure(&self, root: &str, devices: bool) {
        if let Some(Value::Array(list)) = self.desk("ccm:run-sessions", json!([]), None) {
            lock(self.cache).adopt_listed(&list);
        }
        if !devices {
            return;
        }
        if let Some(Value::Array(list)) = self.desk("ccm:run-devices", json!([]), None) {
            lock(self.cache).set_devices(list);
        }
        if lock(self.cache).project(root).is_none() {
            if let Some(r) = self.desk("ccm:run-detect", json!([root]), Some(root)).filter(Value::is_object) {
                lock(self.cache).set_project(root, r);
            }
        }
    }

    fn configs(&self, root: &str) -> Vec<Value> {
        match self.desk("ccm:run-configs", json!([root]), Some(root)) {
            Some(Value::Array(a)) => a,
            _ => Vec::new(),
        }
    }

    fn selection(&self, root: &str) -> Selection {
        selection(self.io.pref(SELECTED_KEY).as_deref(), root)
    }

    fn devices(&self) -> Vec<Value> {
        lock(self.cache).devices().map(<[Value]>::to_vec).unwrap_or_default()
    }

    fn last_error(cache: &RunCache, s: &Value) -> Value {
        if let Some(f) = s.get("failure").filter(|f| f.is_object()) {
            let code = str_of(f, "code");
            let detail = str_of(f, "detail");
            return json!(if detail.is_empty() { code.to_owned() } else { format!("{code}: {detail}") });
        }
        let id = str_of(s, "id");
        if let Some(e) = cache.errors(id).iter().rev().find(|e| str_of(e, "severity") == "error") {
            return json!(format!("{}:{}:{} {}", str_of(e, "file"), js_num(e.get("line")), js_num(e.get("col")), str_of(e, "message")));
        }
        if state_of(s) != "failed" {
            return Value::Null;
        }
        cache.lines(id).iter().rev().find(|l| error_line(l)).map(|l| json!(str_of(l, "text"))).unwrap_or(Value::Null)
    }

    fn info(&self, s: Option<&Value>) -> Value {
        let Some(s) = s else { return Value::Null };
        let cache = lock(self.cache);
        let s = cache.session(str_of(s, "id")).unwrap_or(s);
        let f = |k: &str| s.get(k).cloned().unwrap_or(Value::Null);
        json!({
            "id": f("id"),
            "configId": f("configId"),
            "configName": f("configName"),
            "type": f("type"),
            "deviceId": f("deviceId"),
            "deviceName": f("deviceName"),
            "state": run_phase(state_of(s)),
            "rawState": f("state"),
            "startedAt": f("startedAt"),
            "endedAt": f("endedAt"),
            "appId": f("appId"),
            "lastError": Self::last_error(&cache, s),
        })
    }

    fn app_out(&self, action: &str, session: Option<&Value>, refused: Option<Value>) -> Value {
        let mut out = json!({ "ok": true, "tool": "run_app", "action": action });
        if let Some(r) = refused {
            out["refused"] = r;
        }
        out["session"] = self.info(session);
        out
    }

    fn fresh(&self, id: &str, fallback: Option<&Value>) -> Option<Value> {
        if let Some(Value::Array(list)) = self.desk("ccm:run-sessions", json!([]), None) {
            lock(self.cache).adopt_listed(&list);
        }
        lock(self.cache).session(id).cloned().or_else(|| fallback.cloned())
    }

    pub fn app(&self, args: &Value) -> Value {
        let root = str_of(args, "cwd").to_owned();
        let action = str_of(args, "action").to_owned();
        let asked_cfg = args.get("config").and_then(Value::as_str).filter(|s| !s.is_empty());
        let asked_dev = args.get("device").and_then(Value::as_str).filter(|s| !s.is_empty());
        self.ensure(&root, true);
        let configs = self.configs(&root);
        let sel = self.selection(&root);
        let cfg = match asked_cfg {
            Some(id) => configs.iter().find(|c| str_of(c, "id") == id),
            None => selected_config(&configs, &sel),
        };
        if asked_cfg.is_some() && cfg.is_none() {
            return self.app_out(&action, None, Some(json!({ "code": "config" })));
        }
        let pick = match cfg {
            Some(c) => {
                let devices = self.devices();
                let list = devices_for(&lock(self.cache), &devices, Some(c));
                device_for(&list, c, asked_dev, &sel)
            }
            None => DevicePick::None,
        };
        if pick == DevicePick::Refused {
            return self.app_out(&action, None, Some(json!({ "code": "device" })));
        }
        let pair = cfg.and_then(|c| lock(self.cache).session_of(&root, str_of(c, "id"), pick.id()));
        if action == "stop" || action == "reload" {
            let target = if asked_cfg.is_some() || asked_dev.is_some() { pair.clone() } else { lock(self.cache).focused(&root) };
            let live = match target.filter(|t| is_live(state_of(t))) {
                Some(t) => Some(t),
                None if asked_cfg.is_none() && asked_dev.is_none() => lock(self.cache).live_for(&root).into_iter().next(),
                None => None,
            };
            let Some(live) = live else { return self.app_out(&action, None, Some(json!({ "code": "no-session" }))) };
            if action == "reload" && state_of(&live) != "running" {
                return self.app_out(&action, Some(&live), Some(json!({ "code": "not-running" })));
            }
            let id = str_of(&live, "id").to_owned();
            let (channel, call) = if action == "stop" { ("ccm:run-stop", json!([id])) } else { ("ccm:run-reload", json!([id, args.get("full") == Some(&json!(true))])) };
            return match desk_within(self.io, self.wait, channel, call, None) {
                None => self.app_out(&action, self.fresh(&id, Some(&live)).as_ref(), Some(json!({ "code": "waiting" }))),
                Some(res) if res.as_ref().and_then(|r| r.get("ok")) == Some(&json!(true)) => self.app_out(&action, self.fresh(&id, Some(&live)).as_ref(), None),
                Some(res) => self.app_out(&action, Some(&live), Some(error_of(res.as_ref()))),
            };
        }
        let Some(cfg) = cfg else { return self.app_out(&action, None, Some(json!({ "code": "no-config" }))) };
        if action == "start" && pair.as_ref().is_some_and(|p| is_live(state_of(p))) {
            return self.app_out(&action, pair.as_ref(), Some(json!({ "code": "running" })));
        }
        let call = json!([{ "root": root, "configId": str_of(cfg, "id"), "deviceId": pick.id() }]);
        match desk_within(self.io, self.wait, "ccm:run-start", call, Some(root.clone())) {
            None => self.app_out(&action, pair.as_ref(), Some(json!({ "code": "waiting" }))),
            Some(res) if res.as_ref().and_then(|r| r.get("ok")) == Some(&json!(true)) => {
                let started = res.as_ref().and_then(|r| r.get("sessionId")).and_then(Value::as_str).and_then(|id| self.fresh(id, None));
                self.app_out(&action, started.as_ref(), None)
            }
            Some(res) => self.app_out(&action, pair.as_ref(), Some(error_of(res.as_ref()))),
        }
    }

    pub fn status(&self, args: &Value) -> Value {
        let root = str_of(args, "cwd").to_owned();
        self.ensure(&root, true);
        let configs = self.configs(&root);
        let sel = self.selection(&root);
        let selected = selected_config(&configs, &sel);
        let devices = self.devices();
        let device = selected.and_then(|c| selected_device(&devices_for(&lock(self.cache), &devices, Some(c)), &sel));
        let cfgs: Vec<Value> = configs
            .iter()
            .map(|c| {
                let mut o = json!({ "id": c.get("id"), "name": c.get("name"), "type": c.get("type"), "selected": selected.is_some_and(|s| str_of(s, "id") == str_of(c, "id")) });
                if str_of(c, "type") != "custom" && str_of(c, "device") != "selected" {
                    o["device"] = c.get("device").cloned().unwrap_or(Value::Null);
                }
                o
            })
            .collect();
        let devs: Vec<Value> = devices
            .iter()
            .map(|d| json!({ "serial": d.get("id"), "name": d.get("name"), "platform": d.get("platform"), "state": d.get("state"), "selected": device.as_ref().is_some_and(|x| str_of(x, "id") == str_of(d, "id")) }))
            .collect();
        let sessions = lock(self.cache).sessions_for(&root);
        let infos: Vec<Value> = sessions.iter().take(SESSIONS_MAX).map(|s| self.info(Some(s))).collect();
        let focused = lock(self.cache).focused(&root).map(|s| json!(str_of(&s, "id"))).unwrap_or(Value::Null);
        json!({ "ok": true, "tool": "run_status", "configs": cfgs, "devices": devs, "sessions": infos, "focused": focused })
    }

    pub fn log(&self, args: &Value) -> Value {
        let root = str_of(args, "cwd").to_owned();
        self.ensure(&root, false);
        let Some(s) = lock(self.cache).focused(&root) else {
            return json!({ "ok": true, "tool": "run_log", "session": null, "lines": [], "errors": [], "partial": false });
        };
        let max = MCP_LOG_LINES_MAX as f64;
        let n = args.get("lines").and_then(Value::as_f64).map(f64::floor).filter(|f| *f >= 1.0).unwrap_or(1.0).min(max) as usize;
        let ignore = args.get("ignoreCase") == Some(&json!(true));
        let errors_only = args.get("errorsOnly") == Some(&json!(true));
        let re = match args.get("match") {
            None | Some(Value::Null) => None,
            Some(m) => match compile_match(m.as_str().unwrap_or(""), ignore) {
                Some(r) => Some(r),
                None => return json!({ "ok": false, "error": "failed" }),
            },
        };
        let id = str_of(&s, "id").to_owned();
        let (all, seq, errs, partial) = {
            let c = lock(self.cache);
            (c.lines(&id), c.seq(&id), c.errors(&id).to_vec(), c.is_restored(&id))
        };
        let total = seq.total;
        let first = total.saturating_sub(all.len() as u64);
        let keep = |l: &Value| (!errors_only || error_line(l)) && re.as_ref().is_none_or(|r| r.is_match(str_of(l, "text")));
        let (lines, cursor, reset, truncated) = match args.get("since").filter(|v| !v.is_null()) {
            None => {
                let kept: Vec<&Value> = all.iter().filter(|l| keep(l)).collect();
                (kept[kept.len().saturating_sub(n)..].iter().map(|l| (*l).clone()).collect::<Vec<_>>(), total, false, false)
            }
            Some(since) => {
                let parts: Vec<&str> = if is_mcp_log_cursor(Some(since)) { since.as_str().unwrap_or("").split('.').collect() } else { Vec::new() };
                let from: Option<u64> = parts.get(2).and_then(|p| p.parse().ok());
                let ep: Option<u64> = parts.get(1).and_then(|p| p.parse().ok());
                let reset = parts.first().copied() != Some(id.as_str()) || ep != Some(seq.epoch) || from.is_none_or(|f| f > total);
                let truncated = !reset && from.is_some_and(|f| f < first);
                let start = if reset { first } else { from.unwrap_or(first).max(first) };
                let mut out = Vec::new();
                let mut next = total;
                for (i, l) in all.iter().enumerate().skip((start - first) as usize) {
                    if !keep(l) {
                        continue;
                    }
                    if out.len() == n {
                        next = first + i as u64;
                        break;
                    }
                    out.push(l.clone());
                }
                (out, next, reset, truncated)
            }
        };
        let errors: Vec<Value> = errs.iter().filter(|e| !errors_only || str_of(e, "severity") == "error").cloned().collect();
        let errors = errors[errors.len().saturating_sub(ERRORS_MAX)..].iter().map(|e| json!({ "file": e.get("file"), "line": e.get("line"), "col": e.get("col"), "message": e.get("message"), "severity": e.get("severity") })).collect::<Vec<_>>();
        let mut out = Map::new();
        out.insert("ok".into(), json!(true));
        out.insert("tool".into(), json!("run_log"));
        out.insert("session".into(), self.info(Some(&s)));
        out.insert("lines".into(), Value::Array(lines.iter().map(line_out).collect()));
        out.insert("errors".into(), Value::Array(errors));
        out.insert("partial".into(), json!(partial));
        out.insert("cursor".into(), json!(format!("{id}.{}.{cursor}", seq.epoch)));
        if reset {
            out.insert("reset".into(), json!(true));
        }
        if truncated {
            out.insert("truncated".into(), json!(true));
        }
        Value::Object(out)
    }
}

fn line_out(l: &Value) -> Value {
    let mut o = json!({ "stream": l.get("stream") });
    if let Some(level) = l.get("level").filter(|v| v.as_str().is_some_and(|s| !s.is_empty())) {
        o["level"] = level.clone();
    }
    o["text"] = l.get("text").cloned().unwrap_or(Value::Null);
    o
}

fn error_of(res: Option<&Value>) -> Value {
    res.and_then(|r| r.get("error")).filter(|e| e.is_object()).cloned().unwrap_or_else(|| json!({ "code": "failed" }))
}
