mod golden_fns;

use std::collections::BTreeMap;
use std::path::PathBuf;

use golden_fns::bless::{bless, write_case, BlessOpts};
use golden_fns::lock::{actual_lock, lock_problems, read_lock, sha256_hex, CHANGES_FILE, LOCK_FILE};
use golden_fns::runner::{overlaps, parse_path, run_case, walk, Tally, Verdict};
use serde_json::Value;

fn golden_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests").join("golden")
}

#[test]
fn golden_cases_match_web() {
    let mut files = Vec::new();
    walk(&golden_dir(), &mut files);
    files.sort();
    assert!(!files.is_empty(), "no golden cases");
    let only = std::env::var("GOLDEN_MODULE").ok();
    let mut tally: BTreeMap<String, Tally> = BTreeMap::new();
    let mut failures = Vec::new();
    for file in &files {
        let text = std::fs::read_to_string(file).unwrap();
        let case: Value = serde_json::from_str(&text).unwrap_or_else(|e| panic!("{}: {e}", file.display()));
        if case["format"] != "orrery-golden/1" {
            continue;
        }
        let module = case["module"].as_str().unwrap_or("?").to_string();
        if only.as_deref().is_some_and(|m| m != module) {
            continue;
        }
        let name = file.strip_prefix(golden_dir()).unwrap_or(file).display().to_string();
        let t = tally.entry(module).or_default();
        match run_case(&case) {
            Verdict::Skip => t.skipped += 1,
            Verdict::Pass { observed } => {
                t.run += 1;
                t.observed += observed.len();
                for o in observed {
                    eprintln!("observed {name}: {o}");
                }
            }
            Verdict::Fail(lines) => {
                t.run += 1;
                failures.push(format!("{name}:\n  {}", lines.join("\n  ")));
            }
        }
    }
    for (m, t) in &tally {
        eprintln!("golden {m}: run {} skipped {} observed {}", t.run, t.skipped, t.observed);
        if t.run > 0 && t.skipped > 0 {
            failures.push(format!("{m}: {} case(s) with no Rust dispatch while the module is ported", t.skipped));
        }
    }
    assert!(failures.is_empty(), "{} golden failure(s):\n{}", failures.len(), failures.join("\n"));
}

#[test]
fn asserted_paths_gate_only_their_subtree() {
    let a = parse_path("rows[0].edges[1].color").unwrap();
    assert!(overlaps(&parse_path("rows[0].edges[1].color").unwrap(), &a));
    assert!(overlaps(&parse_path("rows").unwrap(), &a));
    assert!(!overlaps(&parse_path("rows[1].lane").unwrap(), &a));
    assert!(overlaps(&parse_path("[3].id").unwrap(), &parse_path("[].id").unwrap()));
    assert!(parse_path("$").is_none());
}

#[test]
fn la_offset_follows_dst() {
    use golden_fns::support::{parse_iso_ms, tz_offset_min};
    let at = |s: &str| tz_offset_min("America/Los_Angeles", parse_iso_ms(s).unwrap());
    assert_eq!(at("2026-12-09T10:00:00.000Z"), -480);
    assert_eq!(at("2026-07-01T00:00:00.000Z"), -420);
    assert_eq!(at("2026-03-08T09:59:59.000Z"), -480);
    assert_eq!(at("2026-03-08T10:00:00.000Z"), -420);
    assert_eq!(at("2026-11-01T08:59:59.000Z"), -420);
    assert_eq!(at("2026-11-01T09:00:00.000Z"), -480);
    assert_eq!(tz_offset_min("Asia/Ho_Chi_Minh", 0), 420);
}

#[test]
fn sha256_matches_known_vectors() {
    assert_eq!(sha256_hex(b""), "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855");
    assert_eq!(sha256_hex(b"abc"), "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad");
    let long = "a".repeat(1000);
    assert_eq!(sha256_hex(long.as_bytes()), "41edece42d63e8d9bf515a9ba6932e1c20cbc9f5a5d134645adb5db1b9737ea3");
}

#[test]
fn golden_lock() {
    let problems = lock_problems(&golden_dir());
    assert!(problems.is_empty(), "golden.lock does not match the case files (edited by hand?): use `node scripts/golden-export.mjs --accept <module> --reason ...`\n{}", problems.join("\n"));
}

