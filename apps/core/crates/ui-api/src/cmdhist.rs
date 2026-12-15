use crate::args::{self, FromArgs};
use crate::error::UiError;
use crate::legacy::{Legacy, LegacyShape};
use core_desk::claude::is_absolute;
use core_desk::cmdhist::{file_for, History};
use core_desk::{util, Desk, DeskEnv};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

pub const MODULE: &str = "cmdhist";
pub const CHANNELS: &[&str] = &["ccm:cmdhist-list", "ccm:cmdhist-add", "ccm:cmdhist-remove"];
const MAX_PROJECT: usize = 4096;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CmdHistListReq {
    pub project: String,
}

impl FromArgs for CmdHistListReq {
    fn from_args(a: &[Value]) -> Result<Self, UiError> {
        Ok(CmdHistListReq { project: args::text(a, 0) })
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CmdHistAddReq {
    pub project: String,
    pub cmd: Option<String>,
    pub code: Option<i64>,
    pub ms: Option<u64>,
    pub at: Option<u64>,
}

impl FromArgs for CmdHistAddReq {
    fn from_args(a: &[Value]) -> Result<Self, UiError> {
        let entry = args::nth(a, 1);
        Ok(CmdHistAddReq {
            project: args::text(a, 0),
            cmd: entry.get("cmd").and_then(Value::as_str).map(str::to_owned),
            code: entry.get("code").and_then(Value::as_i64),
            ms: args::count(entry, "ms"),
            at: args::count(entry, "at"),
        })
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CmdHistRemoveReq {
    pub project: String,
    pub cmd: Option<String>,
    pub at: Option<u64>,
}

impl FromArgs for CmdHistRemoveReq {
    fn from_args(a: &[Value]) -> Result<Self, UiError> {
        let entry = args::nth(a, 1);
        Ok(CmdHistRemoveReq { project: args::text(a, 0), cmd: entry.get("cmd").and_then(Value::as_str).map(str::to_owned), at: args::count(entry, "at") })
    }
}

impl crate::wire::ToArgs for CmdHistRemoveReq {
    fn to_args(&self) -> Vec<Value> {
        let mut entry = serde_json::Map::new();
        crate::wire::put(&mut entry, "at", self.at);
        crate::wire::put(&mut entry, "cmd", self.cmd.clone());
        vec![Value::from(self.project.clone()), Value::Object(entry)]
    }
}

#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CmdHistEntry {
    pub cmd: String,
    #[cfg_attr(test, ts(type = "number"))]
    pub code: i64,
    #[cfg_attr(test, ts(type = "number"))]
    pub ms: u64,
    #[cfg_attr(test, ts(type = "number"))]
    pub at: u64,
}

pub struct CmdHistService {
    dir: PathBuf,
    lock: Mutex<()>,
}

fn project_ok(p: &str) -> bool {
    !p.is_empty() && p.len() <= MAX_PROJECT && is_absolute(p)
}

impl CmdHistService {
    pub fn new(dir: PathBuf) -> Self {
        CmdHistService { dir, lock: Mutex::new(()) }
    }

    pub fn list(&self, req: CmdHistListReq) -> Result<Vec<CmdHistEntry>, UiError> {
        if !project_ok(&req.project) {
            return Ok(Vec::new());
        }
        let _g = self.lock.lock().unwrap_or_else(|e| e.into_inner());
        let h = History::load(&file_for(&self.dir, &req.project));
        Ok(h.items.iter().rev().map(|e| CmdHistEntry { cmd: e.cmd.clone(), code: e.code, ms: e.ms, at: e.at }).collect())
    }

    pub fn add(&self, req: CmdHistAddReq) -> Result<bool, UiError> {
        let (Some(cmd), Some(code)) = (req.cmd.as_deref(), req.code) else { return Ok(false) };
        if !project_ok(&req.project) {
            return Ok(false);
        }
        let at = req.at.unwrap_or_else(|| util::now_ms() as u64);
        let _g = self.lock.lock().unwrap_or_else(|e| e.into_inner());
        let file = file_for(&self.dir, &req.project);
        let mut h = History::load(&file);
        if !h.add(cmd, code, req.ms.unwrap_or(0), at) {
            return Ok(false);
        }
        Ok(h.save(&file).is_ok())
    }

    pub fn remove(&self, req: CmdHistRemoveReq) -> Result<bool, UiError> {
        let (Some(at), Some(cmd)) = (req.at, req.cmd.as_deref()) else { return Ok(false) };
        if !project_ok(&req.project) {
            return Ok(false);
        }
        let _g = self.lock.lock().unwrap_or_else(|e| e.into_inner());
        let file = file_for(&self.dir, &req.project);
        let mut h = History::load(&file);
        if !h.remove(at, cmd) {
            return Ok(false);
        }
        Ok(h.save(&file).is_ok())
    }
}

pub fn register_legacy(l: &mut Legacy, svc: Arc<CmdHistService>) {
    let s = svc.clone();
    l.on("ccm:cmdhist-list", LegacyShape::Plain, move |_, req: CmdHistListReq| s.list(req));
    let a = svc.clone();
    l.on("ccm:cmdhist-add", LegacyShape::Plain, move |_, req: CmdHistAddReq| a.add(req));
    l.on("ccm:cmdhist-remove", LegacyShape::Plain, move |_, req: CmdHistRemoveReq| svc.remove(req));
}

pub fn register(desk: &mut Desk, env: &DeskEnv) {
    let svc = Arc::new(CmdHistService::new(env.data_dir.clone()));
    register_legacy(&mut Legacy::new(desk, MODULE), svc);
}
