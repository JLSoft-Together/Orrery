mod types;

use crate::git::fwd::bind;
use crate::obj_req;
use crate::release::ReleaseOutcome;
use core_desk::{Desk, DeskEnv};

pub use types::*;

pub const MODULE: &str = "releaseBoard";
pub const CHANNELS: &[&str] = &["ccm:release-board", "ccm:release-bump-plan", "ccm:release-bump-apply"];

obj_req!(ReleaseBoardReq { root => "root": v });
obj_req!(ReleaseBumpReq { root => "root": v, app => "app": v });
obj_req!(ReleaseBumpApplyReq { root => "root": v, app => "app": v, from => "from": v });

pub fn channels() -> Vec<&'static str> {
    CHANNELS.to_vec()
}

pub fn register(desk: &mut Desk, _env: &DeskEnv) {
    bind::<ReleaseBoardReq, ReleaseOutcome<ReleaseBoard>>(desk, MODULE, "ccm:release-board");
    bind::<ReleaseBumpReq, ReleaseOutcome<ReleaseBump>>(desk, MODULE, "ccm:release-bump-plan");
    bind::<ReleaseBumpApplyReq, ReleaseOutcome<ReleaseBump>>(desk, MODULE, "ccm:release-bump-apply");
}
