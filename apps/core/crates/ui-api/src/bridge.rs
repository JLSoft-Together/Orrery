use crate::args::{self, FromArgs};
use crate::error::UiError;
use crate::hostmap::{from_desk, typed};
use crate::legacy::{Legacy, LegacyShape};
use core_desk::bridge::settings::{self, read_settings};
use core_desk::claude::Sys;
use core_desk::{Ctx, Desk, DeskEnv};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::path::PathBuf;
use std::sync::Arc;

pub const STATUSLINE_MODULE: &str = "statusline";
pub const HOOKS_MODULE: &str = "hooks";
pub const CHANNELS: &[&str] = &["ccm:statusline-state", "ccm:statusline-enable", "ccm:hooks-state", "ccm:hooks-set"];

#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum LineState {
    None,
    Ours,
    Other,
    Unreadable,
}

#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum HooksState {
    None,
    Ours,
    Partial,
    Unreadable,
}

#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum WriteResult {
    Ok,
    Ours,
    Failed,
    Cancelled,
    Unreadable,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HooksSetReq {
    pub on: Option<bool>,
}

impl FromArgs for HooksSetReq {
    fn from_args(a: &[Value]) -> Result<Self, UiError> {
        Ok(HooksSetReq { on: args::nth(a, 0).as_bool() })
    }
}

pub struct BridgeService {
    file: fn() -> PathBuf,
}

impl BridgeService {
    pub fn new() -> Self {
        BridgeService { file: || Sys::from_env().settings_file() }
    }

    pub fn with_file(file: fn() -> PathBuf) -> Self {
        BridgeService { file }
    }

    pub fn statusline_state(&self) -> Result<LineState, UiError> {
        typed(json!(settings::status_state(&read_settings(&(self.file)())).0), "statusline-state")
    }

    pub fn statusline_enable(&self, ctx: &Ctx) -> Result<WriteResult, UiError> {
        let v = core_desk::bridge::statusline_enable(ctx, &(self.file)()).map_err(from_desk)?;
        typed(v, "statusline-enable")
    }

    pub fn hooks_state(&self) -> Result<HooksState, UiError> {
        typed(json!(settings::hooks_state(&read_settings(&(self.file)()))), "hooks-state")
    }

    pub fn hooks_set(&self, ctx: &Ctx, req: HooksSetReq) -> Result<WriteResult, UiError> {
        let on = req.on.map_or(Value::Null, Value::Bool);
        let v = core_desk::bridge::hooks_set(ctx, &(self.file)(), &on).map_err(from_desk)?;
        typed(v, "hooks-set")
    }
}

impl Default for BridgeService {
    fn default() -> Self {
        Self::new()
    }
}

pub fn register_legacy(desk: &mut Desk, svc: Arc<BridgeService>) {
    let s = svc.clone();
    let mut l = Legacy::new(desk, STATUSLINE_MODULE);
    l.on("ccm:statusline-state", LegacyShape::Plain, move |_, _: ()| s.statusline_state());
    let s = svc.clone();
    l.on("ccm:statusline-enable", LegacyShape::Plain, move |ctx, _: ()| s.statusline_enable(ctx));
    let mut l = Legacy::new(desk, HOOKS_MODULE);
    let s = svc.clone();
    l.on("ccm:hooks-state", LegacyShape::Plain, move |_, _: ()| s.hooks_state());
    l.on("ccm:hooks-set", LegacyShape::Plain, move |ctx, req: HooksSetReq| svc.hooks_set(ctx, req));
}

pub fn register(desk: &mut Desk, _env: &DeskEnv) {
    register_legacy(desk, Arc::new(BridgeService::new()));
}
