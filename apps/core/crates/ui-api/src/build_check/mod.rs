mod types;

use crate::git::fwd::bind;
use crate::obj_req;
use crate::qa::OpOutcome;
use crate::wire::StrArg;
use core_desk::{Desk, DeskEnv};

pub use types::*;

pub const MODULE: &str = "buildCheck";
pub const CHANNELS: &[&str] = &["ccm:build-check", "ccm:build-compare", "ccm:build-history", "ccm:build-pick", "ccm:build-skip"];

obj_req!(BuildCheckReq { root => "root": s, path => "path": s, cached => "cached": v });
obj_req!(BuildHistoryReq { root => "root": s });
obj_req!(BuildSkipReq { root => "root": s, id => "id": s });
obj_req!(BuildCompareReq { root => "root": s, a => "a": s, b => "b": s });

pub fn channels() -> Vec<&'static str> {
    CHANNELS.to_vec()
}

pub fn register(desk: &mut Desk, _env: &DeskEnv) {
    bind::<StrArg, Option<String>>(desk, MODULE, "ccm:build-pick");
    bind::<BuildCheckReq, OpOutcome<BuildChecked>>(desk, MODULE, "ccm:build-check");
    bind::<BuildSkipReq, OpOutcome<BuildSkipped>>(desk, MODULE, "ccm:build-skip");
    bind::<BuildHistoryReq, OpOutcome<BuildHistory>>(desk, MODULE, "ccm:build-history");
    bind::<BuildCompareReq, OpOutcome<BuildCompare>>(desk, MODULE, "ccm:build-compare");
}
