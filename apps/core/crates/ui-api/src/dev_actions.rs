use crate::devices::DevResult;
use crate::git::fwd::bind;
use crate::pos_req;
use core_desk::{Desk, DeskEnv};

pub const MODULE: &str = "devices";
pub const CHANNELS: &[&str] = &["ccm:dev-clear-data", "ccm:dev-open-app", "ccm:dev-reinstall"];

pos_req!(DevAppReq { 0 id: s, 1 pkg: s });
pos_req!(DevReinstallReq { 0 id: s, 1 pkg: s, 2 apk: s });

pub fn channels() -> Vec<&'static str> {
    CHANNELS.to_vec()
}

pub fn register(desk: &mut Desk, _env: &DeskEnv) {
    bind::<DevAppReq, DevResult>(desk, MODULE, "ccm:dev-open-app");
    bind::<DevAppReq, DevResult>(desk, MODULE, "ccm:dev-clear-data");
    bind::<DevReinstallReq, DevResult>(desk, MODULE, "ccm:dev-reinstall");
}
