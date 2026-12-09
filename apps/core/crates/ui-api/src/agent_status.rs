use crate::args::{self, FromArgs};
use crate::error::UiError;
use crate::hostmap::typed;
use crate::legacy::{Legacy, LegacyShape};
use core_desk::agent_status::cli_version;
use core_desk::agent_status::watch::{AgentStatusWatch, Timing};
use core_desk::{js, Desk, DeskEnv};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::sync::Arc;

pub const MODULE: &str = "agentStatus";
pub const CHANNELS: &[&str] = &["ccm:agent-status-watch", "ccm:cli-versions"];
const KEY_MAX: usize = 128;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AgentStatusWatchReq {
    pub key: Option<String>,
    pub dir: Option<String>,
}

impl FromArgs for AgentStatusWatchReq {
    fn from_args(a: &[Value]) -> Result<Self, UiError> {
        let text = |i: usize| args::nth(a, i).as_str().map(str::to_owned);
        Ok(AgentStatusWatchReq { key: text(0), dir: text(1) })
    }
}

#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CliVersions {
    pub claude: Option<String>,
    pub codex: Option<String>,
}

pub struct AgentStatusService {
    watch: AgentStatusWatch,
}

impl AgentStatusService {
    pub fn new(watch: AgentStatusWatch) -> Self {
        AgentStatusService { watch }
    }

    pub fn watch(&self, req: AgentStatusWatchReq) -> Result<bool, UiError> {
        let Some(key) = req.key.as_deref().filter(|k| !k.is_empty() && js::len(k) <= KEY_MAX) else { return Ok(false) };
        self.watch.set(key, req.dir);
        Ok(true)
    }

    pub fn cli_versions(&self) -> Result<CliVersions, UiError> {
        typed(cli_version::probe_system(), "cli-versions")
    }
}

pub fn register_legacy(l: &mut Legacy, svc: Arc<AgentStatusService>) {
    let s = svc.clone();
    l.on("ccm:agent-status-watch", LegacyShape::Plain, move |_, req: AgentStatusWatchReq| s.watch(req));
    l.on("ccm:cli-versions", LegacyShape::Plain, move |_, _: ()| svc.cli_versions());
}

pub fn register(desk: &mut Desk, _env: &DeskEnv) {
    let svc = Arc::new(AgentStatusService::new(AgentStatusWatch::new(desk.emitter(), Timing::default())));
    register_legacy(&mut Legacy::new(desk, MODULE), svc);
}
