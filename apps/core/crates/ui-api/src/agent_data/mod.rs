mod types;

use crate::git::fwd::{bind, NoArgs};
use crate::obj_req;
use crate::pos_req;
use core_desk::{Desk, DeskEnv};

pub use types::*;

pub const MODULE: &str = "agentData";
pub const RES_MODULE: &str = "resources";
pub const CHANNELS: &[&str] = &[
    "ccm:agentdata-state",
    "ccm:agentdata-scan",
    "ccm:agentdata-cancel",
    "ccm:agentdata-clean",
    "ccm:agentdata-strip",
    "ccm:agentdata-move",
    "ccm:agentdata-undo",
    "ccm:agentdata-delete-original",
    "ccm:agentdata-discard",
    "ccm:res-kill",
];

obj_req!(AgentDataCleanReq { agent => "agent": s, groups => "groups": v, older_days => "olderDays": f });
obj_req!(AgentDataStripReq { min_days => "minDays": f });
obj_req!(AgentDataAgentReq { agent => "agent": s });
pos_req!(ResKillReq { 0 targets: v });

pub fn channels() -> Vec<&'static str> {
    CHANNELS.to_vec()
}

pub fn register(desk: &mut Desk, _env: &DeskEnv) {
    bind::<NoArgs, AgentDataState>(desk, MODULE, "ccm:agentdata-state");
    bind::<NoArgs, Option<Vec<AgentDataRoot>>>(desk, MODULE, "ccm:agentdata-scan");
    bind::<NoArgs, bool>(desk, MODULE, "ccm:agentdata-cancel");
    bind::<AgentDataCleanReq, AgentDataOutcome>(desk, MODULE, "ccm:agentdata-clean");
    bind::<AgentDataStripReq, AgentDataOutcome>(desk, MODULE, "ccm:agentdata-strip");
    bind::<AgentDataAgentReq, AgentDataOutcome>(desk, MODULE, "ccm:agentdata-move");
    bind::<AgentDataAgentReq, AgentDataOutcome>(desk, MODULE, "ccm:agentdata-undo");
    bind::<AgentDataAgentReq, AgentDataOutcome>(desk, MODULE, "ccm:agentdata-delete-original");
    bind::<AgentDataAgentReq, AgentDataOutcome>(desk, MODULE, "ccm:agentdata-discard");
    bind::<ResKillReq, ResKillResult>(desk, RES_MODULE, "ccm:res-kill");
}
