use std::path::PathBuf;

use core_prefs::{ops, Doc, PrefKey, PrefOp, Prefs, Source, FILE};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

const NOW: u64 = 1_765_000_000_000;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
struct LegacyPrompt {
    name: String,
    text: String,
    scope: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
struct MruEntry {
    dir: String,
    at: u64,
}

const THEME: PrefKey<String> = PrefKey::text("ccm.theme");
const PROMPTS: PrefKey<Vec<LegacyPrompt>> = PrefKey::json("ccm.prompts");
const MIGRATED: PrefKey<bool> = PrefKey::flag("ccm.prompts.coreMigrated");
const REMINDER: PrefKey<Vec<String>> = PrefKey::json("ccm.backup.tokenReminder");
const MRU: PrefKey<Vec<MruEntry>> = PrefKey::json("ccm.workspace.projectMru");

fn theme() -> String {
    "galaxy".into()
}

fn prompts() -> Vec<LegacyPrompt> {
    vec![
        LegacyPrompt { name: " Review ".into(), text: "Kiểm tra lại code, ghi chú 日本語 ✓ 🚀".into(), scope: "global".into() },
        LegacyPrompt { name: "Ship".into(), text: "Run the tests\nthen push".into(), scope: "/Users/a/proj".into() },
    ]
}

fn reminder() -> Vec<String> {
    vec!["octo".into(), "mona".into()]
}

fn mru() -> Vec<MruEntry> {
    vec![MruEntry { dir: "/Users/a/proj".into(), at: 1_764_999_000_000 }, MruEntry { dir: "C:\\work\\Ứng dụng".into(), at: 1_764_998_000_000 }]
}

fn set(key: &str, value: String) -> PrefOp {
    PrefOp::Set { key: key.into(), value }
}

fn encoded<T: Serialize>(v: &T) -> String {
    serde_json::to_string(v).unwrap()
}

fn written_doc() -> Doc {
    let mut doc = Doc::default();
    let ops = [
        set(THEME.key, theme()),
        set(PROMPTS.key, encoded(&prompts())),
        set(MIGRATED.key, "1".into()),
        set(REMINDER.key, encoded(&reminder())),
        set(MRU.key, encoded(&mru())),
    ];
    let out = ops::apply(&mut doc, &ops, NOW);
    assert!(out.rejected.is_empty());
    doc
}

fn expected() -> Value {
    json!({
        THEME.key: theme(),
        PROMPTS.key: prompts(),
        MIGRATED.key: true,
        REMINDER.key: reminder(),
        MRU.key: mru(),
    })
}

fn golden(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests").join("fixtures").join("roundtrip").join(name)
}

fn check_golden(name: &str, text: &str) {
    let path = golden(name);
    if std::env::var("CORE_PREFS_GOLDEN").as_deref() == Ok("write") {
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(&path, text).unwrap();
    }
    let on_disk = std::fs::read_to_string(&path).unwrap_or_default();
    assert_eq!(on_disk, text, "{} is stale: run with CORE_PREFS_GOLDEN=write", path.display());
}

fn sorted(v: Value) -> Value {
    match v {
        Value::Object(map) => {
            let mut entries: Vec<(String, Value)> = map.into_iter().collect();
            entries.sort_by(|x, y| x.0.cmp(&y.0));
            Value::Object(entries.into_iter().map(|(k, v)| (k, sorted(v))).collect())
        }
        Value::Array(items) => Value::Array(items.into_iter().map(sorted).collect()),
        other => other,
    }
}

fn pretty(v: Value) -> String {
    serde_json::to_string_pretty(&sorted(v)).unwrap()
}

#[test]
fn rust_writes_the_prefs_file_the_web_round_trip_test_reads() {
    check_golden("prefs.json", &pretty(serde_json::to_value(written_doc()).unwrap()));
    check_golden("expected.json", &(pretty(expected()) + "\n"));
}

#[test]
fn golden_text_does_not_depend_on_serde_json_key_order() {
    let a = pretty(json!({"b": {"y": 1, "x": [ {"d": 0, "c": 0} ]}, "a": 2}));
    assert_eq!(a, "{\n  \"a\": 2,\n  \"b\": {\n    \"x\": [\n      {\n        \"c\": 0,\n        \"d\": 0\n      }\n    ],\n    \"y\": 1\n  }\n}");
}

#[test]
fn every_pref_key_reads_back_from_the_golden_file() {
    let on_disk: Value = serde_json::from_str(&std::fs::read_to_string(golden("prefs.json")).unwrap()).unwrap();
    assert_eq!(sorted(on_disk), sorted(serde_json::to_value(written_doc()).unwrap()));
    let dir = std::env::temp_dir().join(format!("core-prefs-roundtrip-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::copy(golden("prefs.json"), dir.join(FILE)).unwrap();
    let prefs = Prefs::open(&dir).unwrap();
    assert_eq!(prefs.source(), Source::Main);
    assert_eq!(prefs.get_as(&THEME), Some(theme()));
    assert_eq!(prefs.get_as(&PROMPTS), Some(prompts()));
    assert_eq!(prefs.get_as(&MIGRATED), Some(true));
    assert_eq!(prefs.get_as(&REMINDER), Some(reminder()));
    assert_eq!(prefs.get_as(&MRU), Some(mru()));
    let _ = std::fs::remove_dir_all(dir);
}
