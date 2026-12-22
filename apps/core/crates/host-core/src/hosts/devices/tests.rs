use std::collections::HashMap;
use std::path::PathBuf;
use std::time::{Duration, Instant};

use serde_json::json;

use super::*;
use crate::text::devices::{clip, EN, VI};


#[test]
fn every_confirm_kind_has_text_in_both_languages() {
    let reqs = [
        json!({"kind": "remove", "ids": ["a", "b"]}),
        json!({"kind": "wipe", "name": "Pixel_8"}),
        json!({"kind": "fs-delete", "name": "x.txt", "where": "/sdcard/x.txt", "dir": false}),
        json!({"kind": "fs-replace", "name": "x.txt", "where": "/sdcard/x.txt"}),
        json!({"kind": "perf-cold", "pkg": "com.a"}),
        json!({"kind": "pref-write", "pkg": "com.a", "file": "p.xml", "key": "k", "before": "1", "after": "2"}),
        json!({"kind": "pref-restore", "pkg": "com.a", "file": "p.xml"}),
    ];
    for t in [&EN, &VI] {
        for r in &reqs {
            let a = t.ask(r).unwrap_or_else(|| panic!("no text for {r}"));
            assert!(!a.message.is_empty() && !a.detail.is_empty() && !a.ok.is_empty());
        }
    }
}

#[test]
fn unknown_or_malformed_confirms_are_refused() {
    assert!(EN.ask(&json!({"kind": "nope"})).is_none());
    assert!(EN.ask(&json!({})).is_none());
    assert!(EN.ask(&json!({"kind": "remove", "ids": ["a", 1]})).is_none());
    assert!(EN.ask(&json!({"kind": "remove", "ids": "a"})).is_none());
    assert!(EN.ask(&json!({"kind": "wipe"})).is_none());
}

#[test]
fn confirm_text_matches_electron() {
    let one = EN.ask(&json!({"kind": "remove", "ids": ["emulator-5554"]})).unwrap();
    assert_eq!(one.message, "Forget this device?");
    assert_eq!(one.detail, "emulator-5554\n\nOrrery stops listing and auto-connecting them. Nothing on the devices changes.");
    assert_eq!(VI.ask(&json!({"kind": "remove", "ids": ["a", "b"]})).unwrap().message, "Quên 2 thiết bị?");
    let dir = EN.ask(&json!({"kind": "fs-delete", "name": "DCIM", "where": "/sdcard/DCIM", "dir": true})).unwrap();
    assert_eq!(dir.message, "Delete the folder DCIM and everything in it from the device?");
    assert_eq!(dir.detail, "/sdcard/DCIM\n\nThis cannot be undone.");
    let w = EN.ask(&json!({"kind": "pref-write", "pkg": "com.a", "file": "p.xml", "key": "k", "before": 1, "after": null})).unwrap();
    assert!(w.detail.starts_with("App: com.a\np.xml\nk: 1 → \n\n"));
}

