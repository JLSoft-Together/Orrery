mod types;

use crate::git::fwd::{bind, NoArgs};
use crate::{lenient_req, pos_req};
use core_desk::{Desk, DeskEnv};

pub use types::*;

pub const MODULE: &str = "buildClean";
pub const CHANNELS: &[&str] = &["ccm:build-scan", "ccm:build-clean", "ccm:build-cancel"];

lenient_req!(BuildCleanReq(BuildCleanRequest));
pos_req!(BuildScanReq { 0 roots: v });

pub fn channels() -> Vec<&'static str> {
    CHANNELS.to_vec()
}

pub fn register(desk: &mut Desk, _env: &DeskEnv) {
    bind::<BuildScanReq, Option<Vec<BuildProject>>>(desk, MODULE, "ccm:build-scan");
    bind::<BuildCleanReq, BuildCleanResult>(desk, MODULE, "ccm:build-clean");
    bind::<NoArgs, bool>(desk, MODULE, "ccm:build-cancel");
}