#[test]
fn every_lock_entry_counts_its_cases() {
    let lock = read_lock(&golden_dir()).unwrap();
    let have = actual_lock(&golden_dir());
    assert_eq!(lock.len(), have.len());
    assert!(lock.values().all(|m| m.cases > 0 && m.hash.starts_with("sha256:")));
}

#[test]
fn writer_reproduces_the_exporter_format() {
    let mut files = Vec::new();
    walk(&golden_dir(), &mut files);
    files.sort();
    let mut bad = Vec::new();
    for f in &files {
        let text = std::fs::read_to_string(f).unwrap();
        let v: Value = serde_json::from_str(&text).unwrap();
        let again = write_case(&v);
        let same_number = |a: &str, b: &str| {
            let tail = |s: &str| s.trim().trim_end_matches(',').rsplit(' ').next().and_then(|n| n.parse::<f64>().ok());
            matches!((tail(a), tail(b)), (Some(x), Some(y)) if (x - y).abs() <= 1e-12 * x.abs().max(1.0))
        };
        let equal = text.lines().count() == again.lines().count() && text.lines().zip(again.lines()).all(|(a, b)| a == b || same_number(a, b));
        if v["source"] != "handwritten" && !equal {
            let at = text.lines().zip(again.lines()).position(|(a, b)| a != b).unwrap_or(0);
            let cut = |s: &str| s.lines().nth(at).unwrap_or("").chars().take(100).collect::<String>();
            bad.push(format!("{} line {}: {:?} vs {:?}", f.strip_prefix(golden_dir()).unwrap_or(f).display(), at + 1, cut(&text), cut(&again)));
        }
    }
    assert!(bad.is_empty(), "{} file(s) not byte-equal after re-write, first: {:#?}", bad.len(), bad.iter().take(4).collect::<Vec<_>>());
}

fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("orrery-golden-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn copy_module(module: &str, to: &std::path::Path) {
    let dst = to.join(module);
    std::fs::create_dir_all(&dst).unwrap();
    for e in std::fs::read_dir(golden_dir().join(module)).unwrap().flatten() {
        std::fs::copy(e.path(), dst.join(e.file_name())).unwrap();
    }
    std::fs::copy(golden_dir().join(LOCK_FILE), to.join(LOCK_FILE)).unwrap();
}

#[test]
fn bless_rewrites_only_the_failing_case_and_logs_it() {
    let root = scratch("bless");
    copy_module("tab_strip", &root);
    let file = std::fs::read_dir(root.join("tab_strip")).unwrap().flatten().map(|e| e.path()).min().unwrap();
    let original = std::fs::read_to_string(&file).unwrap();
    let mut case: Value = serde_json::from_str(&original).unwrap();
    if let Some(steps) = case.get_mut("steps").and_then(Value::as_array_mut) {
        steps[0]["output"] = serde_json::json!("tampered");
    } else {
        case["output"] = serde_json::json!("tampered");
    }
    std::fs::write(&file, write_case(&case)).unwrap();
    let mine = |root: &std::path::Path| lock_problems(root).into_iter().filter(|p| p.starts_with("tab_strip:")).collect::<Vec<_>>();
    assert!(!mine(&root).is_empty());

    let opts = |dry: bool, reason: &str| BlessOpts { root: root.clone(), module: "tab_strip".into(), reason: reason.into(), dry, date: "2026-12-16".into() };
    assert!(bless(&opts(false, "  ")).is_err());
    let dry = bless(&opts(true, "")).unwrap();
    assert_eq!(dry.changed.len(), 1);
    assert_ne!(std::fs::read_to_string(&file).unwrap(), original);
    assert!(!root.join(CHANGES_FILE).exists());

    let rep = bless(&opts(false, "restore from Rust")).unwrap();
    assert_eq!((rep.changed.len(), rep.skipped.len()), (1, 0));
    assert_eq!(std::fs::read_to_string(&file).unwrap(), original);
    assert!(mine(&root).is_empty(), "{:?}", mine(&root));
    let log = std::fs::read_to_string(root.join(CHANGES_FILE)).unwrap();
    let last = log.lines().last().unwrap();
    assert!(last.starts_with("2026-12-16\ttab_strip\t") && last.ends_with("\t1\trestore from Rust"), "{last}");
    assert_eq!(bless(&opts(false, "again")).unwrap().changed.len(), 0);
    assert_eq!(std::fs::read_to_string(root.join(CHANGES_FILE)).unwrap().lines().count(), log.lines().count());
    let _ = std::fs::remove_dir_all(&root);
}