#[test]
fn write_confirms_name_device_serial_and_package() {
    let reqs = [
        json!({"kind": "clear-data", "serial": "R5CT1234", "name": "Pixel 8", "pkg": "com.a"}),
        json!({"kind": "reinstall", "serial": "R5CT1234", "name": "Pixel 8", "pkg": "com.a"}),
        json!({"kind": "pref-write", "serial": "R5CT1234", "name": "Pixel 8", "pkg": "com.a", "file": "p.xml", "key": "k", "before": 1, "after": 2}),
        json!({"kind": "pref-restore", "serial": "R5CT1234", "name": "Pixel 8", "pkg": "com.a", "file": "p.xml"}),
        json!({"kind": "appdata-import", "serial": "R5CT1234", "name": "Pixel 8", "pkg": "com.a", "file": "b.zip"}),
    ];
    let fs = [
        json!({"kind": "fs-delete", "serial": "R5CT1234", "device": "Pixel 8", "name": "x.txt", "where": "/sdcard/x.txt", "dir": false}),
        json!({"kind": "fs-replace", "serial": "R5CT1234", "device": "Pixel 8", "name": "x.txt", "where": "/sdcard/x.txt"}),
    ];
    for t in [&EN, &VI] {
        let label = if t.vi { "Thiết bị: Pixel 8 (R5CT1234)" } else { "Device: Pixel 8 (R5CT1234)" };
        for r in &fs {
            let a = t.ask(r).unwrap();
            assert!(a.detail.contains(label), "{r}: {}", a.detail);
            assert!(a.detail.contains("/sdcard/x.txt"), "{r}: {}", a.detail);
        }
    }
    for t in [&EN, &VI] {
        let label = if t.vi { "Thiết bị: Pixel 8 (R5CT1234)" } else { "Device: Pixel 8 (R5CT1234)" };
        let app = if t.vi { "Ứng dụng: com.a" } else { "App: com.a" };
        for r in &reqs {
            let a = t.ask(r).unwrap();
            assert!(a.detail.contains(label), "{r}: {}", a.detail);
            assert!(a.detail.contains(app), "{r}: {}", a.detail);
            assert!(a.message.contains("com.a"), "{r}: {}", a.message);
        }
    }
    let bare = EN.ask(&json!({"kind": "clear-data", "serial": "S1", "name": "S1", "pkg": "com.a"})).unwrap();
    assert!(bare.detail.starts_with("Device: S1\nApp: com.a\n"));
}

#[test]
fn long_pref_values_are_clipped_at_300_chars() {
    let long = "é".repeat(400);
    let c = clip(&long);
    assert_eq!(c.chars().count(), 301);
    assert!(c.ends_with('…'));
    assert_eq!(clip("short"), "short");
}

#[test]
fn device_use_is_throttled_per_serial() {
    let mut last = HashMap::new();
    let t0 = Instant::now();
    assert!(should_report(&mut last, "emulator-5554", t0, USE_GAP));
    assert!(!should_report(&mut last, "emulator-5554", t0 + Duration::from_secs(5), USE_GAP));
    assert!(should_report(&mut last, "192.168.1.2:5555", t0 + Duration::from_secs(5), USE_GAP));
    assert!(should_report(&mut last, "emulator-5554", t0 + Duration::from_secs(16), USE_GAP));
    assert!(!should_report(&mut last, "bad serial", t0, USE_GAP));
    assert!(!should_report(&mut last, "", t0, USE_GAP));
}

#[test]
fn recordings_go_to_the_capture_folder_or_temp() {
    assert_eq!(rec_dir(None), std::env::temp_dir().join("orrery-rec"));
    assert_eq!(rec_dir(Some("/cap")), PathBuf::from("/cap").join("recordings"));
}

#[test]
fn only_files_under_capture_recordings_are_kept() {
    let rec = join("/cap", "recordings");
    assert!(keeps(Some("/cap"), &join(&rec, "orrery-rec-1.mp4")));
    assert!(!keeps(Some("/cap"), "/tmp/orrery-rec/a.mp4"));
    assert!(!keeps(None, &join(&rec, "a.mp4")));
}

#[test]
fn owners_are_scoped_by_window() {
    assert_eq!(owner_key("main", "view"), "main:view");
}

mod wired {
    use std::path::PathBuf;
    use std::sync::Arc;

    use serde_json::{json, Value};

    use super::super::call;
    use crate::core::ShellKind;
    use crate::testing::{lock, temp_core, FakeUi, FakeWorkspace};
    use crate::ui::{Target, UserDir};

    fn ok(core: &crate::core::HostCore, method: &str, p: Value) -> Value {
        call(core, None, method, &p).unwrap().unwrap()
    }

