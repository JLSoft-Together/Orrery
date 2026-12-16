use std::io;
use std::path::{Path, PathBuf};

use host_core::appearance::{clamp_zoom, Bounds, Store};
use host_core::autostart::{self, State};
use host_core::core::APPEARANCE_FILE;

use crate::error::OrreryError;

#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct BoundsDto {
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
    pub maximized: bool,
}

impl From<&Bounds> for BoundsDto {
    fn from(b: &Bounds) -> Self {
        BoundsDto { x: b.x, y: b.y, width: b.width, height: b.height, maximized: b.maximized }
    }
}

impl From<BoundsDto> for Bounds {
    fn from(b: BoundsDto) -> Self {
        Bounds { x: b.x, y: b.y, width: b.width, height: b.height, maximized: b.maximized }
    }
}

fn store_in(data_dir: &str) -> Store {
    Store::open(Path::new(data_dir).join(APPEARANCE_FILE))
}

pub(crate) fn bounds_in(data_dir: &str) -> Option<BoundsDto> {
    store_in(data_dir).state.bounds.as_ref().map(BoundsDto::from)
}

pub(crate) fn set_bounds_in(data_dir: &str, bounds: BoundsDto) {
    let mut store = store_in(data_dir);
    store.state.bounds = Some(bounds.into());
    store.save();
}

pub(crate) fn hidden_notice_in(data_dir: &str) -> bool {
    store_in(data_dir).state.hidden_notice
}

pub(crate) fn mark_hidden_notice_in(data_dir: &str) {
    let mut store = store_in(data_dir);
    if !store.state.hidden_notice {
        store.state.hidden_notice = true;
        store.save();
    }
}

pub(crate) fn zoom_in(data_dir: &str) -> f64 {
    clamp_zoom(store_in(data_dir).state.zoom)
}

pub(crate) fn set_zoom_in(data_dir: &str, level: f64) -> f64 {
    let mut store = store_in(data_dir);
    let level = clamp_zoom(level);
    if store.state.zoom != level {
        store.state.zoom = level;
        store.save();
    }
    level
}

#[uniffi::export]
pub fn appearance_zoom(data_dir: String) -> f64 {
    zoom_in(&data_dir)
}

#[uniffi::export]
pub fn set_appearance_zoom(data_dir: String, level: f64) -> f64 {
    set_zoom_in(&data_dir, level)
}

#[uniffi::export]
pub fn appearance_bounds(data_dir: String) -> Option<BoundsDto> {
    bounds_in(&data_dir)
}

#[uniffi::export]
pub fn set_appearance_bounds(data_dir: String, bounds: BoundsDto) {
    set_bounds_in(&data_dir, bounds);
}

#[uniffi::export]
pub fn appearance_hidden_notice_shown(data_dir: String) -> bool {
    hidden_notice_in(&data_dir)
}

#[uniffi::export]
pub fn appearance_mark_hidden_notice(data_dir: String) {
    mark_hidden_notice_in(&data_dir);
}

fn unavailable(e: impl ToString) -> OrreryError {
    OrreryError::Unavailable { reason: e.to_string() }
}

fn real_dir() -> Result<PathBuf, OrreryError> {
    let home = std::env::var("HOME").map_err(|_| unavailable("HOME"))?;
    Ok(autostart::launch_agent_dir(Path::new(&home)))
}

fn current_exe() -> Result<String, OrreryError> {
    std::env::current_exe().map(|p| p.to_string_lossy().into_owned()).map_err(unavailable)
}

pub(crate) fn agent_on(dir: &Path, exe: &str) -> bool {
    autostart::launch_agent_state(dir, exe) == State::On
}

pub(crate) fn agent_enable(dir: &Path, exe: &str) -> io::Result<()> {
    autostart::launch_agent_enable(dir, exe)
}

pub(crate) fn agent_disable(dir: &Path) -> io::Result<()> {
    autostart::launch_agent_disable(dir)
}

