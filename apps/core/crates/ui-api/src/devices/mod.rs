pub mod conn;
pub mod data;
pub mod tools;
mod types;
mod types_data;
mod types_misc;

use core_desk::{Desk, DeskEnv};

pub use types::*;
pub use types_data::*;
pub use types_misc::*;

const GROUPS: &[&[&str]] = &[conn::CHANNELS, data::CHANNELS, tools::CHANNELS];

pub fn channels() -> Vec<&'static str> {
    GROUPS.iter().flat_map(|g| g.iter().copied()).collect()
}

pub fn register(desk: &mut Desk, _env: &DeskEnv) {
    conn::register(desk);
    data::register(desk);
    tools::register(desk);
}
