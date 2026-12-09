mod types;

use crate::args::{self, FromArgs};
use crate::error::UiError;
use crate::git::fwd::{bind, NoArgs};
use crate::pos_req;
use crate::wire::ToArgs;
use core_desk::{Desk, DeskEnv};
use serde_json::Value;

pub use types::*;

pub const MODULE: &str = "deepseek";
pub const CHANNELS: &[&str] = &[
    "ccm:deepseek-status",
    "ccm:deepseek-install",
    "ccm:deepseek-cancel",
    "ccm:deepseek-login",
    "ccm:deepseek-logout",
    "ccm:deepseek-telemetry",
    "ccm:deepseek-sync",
    "ccm:deepseek-check-update",
    "ccm:deepseek-update",
];

pos_req!(DeepSeekStatusReq { 0 fresh: b });
pos_req!(DeepSeekTelemetryReq { 0 on: v });

#[derive(Clone, PartialEq, Default)]
pub struct DeepSeekLoginReq {
    pub key: Value,
}

impl std::fmt::Debug for DeepSeekLoginReq {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("DeepSeekLoginReq(..)")
    }
}

impl FromArgs for DeepSeekLoginReq {
    fn from_args(a: &[Value]) -> Result<Self, UiError> {
        Ok(DeepSeekLoginReq { key: args::nth(a, 0).clone() })
    }
}

impl ToArgs for DeepSeekLoginReq {
    fn to_args(&self) -> Vec<Value> {
        vec![self.key.clone()]
    }
}

pub fn channels() -> Vec<&'static str> {
    CHANNELS.to_vec()
}

pub fn register(desk: &mut Desk, _env: &DeskEnv) {
    bind::<DeepSeekStatusReq, DeepSeekStatus>(desk, MODULE, "ccm:deepseek-status");
    bind::<NoArgs, DeepSeekResult>(desk, MODULE, "ccm:deepseek-install");
    bind::<NoArgs, bool>(desk, MODULE, "ccm:deepseek-cancel");
    bind::<DeepSeekLoginReq, DeepSeekResult>(desk, MODULE, "ccm:deepseek-login");
    bind::<NoArgs, DeepSeekResult>(desk, MODULE, "ccm:deepseek-logout");
    bind::<DeepSeekTelemetryReq, DeepSeekResult>(desk, MODULE, "ccm:deepseek-telemetry");
    bind::<NoArgs, DeepSeekSyncResult>(desk, MODULE, "ccm:deepseek-sync");
    bind::<NoArgs, DeepSeekUpdateCheck>(desk, MODULE, "ccm:deepseek-check-update");
    bind::<NoArgs, DeepSeekResult>(desk, MODULE, "ccm:deepseek-update");
}
