#![cfg(feature = "host")]

use host_core::appearance::{Appearance, Store, zoom_percent};
use host_core::core::APPEARANCE_FILE;
use orrery_win::window::bounds::{PhysRect, Saved};
use orrery_win::window::look::{LookStore, bounds_of, saved_of, step_zoom, zoom_scale};
use serde_json::Value;
use std::path::{Path, PathBuf};

const TAURI: &str = include_str!("fixtures/shell-appearance.tauri.json");
const OLD: &str = include_str!("fixtures/shell-appearance.old.json");

fn dir(tag: &str, fixture: Option<&str>) -> PathBuf {
    let d = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("window-look-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("dir");
    if let Some(text) = fixture {
        std::fs::write(d.join(APPEARANCE_FILE), text).expect("fixture");
    }
    d
}

fn raw(d: &Path) -> Value {
    serde_json::from_str(&std::fs::read_to_string(d.join(APPEARANCE_FILE)).expect("file")).expect("json")
}

#[test]
fn native_reads_what_tauri_wrote() {
    let d = dir("read", Some(TAURI));
    let look = LookStore::new(&d, None);
    assert_eq!(look.saved_bounds(), Some(Saved { rect: PhysRect { x: -1920, y: -120, w: 1500, h: 900 }, maximized: false }));
    assert_eq!(look.zoom(), 1.5);
    assert!(!look.first_hide());
    let tauri = Store::open(d.join(APPEARANCE_FILE));
    assert_eq!(tauri.locale(), "en");
    assert_eq!(tauri.background().as_deref(), Some("#101010"));
}

#[test]
fn native_writes_keep_every_tauri_field_and_key_name() {
    let d = dir("write", Some(TAURI));
    let before = raw(&d);
    let look = LookStore::new(&d, None);
    look.save_bounds(Some(PhysRect { x: 40, y: 50, w: 1600, h: 1000 }), false);
    look.set_zoom(-1.0);
    let after = raw(&d);
    for key in ["background", "look", "locale", "hidden_notice"] {
        assert_eq!(before[key], after[key], "{key}");
    }
    assert_eq!(after["zoom"], -1.0);
    let b = after["bounds"].as_object().expect("bounds");
    let mut keys: Vec<&str> = b.keys().map(String::as_str).collect();
    keys.sort_unstable();
    assert_eq!(keys, ["height", "maximized", "width", "x", "y"]);
    assert_eq!((b["x"].as_i64(), b["y"].as_i64(), b["width"].as_u64(), b["height"].as_u64()), (Some(40), Some(50), Some(1600), Some(1000)));
    let tauri = Store::open(d.join(APPEARANCE_FILE));
    assert_eq!(tauri.state.bounds.as_ref().map(saved_of), Some(Saved { rect: PhysRect { x: 40, y: 50, w: 1600, h: 1000 }, maximized: false }));
    assert_eq!(tauri.state.zoom, -1.0);
}

#[test]
fn tauri_writes_are_read_back_by_native_including_unknown_fields_from_newer_builds() {
    let d = dir("cross", None);
    let mut tauri = Store::open(d.join(APPEARANCE_FILE));
    tauri.state.bounds = Some(bounds_of(&Saved { rect: PhysRect { x: 5, y: 6, w: 700, h: 800 }, maximized: true }));
    tauri.state.zoom = 2.0;
    tauri.save();
    let look = LookStore::new(&d, None);
    assert_eq!(look.saved_bounds().map(|s| (s.rect.x, s.rect.w, s.maximized)), Some((5, 700, true)));
    assert_eq!(look.zoom(), 2.0);
    let mut v = raw(&d);
    v["futureField"] = serde_json::json!({ "a": 1 });
    std::fs::write(d.join(APPEARANCE_FILE), serde_json::to_string_pretty(&v).expect("json")).expect("write");
    assert_eq!(look.zoom(), 2.0);
    assert!(look.saved_bounds().is_some());
}

#[test]
fn an_old_file_without_bounds_or_notice_flag_works_and_the_notice_fires_once() {
    let d = dir("old", Some(OLD));
    let look = LookStore::new(&d, None);
    assert!(look.saved_bounds().is_none());
    assert_eq!(look.zoom(), 0.0);
    assert!(look.first_hide());
    assert!(!look.first_hide());
    let v = raw(&d);
    assert_eq!(v["hidden_notice"], true);
    assert_eq!(v["background"], "#ececee");
    let other = LookStore::new(&d, None);
    assert!(!other.first_hide());
}

#[test]
fn a_broken_or_missing_file_means_defaults_and_is_rewritten_cleanly() {
    let d = dir("broken", Some("not json"));
    let look = LookStore::new(&d, None);
    assert!(look.saved_bounds().is_none());
    assert_eq!(look.zoom(), 0.0);
    look.save_bounds(Some(PhysRect { x: 1, y: 2, w: 3, h: 4 }), true);
    let parsed: Appearance = serde_json::from_value(raw(&d)).expect("appearance");
    assert_eq!(parsed.bounds.map(|b| (b.width, b.maximized)), Some((3, true)));
    let fresh = LookStore::new(&dir("none", None), None);
    assert!(fresh.saved_bounds().is_none());
}

#[test]
fn maximizing_keeps_the_saved_normal_size_in_the_shared_file() {
    let d = dir("max", Some(TAURI));
    let look = LookStore::new(&d, None);
    look.save_bounds(Some(PhysRect { x: 0, y: 0, w: 2560, h: 1440 }), true);
    let s = look.saved_bounds().expect("saved");
    assert!(s.maximized);
    assert_eq!(s.rect, PhysRect { x: -1920, y: -120, w: 1500, h: 900 });
}

#[test]
fn zoom_is_clamped_stepped_and_scales_the_window() {
    assert_eq!(zoom_scale(0.0), 1.0);
    assert!((zoom_scale(1.0) - 1.2).abs() < 0.001);
    assert!((zoom_scale(-3.0) - 1.0 / 1.728).abs() < 0.001);
    assert!((zoom_scale(99.0) - zoom_scale(3.0)).abs() < 0.001);
    assert_eq!(zoom_scale(f64::NAN), 1.0);
    assert_eq!(step_zoom(0.0, "in"), Some(0.5));
    assert_eq!(step_zoom(3.0, "in"), Some(3.0));
    assert_eq!(step_zoom(-3.0, "out"), Some(-3.0));
    assert_eq!(step_zoom(2.5, "reset"), Some(0.0));
    assert_eq!(step_zoom(0.0, "get"), None);
    assert_eq!(zoom_percent(1.0), 120);
    let d = dir("zoom", Some(TAURI));
    let look = LookStore::new(&d, None);
    look.set_zoom(0.74);
    assert_eq!(look.zoom(), 0.5);
    look.set_zoom(f64::INFINITY);
    assert_eq!(look.zoom(), 0.0);
}