    #[test]
    fn folder_pickers_allow_new_folders_and_start_in_the_user_dir() {
        let (core, dir) = temp_core("dev-pick");
        let ui = Arc::new(FakeUi::new().with_main(true));
        core.attach(ui.clone(), ShellKind::Page(Arc::new(FakeWorkspace::new())));
        lock(&ui.dirs).push((UserDir::Download, PathBuf::from("/dl")));
        lock(&ui.dirs).push((UserDir::Picture, PathBuf::from("/pics")));
        *lock(&ui.pick_answer) = Some(vec![PathBuf::from("/out")]);
        assert_eq!(ok(&core, "devfs.pickFolder", json!({})), json!("/out"));
        assert_eq!(ok(&core, "capture.pick", json!({})), json!("/out"));
        assert_eq!(ok(&core, "capture.pick", json!({ "near": "/near" })), json!("/out"));
        let picks = lock(&ui.picks).clone();
        assert!(picks.iter().all(|p| p.folder && p.create_dirs));
        assert_eq!(picks[0].start, Some(PathBuf::from("/dl")));
        assert_eq!(picks[1].start, Some(PathBuf::from("/pics")));
        assert_eq!(picks[2].start, Some(PathBuf::from("/near")));
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn push_files_and_android_artifacts_use_file_pickers() {
        let (core, dir) = temp_core("dev-files");
        let ui = Arc::new(FakeUi::new().with_main(true));
        core.attach(ui.clone(), ShellKind::Page(Arc::new(FakeWorkspace::new())));
        assert_eq!(ok(&core, "devfs.pickFiles", json!({})), Value::Null);
        *lock(&ui.pick_answer) = Some(vec![PathBuf::from("/a"), PathBuf::from("/b")]);
        assert_eq!(ok(&core, "devfs.pickFiles", json!({})), json!(["/a", "/b"]));
        assert_eq!(ok(&core, "apk.pick", json!({ "defaultPath": "/builds" })), json!("/a"));
        let picks = lock(&ui.picks).clone();
        assert!(picks[1].multiple && !picks[1].folder);
        assert_eq!(picks[2].filters, vec![("Android".to_owned(), vec!["apk".to_owned(), "aab".to_owned()])]);
        assert_eq!(picks[2].start, Some(PathBuf::from("/builds")));
        ok(&core, "apk.pick", json!({ "kind": "install" }));
        assert_eq!(lock(&ui.picks)[3].filters, vec![("Android".to_owned(), ["apk", "aab", "xapk", "apks", "apkm"].map(str::to_owned).to_vec())]);
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn progress_open_and_missing_folder_go_through_the_ui() {
        let (core, dir) = temp_core("dev-ui");
        let ui = Arc::new(FakeUi::new().with_main(true));
        core.attach(ui.clone(), ShellKind::Page(Arc::new(FakeWorkspace::new())));
        assert_eq!(ok(&core, "devfs.progress", json!({ "n": 1 })), json!(true));
        assert_eq!(ui.emitted(), vec![(Target::Pages, "ccm:devfs-progress".to_owned(), json!({ "n": 1 }))]);
        assert_eq!(ok(&core, "devfs.open", json!({ "local": "/x", "mode": "reveal" })), json!(true));
        assert_eq!(ok(&core, "devfs.open", json!({ "local": "/y", "mode": "open" })), json!(true));
        assert_eq!(ok(&core, "devfs.open", json!({ "local": "/z" })), json!(false));
        assert_eq!(*lock(&ui.revealed), vec![PathBuf::from("/x")]);
        assert_eq!(*lock(&ui.opened), vec![PathBuf::from("/y")]);
        assert_eq!(ok(&core, "capture.missing", json!({ "dir": "/cap" })), Value::Null);
        assert_eq!(ui.notice_count(), 1);
        assert_eq!(ok(&core, "capture.held", json!({})), json!([]));
        ui.answer_confirm(Some(0));
        assert_eq!(ok(&core, "devices.confirm", json!({ "kind": "wipe", "name": "Pixel" })), json!(true));
        assert_eq!(ok(&core, "devices.confirm", json!({ "kind": "nope" })), json!(false));
        ui.answer_confirm(Some(0));
        assert_eq!(ok(&core, "devices.confirm", json!({ "kind": "appdata-import", "pkg": "com.ex", "device": "Pixel", "file": "a.tar" })), json!(true));
        let _ = std::fs::remove_dir_all(dir);
    }
}
