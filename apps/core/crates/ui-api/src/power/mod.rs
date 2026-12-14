mod types;

use crate::git::fwd::{bind, NoArgs};
use crate::pos_req;
use core_desk::{Desk, DeskEnv};

pub use types::*;

pub const MODULE: &str = "power";
pub const CHANNELS: &[&str] = &["ccm:awake-state", "ccm:awake-mode"];

pos_req!(AwakeModeReq { 0 mode: v });

pub fn channels() -> Vec<&'static str> {
    CHANNELS.to_vec()
}

pub fn register(desk: &mut Desk, _env: &DeskEnv) {
    bind::<NoArgs, AwakeState>(desk, MODULE, "ccm:awake-state");
    bind::<AwakeModeReq, Option<AwakeState>>(desk, MODULE, "ccm:awake-mode");
}
