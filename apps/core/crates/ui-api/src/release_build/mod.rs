mod types;

use crate::git::fwd::bind;
use crate::obj_req;
use crate::qa::OpOutcome;
use crate::wire::StrArg;
use core_desk::{Desk, DeskEnv};
use serde_json::Value;

pub use types::*;

pub const MODULE: &str = "releaseBuild";
pub const CHANNELS: &[&str] = &["ccm:release-build-info", "ccm:release-build-plan", "ccm:release-build-start", "ccm:release-review-list", "ccm:release-review-set", "ccm:release-send"];

obj_req!(ReleaseBuildStartReq { root => "root": s, app => "app": s, variant => "variant": s, artifact => "artifact": s });
obj_req!(ReleaseBuildInfoReq { root => "root": s, path => "path": s });
obj_req!(ReleaseReviewListReq { root => "root": s });
obj_req!(ReleaseReviewSetReq { root => "root": s, app => "app": s, version => "version": s, status => "status": s });
obj_req!(ReleaseSendReq { root => "root": s, path => "path": s, to => "to": s, device => "device": s, caption => "caption": s, version => "version": s, changelog => "changelog": s });

pub fn channels() -> Vec<&'static str> {
    CHANNELS.to_vec()
}

pub fn register(desk: &mut Desk, _env: &DeskEnv) {
    bind::<StrArg, OpOutcome<ReleasePlan>>(desk, MODULE, "ccm:release-build-plan");
    bind::<ReleaseBuildStartReq, ReleaseStartOutcome>(desk, MODULE, "ccm:release-build-start");
    bind::<ReleaseBuildInfoReq, OpOutcome<ReleaseBuildInfo>>(desk, MODULE, "ccm:release-build-info");
    bind::<ReleaseReviewListReq, OpOutcome<ReviewList>>(desk, MODULE, "ccm:release-review-list");
    bind::<ReleaseReviewSetReq, OpOutcome<ReviewList>>(desk, MODULE, "ccm:release-review-set");
    bind::<ReleaseSendReq, Value>(desk, MODULE, "ccm:release-send");
}
