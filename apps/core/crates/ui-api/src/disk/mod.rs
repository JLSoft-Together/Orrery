mod types;

use crate::git::fwd::{bind, NoArgs};
use crate::obj_req;
use crate::pos_req;
use crate::wire::StrArg;
use core_desk::{Desk, DeskEnv};

pub use types::*;

pub const MODULE: &str = "disk";
pub const CHANNELS: &[&str] = &["ccm:disk-state", "ccm:disk-refresh", "ccm:disk-set", "ccm:disk-projects", "ccm:disk-open"];

obj_req!(DiskSetReq { warn_gb => "warnGb": f });
pos_req!(DiskProjectsReq { 0 dirs: v });

pub fn channels() -> Vec<&'static str> {
    CHANNELS.to_vec()
}

pub fn register(desk: &mut Desk, _env: &DeskEnv) {
    bind::<NoArgs, DiskState>(desk, MODULE, "ccm:disk-state");
    bind::<NoArgs, DiskState>(desk, MODULE, "ccm:disk-refresh");
    bind::<DiskSetReq, Option<DiskState>>(desk, MODULE, "ccm:disk-set");
    bind::<DiskProjectsReq, bool>(desk, MODULE, "ccm:disk-projects");
    bind::<StrArg, bool>(desk, MODULE, "ccm:disk-open");
}
