pub mod agent;
pub mod apps;
pub mod apps_left;
pub mod apps_reg;
pub mod clean;
pub mod clean_dev;
pub mod clean_sys;
pub mod clean_text;
pub mod guard;
pub mod host;
pub mod map;
pub mod move_tree;
pub mod moves;
pub mod organize;
pub mod organize_fs;
pub mod organize_junk;
pub mod organize_log;
pub mod organize_rules;
pub mod pick;
pub mod ram;
pub mod snap;
pub mod sys_sample;

#[cfg(test)]
mod tests;

use std::sync::{Arc, OnceLock};

use serde_json::Value;

use crate::core::HostCore;

#[derive(Default)]
pub struct DiskSlots {
    pub(crate) map: OnceLock<Arc<map::DiskMap>>,
    pub(crate) clean: OnceLock<Arc<clean::CleanService>>,
    pub(crate) apps: OnceLock<Arc<apps::DiskApps>>,
    pub(crate) moves: OnceLock<Arc<moves::MoveService>>,
    pub(crate) ram: OnceLock<Arc<ram::RamService>>,
    pub(crate) organize: OnceLock<Arc<organize::Organize>>,
}

pub const EVENTS: [&str; 6] = [map::PROGRESS, map::DONE, map::DUPES_PROGRESS, map::DUPES_DONE, snap::SCHEDULE_EVENT, snap::SNAP_EVENT];

pub fn channels() -> impl Iterator<Item = &'static str> {
    map::CHANNELS
        .iter()
        .chain(moves::CHANNELS.iter())
        .chain(organize::CHANNELS.iter())
        .chain(apps::CHANNELS.iter())
        .chain(clean::CHANNELS.iter())
        .chain(ram::CHANNELS.iter())
        .chain(std::iter::once(&sys_sample::CHANNEL))
        .copied()
}

pub fn handles(channel: &str) -> bool {
    map::handles(channel) || moves::handles(channel) || organize::handles(channel) || apps::handles(channel) || clean::handles(channel) || ram::handles(channel) || sys_sample::handles(channel)
}

pub fn dispatch(core: &HostCore, channel: &str, args: &[Value]) -> Result<Value, String> {
    match channel {
        c if map::handles(c) => map::dispatch(core, c, args),
        c if moves::handles(c) => moves::dispatch(core, c, args),
        c if organize::handles(c) => organize::dispatch(core, c, args),
        c if apps::handles(c) => apps::dispatch(core, c, args),
        c if clean::handles(c) => clean::dispatch(core, c, args),
        c if ram::handles(c) => ram::dispatch(core, c, args),
        c if sys_sample::handles(c) => sys_sample::dispatch(c),
        _ => Err(format!("not ported: {channel}")),
    }
}

pub fn start(core: &HostCore) {
    map::manage(core);
    organize::start(core);
}

pub fn stop(core: &HostCore) {
    map::stop(core);
    organize::stop(core);
    clean::stop(core);
}
