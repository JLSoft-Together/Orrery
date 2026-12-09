mod types;

use crate::git::fwd::bind;
use crate::obj_req;
use crate::wire::StrArg;
use core_desk::{Desk, DeskEnv};

pub use types::*;

pub const MODULE: &str = "releaseCheck";
pub const CHANNELS: &[&str] = &["ccm:release-check", "ccm:release-mark", "ccm:release-verify", "ccm:release-remember"];

obj_req!(ReleaseAppReq { root => "root": v, app => "app": v });
obj_req!(ReleaseVerifyReq { root => "root": v, app => "app": v, pick => "pick": v });

pub fn channels() -> Vec<&'static str> {
    CHANNELS.to_vec()
}

pub fn register(desk: &mut Desk, _env: &DeskEnv) {
    bind::<StrArg, ReleaseOutcome<ReleaseChecked>>(desk, MODULE, "ccm:release-check");
    bind::<ReleaseAppReq, ReleaseOutcome<ReleaseChecked>>(desk, MODULE, "ccm:release-mark");
    bind::<ReleaseVerifyReq, ReleaseOutcome<ReleaseVerified>>(desk, MODULE, "ccm:release-verify");
    bind::<ReleaseAppReq, ReleaseOutcome<ReleaseChecked>>(desk, MODULE, "ccm:release-remember");
}
