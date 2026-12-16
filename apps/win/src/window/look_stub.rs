use std::path::Path;

use super::bounds::{PhysRect, Saved};

pub const BASE_REM: f32 = 16.0;

pub type SlotRef = Option<()>;

pub fn rem_px(_level: f64) -> f32 {
    BASE_REM
}

pub fn step_zoom(_level: f64, _action: &str) -> Option<f64> {
    None
}

pub fn notice_text(_en: bool) -> Option<(String, String)> {
    None
}

#[derive(Clone)]
pub struct LookStore;

impl LookStore {
    pub fn new(_data_dir: &Path, _slot: SlotRef) -> LookStore {
        LookStore
    }

    pub fn saved_bounds(&self) -> Option<Saved> {
        None
    }

    pub fn save_bounds(&self, _current: Option<PhysRect>, _maximized: bool) {}

    pub fn zoom(&self) -> f64 {
        0.0
    }

    pub fn set_zoom(&self, _level: f64) {}

    pub fn first_hide(&self) -> bool {
        false
    }
}
