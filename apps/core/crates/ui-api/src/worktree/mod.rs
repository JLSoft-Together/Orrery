pub mod checkpoint;
pub mod overlap;
pub mod wt;

use core_desk::{Desk, DeskEnv};

const GROUPS: &[&[&str]] = &[wt::CHANNELS, overlap::CHANNELS, checkpoint::CHANNELS];

pub fn channels() -> Vec<&'static str> {
    GROUPS.iter().flat_map(|g| g.iter().copied()).collect()
}

pub fn register(desk: &mut Desk, _env: &DeskEnv) {
    wt::register(desk);
    overlap::register(desk);
    checkpoint::register(desk);
}
