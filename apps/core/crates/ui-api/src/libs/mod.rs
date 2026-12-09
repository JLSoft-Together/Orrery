mod types;

use crate::git::fwd::bind;
use crate::lenient_req;
use core_desk::{Desk, DeskEnv};

pub use types::*;

pub const MODULE: &str = "libs";
pub const CHANNELS: &[&str] = &["ccm:libs-check", "ccm:libs-vulns"];

lenient_req!(LibsReq(LibsRequest));

pub fn channels() -> Vec<&'static str> {
    CHANNELS.to_vec()
}

pub fn register(desk: &mut Desk, _env: &DeskEnv) {
    bind::<LibsReq, LibsOutcome<LibsChecked>>(desk, MODULE, "ccm:libs-check");
    bind::<LibsReq, LibsOutcome<LibsVulnsChecked>>(desk, MODULE, "ccm:libs-vulns");
}
