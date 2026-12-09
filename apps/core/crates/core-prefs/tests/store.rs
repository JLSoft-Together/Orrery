use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;

use core_prefs::{BootMode, ImportMode, PrefKey, PrefOp, Prefs, Source, BACKUPS, BAK, FILE, IMPORT_PREFIX, KEEP_IMPORTS, TMP};

fn tmp(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("core-prefs-it-{name}-{}-{}", std::process::id(), core_prefs::now_ms()));
    let _ = fs::remove_dir_all(&d);
    fs::create_dir_all(&d).unwrap();
    d
}

fn set(key: &str, value: &str) -> PrefOp {
    PrefOp::Set { key: key.into(), value: value.into() }
}

fn fixture() -> BTreeMap<String, String> {
    let keys = include_str!("fixtures/keys.txt");
    let mut out = BTreeMap::new();
    for (i, key) in keys.lines().filter(|l| !l.is_empty()).enumerate() {
        let value = match i % 4 {
            0 => format!("{{\"n\":{i},\"tên\":\"Việt ✓ 日本\"}}"),
            1 => "1".to_owned(),
            2 => format!("v{i}"),
            _ => String::new(),
        };
        out.insert(key.to_owned(), value);
    }
    out.insert("ccm.workspace.panes".into(), format!("{{\"big\":\"{}\"}}", "ồ".repeat(600_000)));
    out
}

#[test]
fn a_real_key_set_round_trips_through_the_file() {
    let dir = tmp("fixture");
    let entries = fixture();
    assert!(entries.len() >= 190, "{}", entries.len());
    assert!(entries["ccm.workspace.panes"].len() > 1024 * 1024);
    for prefix in ["ccm.promptQueue.", "ccm.diffComments.", "ccm.backup.", "ccm.http.env:"] {
        assert!(entries.keys().any(|k| k.starts_with(prefix) && k.len() > prefix.len()), "{prefix}");
    }
    let prefs = Prefs::open(&dir).unwrap();
    assert_eq!(prefs.mode(), BootMode::Import);
    let got = prefs.import(entries.clone(), ImportMode::First).unwrap();
    assert_eq!(got.report.added as usize, entries.len());
    assert!(got.rejected.is_empty());
    assert_eq!(got.revs.len(), entries.len());
    let back = Prefs::open(&dir).unwrap();
    assert_eq!(back.source(), Source::Main);
    assert_eq!(back.mode(), BootMode::Serve);
    assert_eq!(back.snapshot().values, entries);
    let _ = fs::remove_dir_all(dir);
}

#[test]
fn first_import_keeps_a_backup_and_only_the_last_three() {
    let dir = tmp("backups");
    for i in 0..5u64 {
        fs::create_dir_all(dir.join(BACKUPS)).unwrap();
        fs::write(dir.join(BACKUPS).join(format!("{IMPORT_PREFIX}{i}.json")), "{}").unwrap();
    }
    let prefs = Prefs::open(&dir).unwrap();
    prefs.import(BTreeMap::from([("ccm.a".to_owned(), "1".to_owned())]), ImportMode::First).unwrap();
    let names: Vec<String> = fs::read_dir(dir.join(BACKUPS)).unwrap().map(|e| e.unwrap().file_name().to_string_lossy().into_owned()).collect();
    assert_eq!(names.len(), KEEP_IMPORTS);
    let newest = names.iter().max_by_key(|n| n.trim_start_matches(IMPORT_PREFIX).trim_end_matches(".json").parse::<u64>().unwrap()).unwrap();
    assert!(fs::read_to_string(dir.join(BACKUPS).join(newest)).unwrap().contains("\"ccm.a\":\"1\""));
    let second = prefs.import(BTreeMap::from([("ccm.a".to_owned(), "2".to_owned()), ("ccm.b".to_owned(), "1".to_owned())]), ImportMode::First).unwrap();
    assert_eq!((second.report.added, second.report.skipped_existing), (1, 1));
    assert_eq!(prefs.get("ccm.a").as_deref(), Some("1"));
    let _ = fs::remove_dir_all(dir);
}

#[test]
fn a_corrupt_file_moves_aside_and_the_backup_opens() {
    let dir = tmp("corrupt");
    let prefs = Prefs::open(&dir).unwrap();
    prefs.apply(&[set("ccm.a", "1")]).unwrap();
    prefs.flush().unwrap();
    prefs.apply(&[set("ccm.a", "2")]).unwrap();
    prefs.flush().unwrap();
    drop(prefs);
    fs::write(dir.join(FILE), "{\"format\":\"orrery-prefs\",\"vers").unwrap();
    let back = Prefs::open(&dir).unwrap();
    assert_eq!(back.source(), Source::Backup);
    assert_eq!(back.get("ccm.a").as_deref(), Some("1"));
    assert!(!back.read_only());
    let moved = fs::read_dir(&dir).unwrap().filter(|e| e.as_ref().unwrap().file_name().to_string_lossy().starts_with("prefs.json.corrupt-")).count();
    assert_eq!(moved, 1);
    back.flush().unwrap();
    assert_eq!(Prefs::open(&dir).unwrap().source(), Source::Main);
    let _ = fs::remove_dir_all(dir);
}

#[test]
fn a_corrupt_file_without_backup_asks_the_page_to_import_again() {
    let dir = tmp("corrupt-empty");
    fs::write(dir.join(FILE), "not json").unwrap();
    let prefs = Prefs::open(&dir).unwrap();
    assert_eq!(prefs.source(), Source::Corrupt);
    assert_eq!(prefs.mode(), BootMode::Import);
    let _ = fs::remove_dir_all(dir);
}

