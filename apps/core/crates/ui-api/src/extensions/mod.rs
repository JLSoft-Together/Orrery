mod types;

use crate::git::fwd::bind;
use crate::wire::StrArg;
use crate::{lenient_req, pos_req};
use core_desk::{Desk, DeskEnv};

pub use types::*;

pub const MODULE: &str = "extensions";
pub const CHANNELS: &[&str] = &[
    "ccm:ext-status",
    "ccm:ext-mcp",
    "ccm:ext-install",
    "ccm:ext-remove",
    "ccm:ext-source",
    "ccm:ext-project",
    "ccm:ext-project-toggle",
    "ccm:ext-session-usage",
    "ccm:ext-login",
];

lenient_req!(ExtInstallReq(ExtInstallRequest));
lenient_req!(ExtRemoveReq(ExtRemoveRequest));
lenient_req!(ExtSourceReq(ExtSourceRequest));
lenient_req!(ExtProjectToggleReq(ExtProjectToggleRequest));
pos_req!(ExtStatusReq { 0 dir: v });
pos_req!(ExtMcpReq { 0 dir: v, 1 fresh: b });
pos_req!(ExtProjectReq { 0 dir: v, 1 refresh: b });
pos_req!(ExtLoginReq { 0 name: v, 1 dir: v });

pub fn channels() -> Vec<&'static str> {
    CHANNELS.to_vec()
}

pub fn register(desk: &mut Desk, _env: &DeskEnv) {
    bind::<ExtStatusReq, Option<ExtStatus>>(desk, MODULE, "ccm:ext-status");
    bind::<ExtMcpReq, Option<ExtMcpList>>(desk, MODULE, "ccm:ext-mcp");
    bind::<ExtInstallReq, ExtResult>(desk, MODULE, "ccm:ext-install");
    bind::<ExtRemoveReq, ExtResult>(desk, MODULE, "ccm:ext-remove");
    bind::<ExtSourceReq, ExtSourceOutcome>(desk, MODULE, "ccm:ext-source");
    bind::<ExtProjectReq, ExtProjectOutcome>(desk, MODULE, "ccm:ext-project");
    bind::<ExtProjectToggleReq, ExtResult>(desk, MODULE, "ccm:ext-project-toggle");
    bind::<StrArg, ExtUsageOutcome>(desk, MODULE, "ccm:ext-session-usage");
    bind::<ExtLoginReq, ExtResult>(desk, MODULE, "ccm:ext-login");
}
