use std::path::Path;

use super::bounds::{PhysRect, Saved};

pub type SlotRef = Option<()>;

pub fn zoom_scale(_level: f64) -> f32 {
    1.0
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
