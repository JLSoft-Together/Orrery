use crate::git::fwd::{bind, dto, NoArgs};
use crate::pos_req;
use core_desk::{Desk, DeskEnv};

pub const MODULE: &str = "restore";
pub const CHANNELS: &[&str] = &["ccm:run-state", "ccm:dirs-exist"];

dto! {
    pub struct RunState {
        pub first: bool,
        pub unclean: bool,
    }
}

pos_req!(DirsExistReq { 0 dirs: v });

pub fn channels() -> Vec<&'static str> {
    CHANNELS.to_vec()
}

pub fn register(desk: &mut Desk, _env: &DeskEnv) {
    bind::<NoArgs, RunState>(desk, MODULE, "ccm:run-state");
    bind::<DirsExistReq, Option<Vec<bool>>>(desk, MODULE, "ccm:dirs-exist");
}
