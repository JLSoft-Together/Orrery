use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::collections::BTreeMap;

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct EnvIssue {
    pub code: String,
    pub detail: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct RunSession {
    pub id: String,
    pub config_id: String,
    pub config_name: String,
    #[serde(rename = "type")]
    pub run_type: String,
    pub cwd: String,
    pub device_id: Option<String>,
    pub device_name: Option<String>,
    pub mode: Option<String>,
    pub state: String,
    pub started_at: f64,
    pub ended_at: Option<f64>,
    pub app_id: Option<String>,
    pub vm_service_uri: Option<String>,
    pub devtools_uri: Option<String>,
    pub failure: Option<EnvIssue>,
    pub progress: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct RunLogLine {
    pub stream: String,
    pub text: String,
    pub level: Option<String>,
    pub tag: Option<String>,
    pub at: f64,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct BuildError {
    pub file: String,
    pub line: u32,
    pub col: u32,
    pub message: String,
    pub severity: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct RunDevice {
    pub id: String,
    pub name: String,
    pub platform: String,
    pub emulator: bool,
    pub state: String,
    pub source: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct RunConfig {
    pub id: String,
    pub name: String,
    #[serde(rename = "type")]
    pub config_type: String,
    pub cwd: String,
    pub shared: bool,
    pub env: BTreeMap<String, String>,
    pub before_launch: Vec<String>,
    pub entrypoint: String,
    pub device: String,
    pub mode: String,
    pub flavor: String,
    pub args: String,
    pub attach_args: String,
    pub module: String,
    pub variant: String,
    pub command: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct AndroidModule {
    pub path: String,
    pub dir: String,
    #[serde(rename = "type")]
    pub module_type: String,
    pub manifest: Option<String>,
    pub launcher: bool,
    pub guessed: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct RunProject {
    pub kind: String,
    pub dir: String,
    pub name: String,
    #[serde(rename = "type")]
    pub project_type: String,
    pub entrypoints: Vec<String>,
    pub platforms: Vec<String>,
    pub flavors: Vec<String>,
    pub needs_pub_get: bool,
    pub fvm: Option<String>,
    pub example: Option<String>,
    pub framework: String,
    pub status: String,
    pub modules: Vec<AndroidModule>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct RunDetectResult {
    pub root: String,
    pub projects: Vec<RunProject>,
    pub at: f64,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct RunHistoryEntry {
    pub id: String,
    pub project: String,
    pub target: String,
    pub config: String,
    pub device: Option<String>,
    pub start: f64,
    pub end: Option<f64>,
    pub exit_code: Option<i32>,
    pub lines: f64,
    pub bytes: f64,
    pub pinned: bool,
    pub truncated: bool,
    pub interrupted: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub enum RunEvent {
    Session(Box<RunSession>),
    Log { session_id: String, lines: Vec<RunLogLine> },
    Error { session_id: String, error: BuildError },
    Devices(Vec<RunDevice>),
    Projects(RunDetectResult),
    Configs { root: String, configs: Vec<RunConfig> },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RunState {
    BeforeLaunch,
    Building,
    Installing,
    Launching,
    Starting,
    Running,
    Reloading,
    Stopping,
    Stopped,
    Failed,
    Cancelled,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RunPhase {
    Idle,
    Building,
    Installing,
    Running,
    Stopped,
    Failed,
}

impl RunState {
    pub fn parse(s: &str) -> Option<RunState> {
        Some(match s {
            "before-launch" => RunState::BeforeLaunch,
            "building" => RunState::Building,
            "installing" => RunState::Installing,
            "launching" => RunState::Launching,
            "starting" => RunState::Starting,
            "running" => RunState::Running,
            "reloading" => RunState::Reloading,
            "stopping" => RunState::Stopping,
            "stopped" => RunState::Stopped,
            "failed" => RunState::Failed,
            "cancelled" => RunState::Cancelled,
            _ => return None,
        })
    }

    pub fn is_live(self) -> bool {
        !matches!(self, RunState::Stopped | RunState::Failed | RunState::Cancelled)
    }

    pub fn is_building(self) -> bool {
        matches!(self, RunState::BeforeLaunch | RunState::Building | RunState::Installing | RunState::Launching | RunState::Starting)
    }

    pub fn phase(self) -> RunPhase {
        match self {
            RunState::BeforeLaunch | RunState::Building | RunState::Starting => RunPhase::Building,
            RunState::Installing | RunState::Launching => RunPhase::Installing,
            RunState::Running | RunState::Reloading => RunPhase::Running,
            RunState::Stopping | RunState::Stopped | RunState::Cancelled => RunPhase::Stopped,
            RunState::Failed => RunPhase::Failed,
        }
    }
}

pub fn run_step(run_type: &str, state: RunState) -> Option<(u8, u8)> {
    if run_type != "android" {
        return None;
    }
    match state {
        RunState::Building => Some((1, 3)),
        RunState::Installing => Some((2, 3)),
        RunState::Launching => Some((3, 3)),
        _ => None,
    }
}

fn parse<T: Default + for<'de> Deserialize<'de>>(v: &Value) -> T {
    serde_json::from_value(v.clone()).unwrap_or_default()
}

fn list<T: Default + for<'de> Deserialize<'de>>(v: Option<&Value>) -> Vec<T> {
    v.and_then(Value::as_array).map(|a| a.iter().filter(|x| x.is_object()).map(parse).collect()).unwrap_or_default()
}

fn text(v: &Value, k: &str) -> String {
    v.get(k).and_then(Value::as_str).unwrap_or("").to_owned()
}

pub fn parse_run_event(v: &Value) -> Option<RunEvent> {
    Some(match v.get("type")?.as_str()? {
        "session" => RunEvent::Session(Box::new(parse(v.get("session")?))),
        "log" => RunEvent::Log { session_id: text(v, "sessionId"), lines: list(v.get("lines")) },
        "error" => RunEvent::Error { session_id: text(v, "sessionId"), error: parse(v.get("error")?) },
        "devices" => RunEvent::Devices(list(v.get("devices"))),
        "projects" => RunEvent::Projects(parse(v.get("result")?)),
        "configs" => RunEvent::Configs { root: text(v, "root"), configs: list(v.get("configs")) },
        _ => return None,
    })
}

pub fn parse_run_detect(v: &Value) -> Option<RunDetectResult> {
    v.is_object().then(|| parse(v))
}

pub fn parse_run_configs(v: &Value) -> Vec<RunConfig> {
    list(Some(v))
}

pub fn parse_run_devices(v: &Value) -> Vec<RunDevice> {
    list(Some(v))
}

pub fn parse_run_history_list(v: &Value) -> Vec<RunHistoryEntry> {
    list(Some(v))
}

pub fn parse_run_result(v: &Value) -> Result<Option<String>, EnvIssue> {
    if v.get("ok") == Some(&Value::Bool(true)) {
        return Ok(v.get("sessionId").and_then(Value::as_str).map(str::to_owned));
    }
    Err(v.get("error").map(parse).unwrap_or_else(|| EnvIssue { code: "failed".into(), detail: None }))
}

pub fn run_start_args(root: &str, config_id: &str, device_id: Option<&str>) -> Value {
    json!([{ "root": root, "configId": config_id, "deviceId": device_id }])
}

pub fn run_stop_args(session_id: &str) -> Value {
    json!([session_id])
}

pub fn run_reload_args(session_id: &str, full: bool) -> Value {
    json!([session_id, full])
}

pub fn run_root_args(root: &str) -> Value {
    json!([root])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_events_by_type_and_ignores_unknown() {
        let s = parse_run_event(&json!({ "type": "session", "session": { "id": "s1", "configId": "c", "type": "android", "state": "building", "startedAt": 5, "failure": { "code": "x" }, "future": 1 } })).unwrap();
        let RunEvent::Session(s) = s else { panic!() };
        assert_eq!((s.id.as_str(), s.run_type.as_str(), s.started_at, s.failure.unwrap().code.as_str()), ("s1", "android", 5.0, "x"));
        let l = parse_run_event(&json!({ "type": "log", "sessionId": "s1", "lines": [{ "stream": "logcat", "text": "hi", "level": "E", "tag": "T", "at": 1 }, 3] })).unwrap();
        let RunEvent::Log { lines, .. } = l else { panic!() };
        assert_eq!((lines.len(), lines[0].tag.as_deref()), (1, Some("T")));
        assert!(matches!(parse_run_event(&json!({ "type": "devices", "devices": [{ "id": "d", "emulator": true }] })), Some(RunEvent::Devices(d)) if d[0].emulator));
        assert!(
            matches!(parse_run_event(&json!({ "type": "configs", "root": "/r", "configs": [{ "id": "c", "type": "flutter", "beforeLaunch": ["a"] }] })), Some(RunEvent::Configs { configs, .. }) if configs[0].before_launch == ["a"])
        );
        assert!(
            matches!(parse_run_event(&json!({ "type": "error", "sessionId": "s", "error": { "file": "a.kt", "line": 3, "col": 4, "message": "m", "severity": "error" } })), Some(RunEvent::Error { error, .. }) if error.line == 3)
        );
        assert!(parse_run_event(&json!({ "type": "nope" })).is_none());
        assert!(parse_run_event(&json!(null)).is_none());
        assert!(parse_run_event(&json!({ "type": "session" })).is_none());
    }

    #[test]
    fn parses_detect_configs_devices_history() {
        let d = parse_run_detect(&json!({ "root": "/r", "at": 9, "projects": [{ "kind": "android", "dir": "/r", "name": "app", "framework": "native", "status": "runnable", "modules": [{ "path": ":app", "type": "application", "manifest": null, "launcher": true }] }, { "kind": "flutter", "dir": "/f", "needsPubGet": true, "fvm": null, "platforms": ["android"] }] })).unwrap();
        assert_eq!((d.projects.len(), d.projects[0].modules[0].launcher, d.projects[1].needs_pub_get), (2, true, true));
        assert!(parse_run_detect(&json!(null)).is_none());
        assert_eq!(parse_run_configs(&json!([{ "id": "a", "type": "custom", "command": "make", "env": { "K": "V" } }]))[0].env["K"], "V");
        assert!(parse_run_configs(&json!("junk")).is_empty());
        assert_eq!(parse_run_devices(&json!([{ "id": "R5", "state": "ready", "source": "adb" }]))[0].source, "adb");
        let h = parse_run_history_list(&json!([{ "id": "h", "start": 1, "end": null, "exitCode": 1, "pinned": true, "interrupted": true }]));
        assert_eq!((h[0].exit_code, h[0].pinned, h[0].interrupted, h[0].end), (Some(1), true, true, None));
    }

    #[test]
    fn parses_run_result() {
        assert_eq!(parse_run_result(&json!({ "ok": true, "sessionId": "s" })), Ok(Some("s".into())));
        assert_eq!(parse_run_result(&json!({ "ok": true })), Ok(None));
        assert_eq!(parse_run_result(&json!({ "ok": false, "error": { "code": "busy", "detail": "d" } })), Err(EnvIssue { code: "busy".into(), detail: Some("d".into()) }));
        assert_eq!(parse_run_result(&json!(null)).unwrap_err().code, "failed");
    }

    #[test]
    fn maps_states_to_phases_and_steps() {
        let st = |s| RunState::parse(s).unwrap();
        assert_eq!(st("before-launch").phase(), RunPhase::Building);
        assert_eq!(st("launching").phase(), RunPhase::Installing);
        assert_eq!(st("reloading").phase(), RunPhase::Running);
        assert_eq!(st("cancelled").phase(), RunPhase::Stopped);
        assert_eq!(st("failed").phase(), RunPhase::Failed);
        assert!(st("stopping").is_live() && !st("stopped").is_live() && st("starting").is_building() && !st("running").is_building());
        assert!(RunState::parse("zzz").is_none());
        assert_eq!(run_step("android", RunState::Installing), Some((2, 3)));
        assert_eq!(run_step("flutter", RunState::Building), None);
        assert_eq!(run_step("android", RunState::Running), None);
    }

    #[test]
    fn builds_args() {
        assert_eq!(run_start_args("/r", "c1", Some("emulator-5554")), json!([{ "root": "/r", "configId": "c1", "deviceId": "emulator-5554" }]));
        assert_eq!(run_start_args("/r", "c1", None), json!([{ "root": "/r", "configId": "c1", "deviceId": null }]));
        assert_eq!(run_stop_args("s"), json!(["s"]));
        assert_eq!(run_reload_args("s", true), json!(["s", true]));
        assert_eq!(run_root_args("/r"), json!(["/r"]));
    }
}
