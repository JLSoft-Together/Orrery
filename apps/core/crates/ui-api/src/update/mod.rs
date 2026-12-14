mod types;

use crate::git::fwd::{bind, NoArgs};
use crate::pos_req;
use crate::wire::StrArg;
use core_desk::{Desk, DeskEnv};

pub use types::*;

pub const MODULE: &str = "update";
pub const CHANNELS: &[&str] = &[
    "ccm:update-state",
    "ccm:update-check",
    "ccm:update-download",
    "ccm:update-cancel",
    "ccm:update-install",
    "ccm:update-skip",
    "ccm:update-auto",
    "ccm:update-page",
    "ccm:update-reveal",
];

pos_req!(UpdateAutoReq { 0 on: b });

pub fn channels() -> Vec<&'static str> {
    CHANNELS.to_vec()
}

pub fn register(desk: &mut Desk, _env: &DeskEnv) {
    bind::<NoArgs, UpdateState>(desk, MODULE, "ccm:update-state");
    bind::<NoArgs, UpdateState>(desk, MODULE, "ccm:update-check");
    bind::<NoArgs, UpdateState>(desk, MODULE, "ccm:update-download");
    bind::<NoArgs, UpdateState>(desk, MODULE, "ccm:update-cancel");
    bind::<NoArgs, UpdateState>(desk, MODULE, "ccm:update-install");
    bind::<StrArg, UpdateState>(desk, MODULE, "ccm:update-skip");
    bind::<UpdateAutoReq, UpdateState>(desk, MODULE, "ccm:update-auto");
    bind::<NoArgs, ()>(desk, MODULE, "ccm:update-page");
    bind::<NoArgs, ()>(desk, MODULE, "ccm:update-reveal");
}
