use crate::args::{self, FromArgs};
use crate::error::UiError;
use crate::hostmap::{from_desk, typed};
use crate::legacy::{Legacy, LegacyShape};
use core_desk::claude::{check_dir, proc, DirArg, Sys};
use core_desk::claude_hooks::HooksService;
use core_desk::{Ctx, Desk, DeskEnv};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::sync::Arc;

pub const MODULE: &str = "claudeHooks";
pub const CHANNELS: &[&str] = &["ccm:hooks-list", "ccm:hooks-toggle", "ccm:hooks-test"];

#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum HookSource {
    User,
    Project,
    Local,
    Plugin,
}

#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum HookFileState {
    Ok,
    None,
    Unreadable,
}

#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum HookError {
    Invalid,
    Unavailable,
    NotFound,
    ReadOnly,
    Orrery,
    Unreadable,
    Changed,
    Cancelled,
    Denied,
    Busy,
    Failed,
    NotTestable,
    Spawn,
}

#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HookRow {
    pub id: String,
    pub event: String,
    pub matcher: Option<String>,
    pub r#type: String,
    pub text: String,
    #[cfg_attr(test, ts(type = "number | null"))]
    pub timeout: Option<serde_json::Number>,
    pub r#async: bool,
    pub source: HookSource,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(test, ts(optional))]
    pub plugin: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(test, ts(optional))]
    pub plugin_enabled: Option<bool>,
    pub orrery: bool,
    pub enabled: bool,
    pub toggleable: bool,
    pub testable: bool,
}

#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HookFile {
    pub source: HookSource,
    pub state: HookFileState,
}

#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HookFailure {
    pub ok: bool,
    pub error: HookError,
}

impl HookFailure {
    pub fn new(error: HookError) -> Self {
        HookFailure { ok: false, error }
    }
}

#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HooksListed {
    pub ok: bool,
    pub dir: Option<String>,
    pub rows: Vec<HookRow>,
    pub files: Vec<HookFile>,
    pub disable_all: bool,
}

#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum HooksListResp {
    Failed(HookFailure),
    Listed(HooksListed),
}

#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum HookToggleResp {
    Failed(HookFailure),
    Done { ok: bool },
}

#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HookRan {
    pub ok: bool,
    #[cfg_attr(test, ts(type = "number | null"))]
    pub code: Option<i64>,
    pub timed_out: bool,
    #[cfg_attr(test, ts(type = "number"))]
    pub ms: u64,
    pub stdout: String,
    pub stderr: String,
    pub truncated: bool,
}

#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum HookTestResp {
    Failed(HookFailure),
    Ran(HookRan),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ScopeDir {
    Unset,
    Path(String),
    Invalid,
}

impl ScopeDir {
    pub fn from_value(v: &Value) -> Self {
        match v {
            Value::Null => ScopeDir::Unset,
            Value::String(s) if s.is_empty() => ScopeDir::Unset,
            Value::String(s) => ScopeDir::Path(s.clone()),
            _ => ScopeDir::Invalid,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HooksListReq {
    pub dir: ScopeDir,
}

impl FromArgs for HooksListReq {
    fn from_args(a: &[Value]) -> Result<Self, UiError> {
        Ok(HooksListReq { dir: ScopeDir::from_value(args::nth(a, 0)) })
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HookToggleReq {
    pub dir: ScopeDir,
    pub id: Option<String>,
    pub on: Option<bool>,
}

impl FromArgs for HookToggleReq {
    fn from_args(a: &[Value]) -> Result<Self, UiError> {
        let r = args::nth(a, 0);
        Ok(HookToggleReq {
            dir: ScopeDir::from_value(r.get("dir").unwrap_or(&Value::Null)),
            id: r.get("id").and_then(Value::as_str).map(str::to_owned),
            on: r.get("on").and_then(Value::as_bool),
        })
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HookTestReq {
    pub dir: ScopeDir,
    pub id: Option<String>,
}

impl FromArgs for HookTestReq {
    fn from_args(a: &[Value]) -> Result<Self, UiError> {
        let r = args::nth(a, 0);
        Ok(HookTestReq { dir: ScopeDir::from_value(r.get("dir").unwrap_or(&Value::Null)), id: r.get("id").and_then(Value::as_str).map(str::to_owned) })
    }
}

pub struct ClaudeHooksService {
    inner: HooksService,
}

fn failure(e: HookError) -> Value {
    serde_json::to_value(HookFailure::new(e)).unwrap_or(Value::Null)
}

impl ClaudeHooksService {
    pub fn new(inner: HooksService) -> Self {
        ClaudeHooksService { inner }
    }

    fn scoped(&self, dir: &ScopeDir, f: impl FnOnce(Option<&str>) -> Result<Value, UiError>) -> Result<Value, UiError> {
        match dir {
            ScopeDir::Unset => f(None),
            ScopeDir::Invalid => Ok(failure(HookError::Invalid)),
            ScopeDir::Path(p) => match check_dir(&Value::String(p.clone())) {
                DirArg::Bad => Ok(failure(HookError::Invalid)),
                DirArg::None => f(None),
                DirArg::Dir(d) => f(Some(&d)),
            },
        }
    }

    pub fn list(&self, req: HooksListReq) -> Result<HooksListResp, UiError> {
        let v = self.scoped(&req.dir, |d| Ok(self.inner.list(d)))?;
        typed(v, "hooks-list")
    }

    pub fn toggle(&self, ctx: &Ctx, req: HookToggleReq) -> Result<HookToggleResp, UiError> {
        let id = req.id.map_or(Value::Null, Value::String);
        let on = req.on.map_or(Value::Null, Value::Bool);
        let v = self.scoped(&req.dir, |d| self.inner.toggle(ctx, &id, d, &on).map_err(from_desk))?;
        typed(v, "hooks-toggle")
    }

    pub fn test(&self, ctx: &Ctx, req: HookTestReq) -> Result<HookTestResp, UiError> {
        let id = req.id.map_or(Value::Null, Value::String);
        let v = self.scoped(&req.dir, |d| self.inner.test(ctx, &id, d).map_err(from_desk))?;
        typed(v, "hooks-test")
    }
}

pub fn register_legacy(l: &mut Legacy, svc: Arc<ClaudeHooksService>) {
    let s = svc.clone();
    l.on("ccm:hooks-list", LegacyShape::Plain, move |_, req: HooksListReq| s.list(req));
    let s = svc.clone();
    l.on("ccm:hooks-toggle", LegacyShape::Plain, move |ctx, req: HookToggleReq| s.toggle(ctx, req));
    l.on("ccm:hooks-test", LegacyShape::Plain, move |ctx, req: HookTestReq| svc.test(ctx, req));
}

pub fn register(desk: &mut Desk, env: &DeskEnv) {
    let svc = Arc::new(ClaudeHooksService::new(HooksService::new(Sys::from_env(), env.data_dir.clone(), proc::env_vars())));
    register_legacy(&mut Legacy::new(desk, MODULE), svc);
}
