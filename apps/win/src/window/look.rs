use std::path::{Path, PathBuf};
use std::sync::Arc;

use host_core::appearance::{Appearance, Bounds, Store, clamp_zoom, next_zoom, zoom_factor};
use host_core::core::APPEARANCE_FILE;

use super::bounds::{PhysRect, Saved};
use crate::vm::core_source::CoreSlot;

pub const BASE_REM: f32 = 16.0;

pub fn rem_px(level: f64) -> f32 {
    BASE_REM * zoom_factor(clamp_zoom(level)) as f32
}

pub fn step_zoom(level: f64, action: &str) -> Option<f64> {
    next_zoom(clamp_zoom(level), action)
}

pub fn saved_of(b: &Bounds) -> Saved {
    Saved { rect: PhysRect { x: b.x, y: b.y, w: b.width, h: b.height }, maximized: b.maximized }
}

pub fn bounds_of(s: &Saved) -> Bounds {
    Bounds { x: s.rect.x, y: s.rect.y, width: s.rect.w, height: s.rect.h, maximized: s.maximized }
}

#[derive(Clone)]
pub struct LookStore {
    file: PathBuf,
    slot: Option<Arc<CoreSlot>>,
}

impl LookStore {
    pub fn new(data_dir: &Path, slot: Option<Arc<CoreSlot>>) -> LookStore {
        LookStore { file: data_dir.join(APPEARANCE_FILE), slot }
    }

    pub fn file(&self) -> &Path {
        &self.file
    }

    fn live(&self) -> Option<Arc<host_core::facade::HostCore>> {
        self.slot.as_ref().filter(|s| !s.stopped()).and_then(|s| s.core().cloned())
    }

    pub fn read<R>(&self, f: impl FnOnce(&Appearance) -> R) -> R {
        match self.live() {
            Some(core) => f(&core.look.lock().unwrap_or_else(|e| e.into_inner()).state),
            None => f(&Store::open(self.file.clone()).state),
        }
    }

    pub fn update(&self, f: impl FnOnce(&mut Appearance)) {
        match self.live() {
            Some(core) => {
                let mut look = core.look.lock().unwrap_or_else(|e| e.into_inner());
                f(&mut look.state);
                look.save();
            }
            None => {
                let mut store = Store::open(self.file.clone());
                f(&mut store.state);
                store.save();
            }
        }
    }

    pub fn saved_bounds(&self) -> Option<Saved> {
        self.read(|a| a.bounds.as_ref().map(saved_of))
    }

    pub fn save_bounds(&self, current: Option<PhysRect>, maximized: bool) {
        self.update(|a| {
            let prev = a.bounds.as_ref().map(saved_of);
            a.bounds = Some(bounds_of(&super::bounds::merge_save(prev.as_ref(), current, maximized)));
        });
    }

    pub fn zoom(&self) -> f64 {
        self.read(|a| clamp_zoom(a.zoom))
    }

    pub fn set_zoom(&self, level: f64) {
        self.update(|a| a.zoom = clamp_zoom(level));
    }

    pub fn first_hide(&self) -> bool {
        if self.read(|a| a.hidden_notice) {
            return false;
        }
        self.update(|a| a.hidden_notice = true);
        true
    }
}

pub type SlotRef = Option<Arc<CoreSlot>>;

pub fn notice_text(en: bool) -> Option<(String, String)> {
    let s = host_core::strings::strings(if en { "en" } else { "vi" });
    Some((s.app_name.to_owned(), s.hidden_notice.to_owned()))
}
