use std::path::{Path, PathBuf};

use crate::webstorage::{self, Entries};

pub const PREFS_FILES: [&str; 3] = ["prefs.json", "prefs.json.bak", "prefs.json.tmp"];
pub const LEGACY_MARKERS: [&str; 6] = ["shell-webview", "shell.log", "shell-appearance.json", "history.json", "webstorage-export.json", "webstorage-imported"];
pub const REPO_URL: &str = "https://github.com/JLSoft-Together/Orrery";
const LEVELDB_SUB: [&str; 4] = ["EBWebView", "Default", "Local Storage", "leveldb"];

#[path = "prefs_boot_import.rs"]
mod import;
pub use import::{import_entries, import_into, legacy_values, seed_values, ImportStep, LegacyPick, Seed};

#[path = "prefs_boot_backup.rs"]
pub mod backup;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Platform {
    Windows,
    Mac,
}

impl Platform {
    pub const fn current() -> Platform {
        if cfg!(windows) {
            Platform::Windows
        } else {
            Platform::Mac
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Bridge {
    pub tag: String,
    pub version: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BlockReason {
    StoreUnreadable,
    NoKeysFound,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Blocker {
    pub reason: BlockReason,
    pub asset_name: Option<String>,
    pub asset_url: Option<String>,
    pub release_url: String,
}

#[derive(Debug, PartialEq, Eq)]
pub enum BootPlan {
    Ready,
    Fresh,
    Import(Entries),
    Blocked(Blocker),
}

pub struct Probe<'a> {
    pub data_dir: &'a Path,
    pub webview_dir: &'a Path,
    pub origin: &'a str,
    pub platform: Platform,
    pub arch: &'a str,
    pub bridge: &'a Bridge,
}

pub fn leveldb_dir(webview_dir: &Path) -> PathBuf {
    LEVELDB_SUB.iter().fold(webview_dir.to_path_buf(), |p, part| p.join(part))
}

pub fn asset_name(platform: Platform, arch: &str, version: &str) -> Option<String> {
    match platform {
        Platform::Windows => Some(format!("Orrery-Setup-{version}.exe")),
        Platform::Mac if arch == "arm64" || arch == "x64" => Some(format!("Orrery-{version}-{arch}.dmg")),
        Platform::Mac => None,
    }
}

pub fn blocker(reason: BlockReason, platform: Platform, arch: &str, bridge: &Bridge) -> Blocker {
    let asset_name = asset_name(platform, arch, &bridge.version);
    let asset_url = asset_name.as_ref().map(|n| format!("{REPO_URL}/releases/download/{}/{n}", bridge.tag));
    Blocker { reason, asset_name, asset_url, release_url: format!("{REPO_URL}/releases/tag/{}", bridge.tag) }
}

pub fn has_prefs(data_dir: &Path) -> bool {
    PREFS_FILES.iter().any(|f| data_dir.join(f).exists())
}

fn marked(path: &Path) -> bool {
    std::fs::read(path).ok().and_then(|b| serde_json::from_slice::<serde_json::Value>(&b).ok()).is_some_and(|v| v.get("imported").is_some_and(serde_json::Value::is_object))
}

pub fn imported(data_dir: &Path) -> bool {
    PREFS_FILES.iter().any(|f| marked(&data_dir.join(f)))
}

pub fn has_legacy_state(data_dir: &Path, webview_dir: &Path) -> bool {
    webview_dir.exists() || LEGACY_MARKERS.iter().any(|m| data_dir.join(m).exists())
}

fn scratch(data_dir: &Path) -> PathBuf {
    data_dir.join("prefs-boot-scratch").join(std::process::id().to_string())
}

fn read_windows(p: &Probe) -> Option<Entries> {
    if !p.data_dir.join(webstorage::MARKER_FILE).exists() {
        let from_export = std::fs::read_to_string(p.data_dir.join(webstorage::EXPORT_FILE)).ok().and_then(|t| webstorage::read_export(&t)).filter(|m| !m.is_empty());
        if from_export.is_some() {
            return from_export;
        }
    }
    let dir = leveldb_dir(p.webview_dir);
    let scratch = scratch(p.data_dir);
    let exact = webstorage::read_leveldb(&dir, p.origin, &scratch).filter(|m| !m.is_empty());
    exact.or_else(|| webstorage::read_leveldb_loopback(&dir, &scratch).map(|(_, m)| m).filter(|m| !m.is_empty()))
}

pub fn plan(p: &Probe) -> BootPlan {
    if imported(p.data_dir) {
        return BootPlan::Ready;
    }
    if p.platform == Platform::Windows {
        if let Some(entries) = read_windows(p) {
            return BootPlan::Import(entries);
        }
    }
    if !has_legacy_state(p.data_dir, p.webview_dir) {
        return BootPlan::Fresh;
    }
    let reason = match p.platform {
        Platform::Windows => BlockReason::NoKeysFound,
        Platform::Mac => BlockReason::StoreUnreadable,
    };
    BootPlan::Blocked(blocker(reason, p.platform, p.arch, p.bridge))
}

#[cfg(test)]
mod tests {
    use super::*;
    use rusty_leveldb::{Options, DB};

    const ORIGIN: &str = "http://127.0.0.1:4317";

    fn bridge() -> Bridge {
        Bridge { tag: "v5.0.0".into(), version: "4.2.3".into() }
    }

    fn tmp(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("orrery-pb-test-{name}-{}-{}", std::process::id(), crate::config::random_hex(4)));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    fn latin1(s: &str) -> Vec<u8> {
        let mut v = vec![1u8];
        v.extend(s.bytes());
        v
    }

    fn probe<'a>(data: &'a Path, web: &'a Path, platform: Platform, arch: &'a str, bridge: &'a Bridge) -> Probe<'a> {
        Probe { data_dir: data, webview_dir: web, origin: ORIGIN, platform, arch, bridge }
    }

    fn seed_leveldb(web: &Path, origin: &str, pairs: &[(&str, &str)]) {
        let mut db = DB::open(leveldb_dir(web), Options::default()).unwrap();
        for (k, v) in pairs {
            let mut key = format!("_{origin}\0").into_bytes();
            key.extend(latin1(k));
            db.put(&key, &latin1(v)).unwrap();
        }
        db.flush().unwrap();
    }

    #[test]
    fn an_existing_prefs_file_means_ready_and_nothing_is_read() {
        let data = tmp("ready");
        std::fs::write(data.join("prefs.json"), MARKED).unwrap();
        let web = data.join("shell-webview");
        seed_leveldb(&web, ORIGIN, &[("ccm.theme", "dark")]);
        assert_eq!(plan(&probe(&data, &web, Platform::Windows, "x64", &bridge())), BootPlan::Ready);
        let _ = std::fs::remove_dir_all(data);
    }

    const MARKED: &str = r#"{"format":"orrery-prefs","version":1,"imported":{"from":"localStorage","at":"2026-12-18T00:00:00.000Z","count":1},"values":{}}"#;
    const UNMARKED: &str = r#"{"format":"orrery-prefs","version":1,"rev":3,"values":{"ccm.rail.tree":"x"}}"#;

    #[test]
    fn a_prefs_file_the_native_app_wrote_before_any_import_still_imports() {
        let data = tmp("unmarked");
        std::fs::write(data.join("prefs.json"), UNMARKED).unwrap();
        let web = data.join("shell-webview");
        seed_leveldb(&web, ORIGIN, &[("ccm.theme", "dark")]);
        let BootPlan::Import(got) = plan(&probe(&data, &web, Platform::Windows, "x64", &bridge())) else { panic!("expected import") };
        assert_eq!(got["ccm.theme"], "dark");
        assert_eq!(std::fs::read_to_string(data.join("prefs.json")).unwrap(), UNMARKED);
        let _ = std::fs::remove_dir_all(data);
    }

    #[test]
    fn the_import_mark_in_the_backup_copy_counts_and_junk_does_not() {
        let data = tmp("marks");
        assert!(!imported(&data));
        std::fs::write(data.join("prefs.json"), "{not json").unwrap();
        assert!(!imported(&data));
        std::fs::write(data.join("prefs.json.bak"), MARKED).unwrap();
        assert!(imported(&data));
        assert_eq!(std::fs::read_to_string(data.join("prefs.json")).unwrap(), "{not json");
        let _ = std::fs::remove_dir_all(data);
    }

    #[test]
    fn a_missing_or_empty_data_dir_is_a_fresh_install() {
        let data = tmp("fresh");
        let web = data.join("shell-webview");
        for platform in [Platform::Windows, Platform::Mac] {
            assert_eq!(plan(&probe(&data, &web, platform, "arm64", &bridge())), BootPlan::Fresh);
        }
        std::fs::create_dir_all(data.join("backups")).unwrap();
        assert_eq!(plan(&probe(&data, &web, Platform::Mac, "arm64", &bridge())), BootPlan::Fresh);
        assert!(!data.join("prefs.json").exists());
        let _ = std::fs::remove_dir_all(data);
    }

    #[test]
    fn windows_imports_ccm_keys_from_the_webview_leveldb_without_writing_prefs() {
        let data = tmp("win");
        let web = data.join("shell-webview");
        seed_leveldb(&web, ORIGIN, &[("ccm.theme", "dark"), ("ccm.locale", "vi"), ("other", "x")]);
        let BootPlan::Import(got) = plan(&probe(&data, &web, Platform::Windows, "x64", &bridge())) else { panic!("expected import") };
        assert_eq!(got.len(), 2);
        assert_eq!(got["ccm.theme"], "dark");
        assert!(!data.join("prefs.json").exists());
        assert!(!data.join("prefs-boot-scratch").join(std::process::id().to_string()).exists());
        let _ = std::fs::remove_dir_all(data);
    }

    #[test]
    fn windows_falls_back_to_a_loopback_origin_with_another_port() {
        let data = tmp("win-port");
        let web = data.join("shell-webview");
        seed_leveldb(&web, "http://127.0.0.1:5123", &[("ccm.a", "1")]);
        let BootPlan::Import(got) = plan(&probe(&data, &web, Platform::Windows, "x64", &bridge())) else { panic!("expected import") };
        assert_eq!(got["ccm.a"], "1");
        let _ = std::fs::remove_dir_all(data);
    }

    #[test]
    fn windows_export_file_is_used_when_present() {
        let data = tmp("win-export");
        let web = data.join("shell-webview");
        std::fs::write(data.join(webstorage::EXPORT_FILE), r#"{"local":{"ccm.a":"1"}}"#).unwrap();
        assert!(matches!(plan(&probe(&data, &web, Platform::Windows, "x64", &bridge())), BootPlan::Import(m) if m.len() == 1));
        let _ = std::fs::remove_dir_all(data);
    }

    #[test]
    fn windows_skips_an_export_that_was_already_imported() {
        let data = tmp("win-export-done");
        let web = data.join("shell-webview");
        std::fs::write(data.join(webstorage::EXPORT_FILE), r#"{"local":{"ccm.a":"old"}}"#).unwrap();
        webstorage::mark_done(&data);
        seed_leveldb(&web, "http://127.0.0.1:4317", &[("ccm.a", "new")]);
        let BootPlan::Import(got) = plan(&probe(&data, &web, Platform::Windows, "x64", &bridge())) else { panic!("expected import") };
        assert_eq!(got["ccm.a"], "new");
        let _ = std::fs::remove_dir_all(data);
    }

    #[test]
    fn windows_without_readable_keys_is_blocked_with_the_exe_asset() {
        let data = tmp("win-block");
        let web = data.join("shell-webview");
        std::fs::create_dir_all(&web).unwrap();
        let BootPlan::Blocked(b) = plan(&probe(&data, &web, Platform::Windows, "x64", &bridge())) else { panic!("expected block") };
        assert_eq!(b.reason, BlockReason::NoKeysFound);
        assert_eq!(b.asset_name.as_deref(), Some("Orrery-Setup-4.2.3.exe"));
        assert_eq!(b.asset_url.as_deref(), Some("https://github.com/JLSoft-Together/Orrery/releases/download/v5.0.0/Orrery-Setup-4.2.3.exe"));
        assert_eq!(b.release_url, "https://github.com/JLSoft-Together/Orrery/releases/tag/v5.0.0");
        assert!(!data.join("prefs.json").exists());
        let _ = std::fs::remove_dir_all(data);
    }

    #[test]
    fn mac_with_legacy_data_but_no_prefs_is_blocked_per_arch_and_writes_nothing() {
        let data = tmp("mac");
        std::fs::write(data.join("shell.log"), "x").unwrap();
        let web = data.join("shell-webview");
        for (arch, name) in [("arm64", "Orrery-4.2.3-arm64.dmg"), ("x64", "Orrery-4.2.3-x64.dmg")] {
            let BootPlan::Blocked(b) = plan(&probe(&data, &web, Platform::Mac, arch, &bridge())) else { panic!("expected block") };
            assert_eq!(b.reason, BlockReason::StoreUnreadable);
            assert_eq!(b.asset_name.as_deref(), Some(name));
            assert!(b.asset_url.unwrap().ends_with(name));
        }
        let BootPlan::Blocked(b) = plan(&probe(&data, &web, Platform::Mac, "riscv", &bridge())) else { panic!("expected block") };
        assert!(b.asset_url.is_none());
        assert!(b.release_url.ends_with("/v5.0.0"));
        assert!(!data.join("prefs.json").exists());
        let mut names: Vec<_> = std::fs::read_dir(&data).unwrap().map(|e| e.unwrap().file_name()).collect();
        names.sort();
        assert_eq!(names, ["shell.log"]);
        let _ = std::fs::remove_dir_all(data);
    }

    #[test]
    fn asset_names_follow_the_bridge_pattern() {
        assert_eq!(asset_name(Platform::Windows, "arm64", "4.2.0").as_deref(), Some("Orrery-Setup-4.2.0.exe"));
        assert_eq!(asset_name(Platform::Mac, "x64", "4.2.0").as_deref(), Some("Orrery-4.2.0-x64.dmg"));
        assert!(asset_name(Platform::Mac, "x86", "4.2.0").is_none());
    }

    #[test]
    fn real_local_storage_fixture_is_read_when_provided() {
        let Some(dir) = std::env::var_os("ORRERY_TEST_LOCAL_STORAGE").map(PathBuf::from) else { return };
        let root = tmp("real");
        let got = webstorage::read_leveldb_loopback(&dir, &root.join("scratch"));
        let (origin, entries) = got.expect("fixture readable");
        assert!(origin.starts_with("http://127.0.0.1:"));
        assert!(!entries.is_empty());
        assert!(entries.keys().all(|k| k.starts_with("ccm.")));
        let _ = std::fs::remove_dir_all(root);
    }
}
