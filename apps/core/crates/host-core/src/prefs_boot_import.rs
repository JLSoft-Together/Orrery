use core_prefs::{ImportMode, Prefs};

use super::{imported, plan, BootPlan, Probe};
use crate::webstorage::Entries;

#[derive(Debug, PartialEq, Eq)]
pub enum ImportStep {
    Already,
    Waiting,
    ReadOnly,
    Nothing,
    Done { added: u32, rejected: u32 },
    Failed(String),
}

pub fn import_into(prefs: &Prefs, p: &Probe, legacy_running: bool) -> ImportStep {
    if imported(p.data_dir) {
        return ImportStep::Already;
    }
    if legacy_running {
        return ImportStep::Waiting;
    }
    if prefs.read_only() {
        return ImportStep::ReadOnly;
    }
    match plan(p) {
        BootPlan::Ready => ImportStep::Already,
        BootPlan::Fresh | BootPlan::Blocked(_) => ImportStep::Nothing,
        BootPlan::Import(entries) => match prefs.import(entries, ImportMode::First) {
            Ok(r) => ImportStep::Done { added: r.report.added, rejected: r.report.rejected },
            Err(e) => ImportStep::Failed(e.to_string()),
        },
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum Seed {
    Values(Entries),
    Nothing,
    Later,
}

fn stored_values(p: &Probe) -> Seed {
    Seed::Values(core_prefs::load(p.data_dir).doc.values)
}

pub fn seed_values(p: &Probe, legacy_running: bool) -> Seed {
    if imported(p.data_dir) {
        return stored_values(p);
    }
    if legacy_running {
        return Seed::Later;
    }
    match plan(p) {
        BootPlan::Ready => stored_values(p),
        BootPlan::Import(entries) => Seed::Values(entries),
        BootPlan::Fresh => Seed::Nothing,
        BootPlan::Blocked(_) => Seed::Later,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::prefs_boot::{leveldb_dir, Bridge, Platform, Probe};
    use rusty_leveldb::{Options, DB};
    use std::path::{Path, PathBuf};

    const ORIGIN: &str = "http://127.0.0.1:4317";

    fn tmp(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("orrery-pbi-test-{name}-{}-{}", std::process::id(), crate::config::random_hex(4)));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    fn latin1(s: &str) -> Vec<u8> {
        let mut v = vec![1u8];
        v.extend(s.bytes());
        v
    }

    fn seed(web: &Path, pairs: &[(&str, &str)]) {
        let mut db = DB::open(leveldb_dir(web), Options::default()).unwrap();
        for (k, v) in pairs {
            let mut key = format!("_{ORIGIN}\0").into_bytes();
            key.extend(latin1(k));
            db.put(&key, &latin1(v)).unwrap();
        }
        db.flush().unwrap();
    }

    fn bridge() -> Bridge {
        Bridge { tag: "v5.0.0".into(), version: "4.2.0".into() }
    }

    fn run(data: &Path, legacy: bool) -> ImportStep {
        let prefs = Prefs::open(data).unwrap();
        let web = data.join("shell-webview");
        let b = bridge();
        let probe = Probe { data_dir: data, webview_dir: &web, origin: ORIGIN, platform: Platform::Windows, arch: "x64", bridge: &b };
        let step = import_into(&prefs, &probe, legacy);
        prefs.flush().unwrap();
        step
    }

    fn import_backups(data: &Path) -> usize {
        std::fs::read_dir(data.join("backups")).map(|r| r.filter_map(Result::ok).filter(|e| e.file_name().to_string_lossy().starts_with("prefs-import-")).count()).unwrap_or(0)
    }

    fn doc(data: &Path) -> serde_json::Value {
        serde_json::from_str(&std::fs::read_to_string(data.join("prefs.json")).unwrap()).unwrap()
    }

    #[test]
    fn the_first_run_imports_every_ccm_key_once_and_marks_it() {
        let data = tmp("first");
        seed(&data.join("shell-webview"), &[("ccm.theme", "dark"), ("ccm.locale", "vi")]);
        assert_eq!(run(&data, false), ImportStep::Done { added: 2, rejected: 0 });
        let d = doc(&data);
        assert_eq!(d["values"]["ccm.theme"], "dark");
        assert_eq!(d["imported"]["count"], 2);
        assert_eq!(import_backups(&data), 1);
        assert!(crate::prefs_boot::imported(&data));
        assert_eq!(run(&data, false), ImportStep::Already);
        assert_eq!(import_backups(&data), 1);
        let _ = std::fs::remove_dir_all(data);
    }

    #[test]
    fn a_prefs_file_the_native_app_already_wrote_keeps_its_keys_and_gains_the_rest() {
        let data = tmp("unmarked");
        {
            let prefs = Prefs::open(&data).unwrap();
            prefs.apply(&[core_prefs::PrefOp::Set { key: "ccm.rail.tree".into(), value: "native".into() }]).unwrap();
            prefs.flush().unwrap();
        }
        seed(&data.join("shell-webview"), &[("ccm.rail.tree", "old"), ("ccm.theme", "dark")]);
        assert_eq!(run(&data, false), ImportStep::Done { added: 1, rejected: 0 });
        let d = doc(&data);
        assert_eq!(d["values"]["ccm.rail.tree"], "native");
        assert_eq!(d["values"]["ccm.theme"], "dark");
        assert!(d["imported"].is_object());
        let _ = std::fs::remove_dir_all(data);
    }

    #[test]
    fn nothing_is_read_or_written_while_the_tauri_app_still_runs() {
        let data = tmp("legacy");
        seed(&data.join("shell-webview"), &[("ccm.theme", "dark")]);
        assert_eq!(run(&data, true), ImportStep::Waiting);
        assert!(!data.join("prefs.json").exists());
        assert_eq!(import_backups(&data), 0);
        assert_eq!(run(&data, false), ImportStep::Done { added: 1, rejected: 0 });
        let _ = std::fs::remove_dir_all(data);
    }

    #[test]
    fn a_failed_backup_leaves_no_mark_so_the_next_start_retries() {
        let data = tmp("fail");
        seed(&data.join("shell-webview"), &[("ccm.theme", "dark")]);
        std::fs::write(data.join("backups"), b"in the way").unwrap();
        assert!(matches!(run(&data, false), ImportStep::Failed(_)));
        assert!(!crate::prefs_boot::imported(&data));
        std::fs::remove_file(data.join("backups")).unwrap();
        assert_eq!(run(&data, false), ImportStep::Done { added: 1, rejected: 0 });
        let _ = std::fs::remove_dir_all(data);
    }

    #[test]
    fn without_a_webview_store_nothing_is_written() {
        let data = tmp("fresh");
        assert_eq!(run(&data, false), ImportStep::Nothing);
        assert!(!data.join("prefs.json").exists());
        std::fs::write(data.join("history.json"), "{}").unwrap();
        assert_eq!(run(&data, false), ImportStep::Nothing);
        assert!(!crate::prefs_boot::imported(&data));
        let _ = std::fs::remove_dir_all(data);
    }

    fn seed_of(data: &Path, legacy: bool) -> Seed {
        let web = data.join("shell-webview");
        let b = bridge();
        seed_values(&Probe { data_dir: data, webview_dir: &web, origin: ORIGIN, platform: Platform::Windows, arch: "x64", bridge: &b }, legacy)
    }

    #[test]
    fn the_seed_reads_the_legacy_store_before_the_import_and_prefs_after_it_without_writing() {
        let data = tmp("seed");
        seed(&data.join("shell-webview"), &[("ccm.locale", "vi"), ("ccm.tourDone", "1")]);
        assert_eq!(seed_of(&data, true), Seed::Later);
        let Seed::Values(before) = seed_of(&data, false) else { panic!("expected values") };
        assert_eq!(before["ccm.locale"], "vi");
        assert!(!data.join("prefs.json").exists());
        assert_eq!(run(&data, false), ImportStep::Done { added: 2, rejected: 0 });
        let Seed::Values(after) = seed_of(&data, true) else { panic!("expected values") };
        assert_eq!(after["ccm.tourDone"], "1");
        assert_eq!(after.len(), 2);
        let _ = std::fs::remove_dir_all(data);
    }

    #[test]
    fn the_seed_is_nothing_on_a_fresh_install_and_later_when_the_store_is_unreadable() {
        let data = tmp("seed-fresh");
        assert_eq!(seed_of(&data, false), Seed::Nothing);
        std::fs::create_dir_all(data.join("shell-webview")).unwrap();
        assert_eq!(seed_of(&data, false), Seed::Later);
        let _ = std::fs::remove_dir_all(data);
    }

    #[test]
    fn a_read_only_prefs_file_is_left_alone() {
        let data = tmp("foreign");
        std::fs::write(data.join("prefs.json"), r#"{"format":"orrery-prefs","version":99}"#).unwrap();
        seed(&data.join("shell-webview"), &[("ccm.theme", "dark")]);
        assert_eq!(run(&data, false), ImportStep::ReadOnly);
        assert_eq!(import_backups(&data), 0);
        let _ = std::fs::remove_dir_all(data);
    }
}
