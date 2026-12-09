use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;

use core_prefs::{now_ms, BootMode, ImportMode, PrefKey, PrefOp, Prefs, Source};

const KEYS: &str = include_str!("fixtures/keys.txt");

fn tmp(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("core-prefs-fixture-{name}-{}-{}", std::process::id(), now_ms()));
    let _ = fs::remove_dir_all(&d);
    fs::create_dir_all(&d).unwrap();
    d
}

fn value_for(i: usize, key: &str) -> String {
    match key {
        "ccm.workspace.panes" => format!("{{\"tree\":\"{}\"}}", "p".repeat(1_200_000)),
        "ccm.prompts" => serde_json::to_string(&vec!["Sửa lỗi đăng nhập ✓", "日本語のプロンプト", "emoji 🚀 \u{1F9EA}", "quote \" and \\ back"]).unwrap(),
        "ccm.locale" => "vi".into(),
        "ccm.autoSave" => "1".into(),
        "ccm.theme" => "galaxy".into(),
        k if k.starts_with("ccm.promptQueue.") => format!("[{{\"text\":\"việc {i}\"}}]"),
        k if k.starts_with("ccm.diffComments.") => format!("{{\"c\":[\"ghi chú {i}\"]}}"),
        k if k.starts_with("ccm.backup.") => format!("[\"{i}\"]"),
        _ => format!("{{\"i\":{i},\"s\":\"Tiếng Việt có dấu {i}\"}}"),
    }
}

fn entries() -> BTreeMap<String, String> {
    KEYS.lines().map(str::trim).filter(|l| !l.is_empty()).enumerate().map(|(i, k)| (k.to_owned(), value_for(i, k))).collect()
}

#[test]
fn the_fixture_has_every_key_group() {
    let e = entries();
    assert!(e.len() >= 190, "{}", e.len());
    for prefix in ["ccm.promptQueue.", "ccm.diffComments.", "ccm.backup.", "ccm.http.env:"] {
        assert!(e.keys().filter(|k| k.starts_with(prefix)).count() >= 2, "{prefix}");
    }
    for k in ["ccm.resumeSchedule", "ccm.contextWarned", "ccm.clash.ignored", "ccm.office", "ccm.uiGeneration"] {
        assert!(e.contains_key(k), "{k}");
    }
    assert!(e.values().any(|v| v.len() > 1_000_000));
}

#[test]
fn a_real_localstorage_dump_survives_import_and_reopen_byte_for_byte() {
    let dir = tmp("roundtrip");
    let e = entries();
    let p = Prefs::open(&dir).unwrap();
    assert_eq!(p.mode(), BootMode::Import);
    let r = p.import(e.clone(), ImportMode::First).unwrap();
    assert_eq!((r.report.added as usize, r.report.rejected), (e.len(), 0));
    assert!(r.revs.values().all(|&rev| rev == 1));
    drop(p);
    let back = Prefs::open(&dir).unwrap();
    assert_eq!((back.source(), back.mode()), (Source::Main, BootMode::Serve));
    let snap = back.snapshot();
    assert_eq!(snap.values, e);
    assert_eq!(snap.revs.len(), e.len());
    let boot = back.boot_value();
    assert_eq!(boot["mode"], "serve");
    assert_eq!(boot["values"]["ccm.prompts"], e["ccm.prompts"].as_str());
    let _ = fs::remove_dir_all(dir);
}

#[test]
fn typed_keys_decode_like_the_web_stores() {
    let dir = tmp("typed");
    let p = Prefs::open(&dir).unwrap();
    p.import(entries(), ImportMode::First).unwrap();
    assert_eq!(p.get_as(&PrefKey::text("ccm.theme")).as_deref(), Some("galaxy"));
    assert_eq!(p.get_as(&PrefKey::flag("ccm.autoSave")), Some(true));
    let prompts: Option<Vec<String>> = p.get_as(&PrefKey::json("ccm.prompts"));
    assert_eq!(prompts.unwrap()[1], "日本語のプロンプト");
    assert_eq!(p.get_as(&PrefKey::<u32>::json("ccm.theme")), None);
    assert_eq!(p.get_as(&PrefKey::flag("ccm.missing")), None);
    let _ = fs::remove_dir_all(dir);
}

#[test]
fn page_edits_after_the_import_keep_every_other_key() {
    let dir = tmp("edits");
    let e = entries();
    let p = Prefs::open(&dir).unwrap();
    p.import(e.clone(), ImportMode::First).unwrap();
    p.apply(&[PrefOp::Set { key: "ccm.theme".into(), value: "orrery-dark".into() }, PrefOp::Remove { key: "ccm.dust".into() }]).unwrap();
    p.flush().unwrap();
    let snap = Prefs::open(&dir).unwrap().snapshot();
    assert_eq!(snap.values.len(), e.len() - 1);
    assert_eq!(snap.values["ccm.theme"], "orrery-dark");
    assert!(snap.tombstones.contains_key("ccm.dust"));
    assert_eq!((snap.revs["ccm.theme"], snap.revs["ccm.dust"], snap.revs["ccm.locale"]), (2, 2, 1));
    let _ = fs::remove_dir_all(dir);
}
