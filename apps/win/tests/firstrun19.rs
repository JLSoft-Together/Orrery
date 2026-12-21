#![cfg(feature = "host")]

use std::io;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use host_core::facade::{self, HostCore};
use host_core::prefs_boot::ImportStep;
use host_core::vault::{FileSecrets, Vault};
use orrery_win::boot::first_backup::{self, MARKER, Outcome};
use orrery_win::boot::{first_run, single};
use orrery_win::host::keychain;
use orrery_win::vm::core_source::host_config_with;
use serde_json::{Value, json};
use ui_base::i18n::Locale;

struct Tmp(PathBuf);

impl Tmp {
    fn new(tag: &str) -> Tmp {
        let dir = std::env::temp_dir().join(format!("orrery-fr19-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("tmp");
        Tmp(dir)
    }

    fn data(&self) -> PathBuf {
        self.0.join("ccm")
    }
}

impl Drop for Tmp {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn put(root: &Path, rel: &str, body: &str) {
    let p = root.join(rel);
    std::fs::create_dir_all(p.parent().expect("parent")).expect("mkdir");
    std::fs::write(p, body).expect("write");
}

fn seed(data: &Path) {
    put(data, "telegram.json", r#"{"token":"o1:SEALED-SECRET"}"#);
    put(data, "history.json", "[]");
    put(data, "Notes.JSON", "{}");
    put(data, "shell.log", "log");
    put(data, "remote/devices.json", r#"{"devices":[{"role":"view"}]}"#);
    put(data, "remote/fcm-sa.sealed", "o1:SEALED");
    put(data, "remote/keys/a.json", "{}");
    put(data, "remote/apk/orrery-remote.apk", "apk");
    put(data, "shell-webview/EBWebView/Default/Local Storage/leveldb/CURRENT", "x");
    put(data, "layoutlib/data.json", "{}");
    put(data, "disk/index.bin", "bin");
    put(data, "disk/history.json", "{}");
    put(data, "backups/old.json", "{}");
}

fn files_under(root: &Path) -> Vec<String> {
    fn walk(root: &Path, dir: &Path, out: &mut Vec<String>) {
        for e in std::fs::read_dir(dir).into_iter().flatten().flatten() {
            let p = e.path();
            if p.is_dir() {
                walk(root, &p, out);
            } else {
                out.push(p.strip_prefix(root).expect("rel").to_string_lossy().replace('\\', "/"));
            }
        }
    }
    let mut out = Vec::new();
    walk(root, root, &mut out);
    out.sort();
    out
}

fn snapshot(data: &Path) -> Vec<(String, Vec<u8>)> {
    files_under(data).into_iter().map(|r| (r.clone(), std::fs::read(data.join(&r)).expect("read"))).collect()
}

fn os_copy(a: &Path, b: &Path) -> io::Result<u64> {
    std::fs::copy(a, b)
}

#[test]
fn the_first_start_copies_the_json_files_and_remote_then_marks_it() {
    let t = Tmp::new("first");
    let data = t.data();
    seed(&data);
    let before = snapshot(&data);
    let Ok(Outcome::Done { dir: Some(dir), files, .. }) = first_backup::run(&data, "1700000000000", &os_copy) else { panic!("no backup") };
    assert_eq!(dir, data.join("backups").join("native-first-1700000000000"));
    assert_eq!(files_under(&dir), ["Notes.JSON", "history.json", "remote/devices.json", "remote/fcm-sa.sealed", "remote/keys/a.json", "telegram.json"]);
    assert_eq!(files, 6);
    assert_eq!(std::fs::read(dir.join("telegram.json")).expect("copy"), std::fs::read(data.join("telegram.json")).expect("orig"));
    let marker: Value = serde_json::from_str(&std::fs::read_to_string(data.join(MARKER)).expect("marker")).expect("json");
    assert_eq!(marker["files"], json!(6));
    assert!(!marker.to_string().contains("SECRET"));
    let after: Vec<_> = snapshot(&data).into_iter().filter(|(r, _)| !r.starts_with("backups/native-first-") && r != MARKER).collect();
    assert_eq!(after, before, "the originals are untouched");
}

#[test]
fn the_second_start_copies_nothing() {
    let t = Tmp::new("second");
    let data = t.data();
    seed(&data);
    assert!(matches!(first_backup::run(&data, "1", &os_copy), Ok(Outcome::Done { .. })));
    let calls = AtomicUsize::new(0);
    let counted = |a: &Path, b: &Path| {
        calls.fetch_add(1, Ordering::SeqCst);
        std::fs::copy(a, b)
    };
    assert_eq!(first_backup::run(&data, "2", &counted).expect("second"), Outcome::Already);
    assert_eq!(calls.load(Ordering::SeqCst), 0);
    assert!(!data.join("backups").join("native-first-2").exists());
}

#[test]
fn a_copy_error_midway_stops_keeps_the_originals_and_leaves_no_mark() {
    let t = Tmp::new("midway");
    let data = t.data();
    seed(&data);
    let before = snapshot(&data);
    let calls = AtomicUsize::new(0);
    let flaky = |a: &Path, b: &Path| {
        if calls.fetch_add(1, Ordering::SeqCst) == 2 {
            return Err(io::Error::new(io::ErrorKind::PermissionDenied, "denied"));
        }
        std::fs::copy(a, b)
    };
    let err = first_backup::run(&data, "3", &flaky).expect_err("must fail");
    assert_eq!(err.kind, io::ErrorKind::PermissionDenied);
    assert!(err.file.is_some());
    assert!(!data.join(MARKER).exists());
    assert_eq!(snapshot(&data), before, "nothing new, nothing removed");
    let msg = first_run::backup_message(Locale::En, &data, &err);
    assert!(!msg.contains("SECRET") && !msg.contains("SEALED"));
    assert!(matches!(first_backup::run(&data, "4", &os_copy), Ok(Outcome::Done { .. })), "the next start tries again");
}

#[test]
fn a_full_disk_is_reported_as_such_in_both_languages() {
    let t = Tmp::new("full");
    let data = t.data();
    seed(&data);
    let full = |_: &Path, _: &Path| Err(io::Error::from(io::ErrorKind::StorageFull));
    let err = first_backup::run(&data, "5", &full).expect_err("must fail");
    assert!(err.disk_full());
    assert!(!data.join(MARKER).exists());
    assert!(!data.join("backups").join("native-first-5").exists());
    let en = first_run::backup_message(Locale::En, &data, &err);
    let vi = first_run::backup_message(Locale::Vi, &data, &err);
    assert!(en.contains("disk is full") && en.contains(&*data.to_string_lossy()), "{en}");
    assert!(vi.contains("đầy") && vi.contains(&*data.to_string_lossy()), "{vi}");
}

#[test]
fn a_fresh_install_only_writes_the_mark() {
    let t = Tmp::new("fresh");
    let data = t.data();
    assert_eq!(first_backup::run(&data, "6", &os_copy).expect("fresh"), Outcome::Done { dir: None, files: 0, bytes: 0 });
    assert_eq!(files_under(&data), [MARKER]);
}

#[test]
fn the_backup_runs_after_the_single_instance_check_and_before_anything_else() {
    let boot = std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("src/boot/mod.rs")).expect("boot");
    let body = boot.split("pub fn run()").nth(1).expect("run");
    let at = |needle: &str| body.find(needle).unwrap_or_else(|| panic!("{needle} missing"));
    assert!(at("single::start(") < at("first_run::backup_or_stop("));
    assert!(at("first_run::backup_or_stop(") < at("crash::install("));
    assert!(at("first_run::backup_or_stop(") < at("main_win::run("));
}

#[test]
fn versions_follow_the_shipped_version_file() {
    assert_eq!(single::version(), host_core::channel::version());
    assert_ne!(single::version(), "0.1.0");
    let cfg = host_config_with(&|_| None).expect("config");
    assert_eq!(cfg.version, host_core::channel::version());
}

fn temp_core(t: &Tmp) -> Arc<HostCore> {
    let data = t.data().to_string_lossy().into_owned();
    let get = move |k: &str| match k {
        "CCM_DATA_DIR" => Some(data.clone()),
        "CCM_PORT" => Some("0".to_owned()),
        _ => None,
    };
    facade::prepare(host_config_with(&get).expect("config")).expect("prepare")
}

#[test]
fn the_native_bridge_unseals_what_the_tauri_app_sealed_with_the_same_key() {
    let t = Tmp::new("keychain");
    let store = t.0.join("fake-keyring.json");
    let tauri = Vault::new(Box::new(FileSecrets::new(store.clone())), Box::new(|| None));
    let sealed = tauri.seal("gh-token").expect("seal");
    let core = temp_core(&t);
    assert!(core.bridge().keychain().is_none());
    keychain::install(&core, Box::new(FileSecrets::new(store)), Box::new(|| None));
    let call = |m: &str, p: Value| host_core::hosts::call(&core, None, m, &p).expect("handled");
    assert_eq!(call("keychain.available", json!({})), Ok(json!(true)));
    assert_eq!(call("keychain.unseal", json!({ "sealed": sealed })), Ok(json!("gh-token")));
    let again = call("keychain.seal", json!({ "plain": "tg" })).expect("seal");
    assert_eq!(tauri.unseal(again.as_str().expect("text")), Ok("tg".to_owned()));
    facade::shutdown(&core);
}

#[test]
fn the_tauri_settings_are_imported_once_and_never_while_tauri_runs() {
    let t = Tmp::new("prefs");
    let data = t.data();
    put(&data, "webstorage-export.json", r#"{"local":{"ccm.theme":"dark","ccm.locale":"vi"}}"#);
    let core = temp_core(&t);
    assert_eq!(first_run::import_prefs(&core, true), ImportStep::Waiting);
    assert!(!data.join("prefs.json").exists());
    assert_eq!(first_run::import_prefs(&core, false), ImportStep::Done { added: 2, rejected: 0 });
    assert_eq!(first_run::import_prefs(&core, false), ImportStep::Already);
    let prefs = core.prefs().expect("prefs");
    assert_eq!(prefs.get("ccm.theme").as_deref(), Some("dark"));
    facade::shutdown(&core);
    let doc: Value = serde_json::from_str(&std::fs::read_to_string(data.join("prefs.json")).expect("prefs.json")).expect("json");
    assert_eq!(doc["imported"]["count"], json!(2));
}

#[test]
fn a_value_changed_in_the_native_app_wins_over_the_tauri_one() {
    let t = Tmp::new("kept");
    let data = t.data();
    put(&data, "webstorage-export.json", r#"{"local":{"ccm.theme":"dark","ccm.locale":"vi"}}"#);
    put(&data, "prefs.json", r#"{"format":"orrery-prefs","version":1,"rev":1,"values":{"ccm.theme":"light"},"revs":{"ccm.theme":1}}"#);
    let core = temp_core(&t);
    let prefs = core.prefs().expect("prefs");
    assert_eq!(prefs.get("ccm.theme").as_deref(), Some("light"));
    assert_eq!(first_run::import_prefs(&core, false), ImportStep::Done { added: 1, rejected: 0 });
    assert_eq!(prefs.get("ccm.theme").as_deref(), Some("light"));
    assert_eq!(prefs.get("ccm.locale").as_deref(), Some("vi"));
    facade::shutdown(&core);
}

#[test]
fn the_tauri_webview_folder_follows_the_data_folder_unless_moved() {
    let data = Path::new("/tmp/x/ccm");
    assert_eq!(first_run::legacy_webview_dir(data, None), data.join("shell-webview"));
    assert_eq!(first_run::legacy_webview_dir(data, Some("  ".into())), data.join("shell-webview"));
    assert_eq!(first_run::legacy_webview_dir(data, Some("/w".into())), PathBuf::from("/w"));
    assert_eq!(first_run::LEGACY_PLATFORM, host_core::prefs_boot::Platform::Windows);
}