#[uniffi::export]
pub fn launch_agent_state() -> bool {
    match (real_dir(), current_exe()) {
        (Ok(dir), Ok(exe)) => agent_on(&dir, &exe),
        _ => false,
    }
}

#[uniffi::export]
pub fn launch_agent_enable() -> Result<(), OrreryError> {
    agent_enable(&real_dir()?, &current_exe()?).map_err(unavailable)
}

#[uniffi::export]
pub fn launch_agent_disable() -> Result<(), OrreryError> {
    agent_disable(&real_dir()?).map_err(unavailable)
}

#[uniffi::export]
pub fn channel_version() -> String {
    host_core::channel::version().to_owned()
}

#[uniffi::export]
pub fn channel_name() -> String {
    host_core::channel::Channel::current().id().to_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tmp(tag: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("ffi-shell-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).expect("mkdir");
        d
    }

    #[test]
    fn bounds_round_trip_through_shared_file() {
        let d = tmp("bounds");
        let dir = d.to_string_lossy().into_owned();
        assert_eq!(bounds_in(&dir), None);
        let b = BoundsDto { x: -1200, y: 40, width: 1440, height: 900, maximized: true };
        set_bounds_in(&dir, b.clone());
        assert_eq!(bounds_in(&dir), Some(b));
        let raw = std::fs::read_to_string(d.join(APPEARANCE_FILE)).expect("file");
        assert!(raw.contains("\"maximized\": true") && raw.contains("\"x\": -1200"));
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn bounds_keep_other_fields() {
        let d = tmp("keep");
        std::fs::write(d.join(APPEARANCE_FILE), r#"{"zoom":1.0,"locale":"en"}"#).expect("w");
        let dir = d.to_string_lossy().into_owned();
        set_bounds_in(&dir, BoundsDto { x: 1, y: 2, width: 3, height: 4, maximized: false });
        let s = Store::open(d.join(APPEARANCE_FILE));
        assert_eq!(s.state.zoom, 1.0);
        assert_eq!(s.locale(), "en");
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn zoom_round_trips_and_clamps() {
        let d = tmp("zoom");
        let dir = d.to_string_lossy().into_owned();
        assert_eq!(zoom_in(&dir), 0.0);
        assert_eq!(set_zoom_in(&dir, 1.5), 1.5);
        assert_eq!(zoom_in(&dir), 1.5);
        assert_eq!(set_zoom_in(&dir, 9.0), 3.0);
        assert_eq!(set_zoom_in(&dir, f64::NAN), 0.0);
        let raw = std::fs::read_to_string(d.join(APPEARANCE_FILE)).expect("file");
        assert!(raw.contains("\"zoom\": 0.0"));
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn zoom_keeps_bounds() {
        let d = tmp("zoomkeep");
        let dir = d.to_string_lossy().into_owned();
        set_bounds_in(&dir, BoundsDto { x: 1, y: 2, width: 3, height: 4, maximized: false });
        set_zoom_in(&dir, 0.5);
        assert_eq!(bounds_in(&dir).map(|b| b.width), Some(3));
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn hidden_notice_marks_once() {
        let d = tmp("notice");
        let dir = d.to_string_lossy().into_owned();
        assert!(!hidden_notice_in(&dir));
        mark_hidden_notice_in(&dir);
        assert!(hidden_notice_in(&dir));
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn launch_agent_cycle_in_temp_dir() {
        let d = tmp("agent");
        let dir = d.join("LaunchAgents");
        let exe = "/Applications/Orrery.app/Contents/MacOS/Orrery";
        assert!(!agent_on(&dir, exe));
        agent_enable(&dir, exe).expect("enable");
        assert!(agent_on(&dir, exe));
        assert!(!agent_on(&dir, "/other/exe"));
        agent_disable(&dir).expect("disable");
        assert!(!agent_on(&dir, exe));
        agent_disable(&dir).expect("idempotent");
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn channel_info_not_empty() {
        assert!(!channel_version().is_empty());
        assert!(!channel_name().is_empty());
    }
}