#[test]
fn a_newer_or_foreign_file_is_never_overwritten() {
    for text in [r#"{"format":"orrery-prefs","version":9,"values":{"ccm.a":"1"}}"#, r#"{"format":"other","version":1}"#, "[1,2]"] {
        let dir = tmp("foreign");
        fs::write(dir.join(FILE), text).unwrap();
        let prefs = Prefs::open(&dir).unwrap();
        prefs.apply(&[set("ccm.b", "2")]).unwrap();
        prefs.flush().unwrap();
        prefs.import(BTreeMap::from([("ccm.c".to_owned(), "3".to_owned())]), ImportMode::First).unwrap();
        assert_eq!(fs::read_to_string(dir.join(FILE)).unwrap(), text);
        if text.starts_with('{') {
            assert!(prefs.read_only());
            assert_eq!(prefs.get("ccm.b").as_deref(), Some("2"));
        }
        let _ = fs::remove_dir_all(dir);
    }
}

#[test]
fn version_one_loads_and_unknown_keys_and_fields_stay() {
    let dir = tmp("v1");
    let text = r#"{"format":"orrery-prefs","version":1,"rev":7,"updatedAt":"2026-12-09T10:00:00.000Z","values":{"ccm.zzz.future":"keep","ccm.theme":"galaxy"},"revs":{"ccm.theme":3},"tombstones":{},"extraField":[1]}"#;
    fs::write(dir.join(FILE), text).unwrap();
    let prefs = Prefs::open(&dir).unwrap();
    assert_eq!(prefs.rev(), 7);
    assert_eq!(prefs.key_rev("ccm.theme"), 3);
    prefs.apply(&[set("ccm.theme", "orrery-dark")]).unwrap();
    prefs.flush().unwrap();
    let raw: serde_json::Value = serde_json::from_str(&fs::read_to_string(dir.join(FILE)).unwrap()).unwrap();
    assert_eq!(raw["values"]["ccm.zzz.future"], "keep");
    assert_eq!(raw["extraField"], serde_json::json!([1]));
    assert_eq!(raw["rev"], 8);
    assert_eq!(raw["revs"]["ccm.theme"], 8);
    assert!(dir.join(BAK).exists());
    let _ = fs::remove_dir_all(dir);
}

#[test]
fn a_crash_between_renames_recovers_the_written_copy() {
    let dir = tmp("crash");
    let prefs = Prefs::open(&dir).unwrap();
    prefs.apply(&[set("ccm.a", "1")]).unwrap();
    prefs.flush().unwrap();
    prefs.apply(&[set("ccm.a", "2")]).unwrap();
    prefs.flush().unwrap();
    drop(prefs);
    fs::rename(dir.join(FILE), dir.join(TMP)).unwrap();
    let back = Prefs::open(&dir).unwrap();
    assert_eq!(back.get("ccm.a").as_deref(), Some("2"));
    assert!(back.is_dirty());
    let _ = fs::remove_dir_all(dir);
}

#[test]
fn an_unreadable_file_is_left_alone() {
    let dir = tmp("unreadable");
    fs::create_dir_all(dir.join(FILE)).unwrap();
    let prefs = Prefs::open(&dir).unwrap();
    assert_eq!(prefs.source(), Source::Unreadable);
    prefs.apply(&[set("ccm.a", "1")]).unwrap();
    prefs.flush().unwrap();
    assert!(dir.join(FILE).is_dir());
    let _ = fs::remove_dir_all(dir);
}

#[test]
fn typed_reads_follow_the_store_decoders() {
    let dir = tmp("typed");
    let prefs = Prefs::open(&dir).unwrap();
    prefs.apply(&[set("ccm.theme", "galaxy"), set("ccm.stars", "1"), set("ccm.panels", "[\"a\",\"b\"]"), set("ccm.bad", "{")]).unwrap();
    assert_eq!(prefs.get_as(&PrefKey::text("ccm.theme")).as_deref(), Some("galaxy"));
    assert_eq!(prefs.get_as(&PrefKey::flag("ccm.stars")), Some(true));
    assert_eq!(prefs.get_as(&PrefKey::<Vec<String>>::json("ccm.panels")), Some(vec!["a".to_owned(), "b".to_owned()]));
    assert_eq!(prefs.get_as(&PrefKey::<Vec<String>>::json("ccm.bad")), None);
    assert_eq!(prefs.get_as(&PrefKey::text("ccm.none")), None);
    let _ = fs::remove_dir_all(dir);
}

#[test]
fn the_boot_value_carries_mode_values_revs_and_tombstones() {
    let dir = tmp("boot");
    let prefs = Prefs::open(&dir).unwrap();
    assert_eq!(prefs.boot_value()["mode"], "import");
    prefs.apply(&[set("ccm.a", "1"), set("ccm.b", "2")]).unwrap();
    prefs.apply(&[PrefOp::Remove { key: "ccm.b".into() }]).unwrap();
    let v = prefs.boot_value();
    assert_eq!(v["mode"], "serve");
    assert_eq!(v["apiVersion"], 1);
    assert_eq!(v["values"]["ccm.a"], "1");
    assert_eq!(v["revs"]["ccm.b"], 2);
    assert!(v["tombstones"]["ccm.b"].is_string());
    let _ = fs::remove_dir_all(dir);
}
