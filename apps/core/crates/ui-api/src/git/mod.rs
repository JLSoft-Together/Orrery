pub mod branch;
pub mod changes;
pub mod commit;
pub mod fwd;
pub mod github;
pub mod log;
pub mod reply;

use core_desk::{Desk, DeskEnv};

const GROUPS: &[&[&str]] = &[changes::CHANNELS, commit::CHANNELS, log::CHANNELS, branch::CHANNELS, github::CHANNELS];

pub fn channels() -> Vec<&'static str> {
    GROUPS.iter().flat_map(|g| g.iter().copied()).collect()
}

pub fn register(desk: &mut Desk, _env: &DeskEnv) {
    changes::register(desk);
    commit::register(desk);
    log::register(desk);
    branch::register(desk);
    github::register(desk);
}
