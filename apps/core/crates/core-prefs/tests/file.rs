use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use core_prefs::{now_ms, BootMode, ImportMode, PrefOp, Prefs, Source, BACKUPS, BAK, FILE, KEEP_IMPORTS, TMP};

fn tmp(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("core-prefs-file-{name}-{}-{}", std::process::id(), now_ms()));
    let _ = fs::remove_dir_all(&d);
    fs::create_dir_all(&d).unwrap();
    d
}

fn set(key: &str, value: &str) -> PrefOp {
    PrefOp::Set { key: key.into(), value: value.into() }
}

fn names(dir: &Path) -> Vec<String> {
    let mut v: Vec<String> = fs::read_dir(dir).unwrap().filter_map(Result::ok).map(|e| e.file_name().to_string_lossy().into_owned()).collect();
    v.sort();
    v
}

fn saved(dir: &Path, pairs: &[(&str, &str)]) {
    let p = Prefs::open(dir).unwrap();
    let ops: Vec<PrefOp> = pairs.iter().map(|(k, v)| set(k, v)).collect();
    p.apply(&ops).unwrap();
    p.flush().unwrap();
}

#[test]
fn a_missing_file_boots_in_import_mode_and_writes_nothing_until_asked() {
    let dir = tmp("missing");
    let p = Prefs::open(&dir).unwrap();
    assert_eq!((p.source(), p.mode(), p.read_only()), (Source::Missing, BootMode::Import, false));
    p.flush().unwrap();
    assert!(!dir.join(FILE).exists());
    let _ = fs::remove_dir_all(dir);
}

#[test]
fn every_write_keeps_the_previous_file_as_bak_and_leaves_no_tmp() {
    let dir = tmp("bak");
    saved(&dir, &[("ccm.a", "1")]);
    saved(&dir, &[("ccm.a", "2")]);
    assert!(!dir.join(TMP).exists());
    let bak: serde_json::Value = serde_json::from_slice(&fs::read(dir.join(BAK)).unwrap()).unwrap();
    assert_eq!(bak["values"]["ccm.a"], "1");
    let p = Prefs::open(&dir).unwrap();
    assert_eq!((p.source(), p.mode(), p.get("ccm.a").as_deref()), (Source::Main, BootMode::Serve, Some("2")));
    let _ = fs::remove_dir_all(dir);
}

#[test]
fn a_corrupt_file_is_moved_aside_and_the_bak_is_used() {
    let dir = tmp("corrupt");
    saved(&dir, &[("ccm.a", "1")]);
    saved(&dir, &[("ccm.b", "2")]);
    fs::write(dir.join(FILE), b"{\"format\":\"orrery-prefs\",\"vers").unwrap();
    let p = Prefs::open(&dir).unwrap();
    assert_eq!((p.source(), p.read_only()), (Source::Backup, false));
    assert_eq!(p.get("ccm.a").as_deref(), Some("1"));
    assert!(names(&dir).iter().any(|n| n.starts_with("prefs.json.corrupt-")));
    p.flush().unwrap();
    assert_eq!(Prefs::open(&dir).unwrap().get("ccm.a").as_deref(), Some("1"));
    let _ = fs::remove_dir_all(dir);
}

#[test]
fn a_corrupt_file_without_bak_starts_empty_and_asks_for_a_new_import() {
    let dir = tmp("corrupt-nobak");
    fs::write(dir.join(FILE), b"not json").unwrap();
    let p = Prefs::open(&dir).unwrap();
    assert_eq!((p.source(), p.mode(), p.read_only()), (Source::Corrupt, BootMode::Import, false));
    let corrupt = names(&dir).into_iter().find(|n| n.starts_with("prefs.json.corrupt-")).unwrap();
    assert_eq!(fs::read(dir.join(corrupt)).unwrap(), b"not json");
    let _ = fs::remove_dir_all(dir);
}

#[test]
fn a_foreign_or_newer_file_is_never_overwritten() {
    for (name, text) in [("foreign", r#"{"format":"other-app","values":{"x":1}}"#), ("newer", r#"{"format":"orrery-prefs","version":9,"values":{}}"#)] {
        let dir = tmp(name);
        fs::write(dir.join(FILE), text).unwrap();
        let p = Prefs::open(&dir).unwrap();
        assert_eq!((p.source(), p.read_only()), (Source::Foreign, true), "{name}");
        p.apply(&[set("ccm.a", "1")]).unwrap();
        p.import(BTreeMap::from([("ccm.b".to_owned(), "2".to_owned())]), ImportMode::First).unwrap();
        p.flush().unwrap();
        p.flush_on_panic(std::time::Duration::from_millis(50)).unwrap();
        assert_eq!(fs::read_to_string(dir.join(FILE)).unwrap(), text, "{name}");
        assert!(!dir.join(BAK).exists() && !dir.join(TMP).exists());
        assert!(!dir.join(BACKUPS).exists());
        assert!(names(&dir).iter().any(|n| n.starts_with("prefs.json.foreign-")));
        assert_eq!(p.get("ccm.a").as_deref(), Some("1"));
        let _ = fs::remove_dir_all(dir);
    }
}

#[test]
fn a_crash_between_tmp_and_rename_recovers_from_tmp() {
    let dir = tmp("tmp");
    saved(&dir, &[("ccm.a", "1")]);
    saved(&dir, &[("ccm.a", "2")]);
    fs::rename(dir.join(FILE), dir.join(TMP)).unwrap();
    let p = Prefs::open(&dir).unwrap();
    assert_eq!((p.source(), p.get("ccm.a").as_deref()), (Source::Backup, Some("2")));
    assert!(p.is_dirty());
    p.flush().unwrap();
    assert_eq!(Prefs::open(&dir).unwrap().source(), Source::Main);
    let _ = fs::remove_dir_all(dir);
}

#[test]
fn the_first_import_writes_a_backup_and_keeps_three() {
    let dir = tmp("imports");
    let folder = dir.join(BACKUPS);
    fs::create_dir_all(&folder).unwrap();
    for stamp in 1..=4u64 {
        fs::write(folder.join(format!("prefs-import-{stamp}.json")), "{}").unwrap();
    }
    let p = Prefs::open(&dir).unwrap();
    let entries = BTreeMap::from([("ccm.a".to_owned(), "1".to_owned())]);
    let r = p.import(entries.clone(), ImportMode::First).unwrap();
    assert_eq!(r.report.added, 1);
    assert!(dir.join(FILE).exists());
    let kept = names(&folder);
    assert_eq!(kept.len(), KEEP_IMPORTS);
    assert!(!kept.contains(&"prefs-import-1.json".to_owned()));
    let newest = kept.iter().max_by_key(|n| n.trim_start_matches("prefs-import-").trim_end_matches(".json").parse::<u64>().unwrap()).unwrap();
    let body: serde_json::Value = serde_json::from_slice(&fs::read(folder.join(newest)).unwrap()).unwrap();
    assert_eq!(body["entries"]["ccm.a"], "1");
    let again = Prefs::open(&dir).unwrap().import(BTreeMap::from([("ccm.a".to_owned(), "other".to_owned())]), ImportMode::First).unwrap();
    assert_eq!((again.report.added, again.report.skipped_existing), (0, 1));
    assert_eq!(names(&folder).len(), KEEP_IMPORTS);
    let _ = fs::remove_dir_all(dir);
}
