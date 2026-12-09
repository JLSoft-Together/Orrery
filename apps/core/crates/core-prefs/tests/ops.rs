use std::collections::BTreeMap;

use core_prefs::ops::{apply, import, merge_newer};
use core_prefs::{gc_tombstones, iso, Doc, Imported, ImportMode, PrefOp, Reject, DAY_MS, MAX_KEYS, MAX_VALUE};

const NOW: u64 = 1_796_810_400_000;

fn set(key: &str, value: &str) -> PrefOp {
    PrefOp::Set { key: key.into(), value: value.into() }
}

fn rm(key: &str) -> PrefOp {
    PrefOp::Remove { key: key.into() }
}

fn map(pairs: &[(&str, &str)]) -> BTreeMap<String, String> {
    pairs.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect()
}

fn revs(pairs: &[(&str, u64)]) -> BTreeMap<String, u64> {
    pairs.iter().map(|(k, v)| (k.to_string(), *v)).collect()
}

#[test]
fn apply_bumps_one_rev_per_batch_and_tracks_each_key() {
    let mut doc = Doc::default();
    let out = apply(&mut doc, &[set("ccm.a", "1"), set("ccm.b", "2")], NOW);
    assert_eq!(out.changed, ["ccm.a", "ccm.b"]);
    assert_eq!((doc.rev, doc.key_rev("ccm.a"), doc.key_rev("ccm.b")), (1, 1, 1));
    apply(&mut doc, &[set("ccm.a", "3")], NOW);
    assert_eq!((doc.rev, doc.key_rev("ccm.a"), doc.key_rev("ccm.b")), (2, 2, 1));
    let same = apply(&mut doc, &[set("ccm.a", "3")], NOW);
    assert!(same.changed.is_empty());
    assert_eq!(doc.rev, 2);
}

#[test]
fn remove_writes_a_tombstone_and_a_later_set_clears_it() {
    let mut doc = Doc::default();
    apply(&mut doc, &[set("ccm.a", "1")], NOW);
    apply(&mut doc, &[rm("ccm.a")], NOW);
    assert!(!doc.values.contains_key("ccm.a"));
    assert_eq!(doc.tombstones.get("ccm.a"), Some(&iso(NOW)));
    assert_eq!(doc.key_rev("ccm.a"), 2);
    apply(&mut doc, &[set("ccm.a", "2")], NOW);
    assert!(!doc.tombstones.contains_key("ccm.a"));
    assert_eq!(doc.values["ccm.a"], "2");
}

#[test]
fn limits_reject_without_touching_other_keys() {
    let mut doc = Doc::default();
    let big = "x".repeat(MAX_VALUE + 1);
    let out = apply(&mut doc, &[set("ccm.big", &big), set("ccm.ok", "1"), set("other", "1"), set("ccm.github.token", "t")], NOW);
    assert_eq!(out.changed, ["ccm.ok"]);
    assert_eq!(
        out.rejected,
        vec![("ccm.big".to_owned(), Reject::TooBig), ("other".to_owned(), Reject::NotPref), ("ccm.github.token".to_owned(), Reject::Secret)]
    );
    let fits = "y".repeat(MAX_VALUE);
    assert_eq!(apply(&mut doc, &[set("ccm.fits", &fits)], NOW).changed, ["ccm.fits"]);
    let mut full = Doc::default();
    for i in 0..MAX_KEYS {
        full.values.insert(format!("ccm.k{i}"), String::new());
    }
    assert_eq!(apply(&mut full, &[set("ccm.more", "1")], NOW).rejected, vec![("ccm.more".to_owned(), Reject::TooMany)]);
    assert_eq!(apply(&mut full, &[set("ccm.k1", "1")], NOW).changed, ["ccm.k1"]);
}

#[test]
fn total_size_is_capped() {
    let mut doc = Doc::default();
    let chunk = "z".repeat(MAX_VALUE);
    let mut rejected = 0;
    for i in 0..9 {
        rejected += apply(&mut doc, &[set(&format!("ccm.c{i}"), &chunk)], NOW).rejected.len();
    }
    assert_eq!(rejected, 2);
    assert!(doc.total_bytes() <= core_prefs::MAX_TOTAL);
}

#[test]
fn first_import_adds_everything_and_records_the_import() {
    let mut doc = Doc::default();
    let (report, out) = import(&mut doc, &map(&[("ccm.a", "1"), ("ccm.b", "2"), ("token", "x")]), &ImportMode::First, NOW);
    assert_eq!((report.added, report.rejected), (2, 1));
    assert_eq!(out.changed.len(), 2);
    assert_eq!(doc.imported, Some(Imported { from: "localStorage".into(), at: iso(NOW), count: 2 }));
    let empty = &mut Doc::default();
    import(empty, &BTreeMap::new(), &ImportMode::First, NOW);
    assert!(empty.imported.is_some());
    assert_eq!(empty.rev, 1);
}

#[test]
fn merge_only_adds_missing_keys_and_never_revives_tombstones() {
    let mut doc = Doc::default();
    apply(&mut doc, &[set("ccm.a", "native"), set("ccm.gone", "x")], NOW);
    apply(&mut doc, &[rm("ccm.gone")], NOW);
    let entries = map(&[("ccm.a", "page"), ("ccm.gone", "old"), ("ccm.new", "n")]);
    let (report, _) = import(&mut doc, &entries, &ImportMode::Merge { newer: false }, NOW);
    assert_eq!((report.added, report.skipped_existing, report.skipped_tombstoned), (1, 1, 1));
    assert_eq!(doc.values["ccm.a"], "native");
    assert!(!doc.values.contains_key("ccm.gone"));
    let before = doc.clone();
    let (again, out) = import(&mut doc, &entries, &ImportMode::Merge { newer: false }, NOW);
    assert_eq!(again.added, 0);
    assert!(out.changed.is_empty());
    assert_eq!(doc, before);
}

#[test]
fn replace_tombstones_keys_missing_from_the_backup() {
    let mut doc = Doc::default();
    apply(&mut doc, &[set("ccm.a", "1"), set("ccm.b", "2")], NOW);
    let (report, _) = import(&mut doc, &map(&[("ccm.a", "9"), ("ccm.c", "3")]), &ImportMode::Replace, NOW);
    assert_eq!((report.updated, report.added, report.removed), (1, 1, 1));
    assert_eq!(doc.values, map(&[("ccm.a", "9"), ("ccm.c", "3")]));
    assert!(doc.tombstones.contains_key("ccm.b"));
}

#[test]
fn newer_merge_does_not_override_newer_native_key() {
    let mut doc = Doc::default();
    apply(&mut doc, &[set("ccm.a", "a1"), set("ccm.b", "b1")], NOW);
    apply(&mut doc, &[set("ccm.a", "native")], NOW);
    assert_eq!((doc.key_rev("ccm.a"), doc.key_rev("ccm.b")), (2, 1));
    let sets = map(&[("ccm.a", "stale page"), ("ccm.b", "page newer")]);
    let (report, out) = merge_newer(&mut doc, &sets, &[], &revs(&[("ccm.a", 2), ("ccm.b", 2)]), NOW);
    assert_eq!((report.updated, report.skipped_older), (1, 1));
    assert_eq!(out.changed, ["ccm.b"]);
    assert_eq!(doc.values["ccm.a"], "native");
    assert_eq!(doc.values["ccm.b"], "page newer");
}

#[test]
fn newer_merge_carries_page_removals_and_new_keys() {
    let mut doc = Doc::default();
    apply(&mut doc, &[set("ccm.a", "1"), set("ccm.b", "1")], NOW);
    let (report, _) = merge_newer(&mut doc, &map(&[("ccm.fresh", "f")]), &["ccm.a".into(), "ccm.b".into()], &revs(&[("ccm.a", 2), ("ccm.fresh", 1)]), NOW);
    assert_eq!((report.added, report.removed, report.skipped_older), (1, 1, 1));
    assert!(doc.tombstones.contains_key("ccm.a"));
    assert_eq!(doc.values["ccm.b"], "1");
}

#[test]
fn merge_after_tombstone_gc() {
    let mut doc = Doc::default();
    let old = NOW - 200 * DAY_MS;
    import(&mut doc, &map(&[("ccm.a", "1")]), &ImportMode::First, old);
    apply(&mut doc, &[rm("ccm.a")], old);
    let stale_page = map(&[("ccm.a", "1")]);
    assert_eq!(gc_tombstones(&mut doc, NOW, true), 0);
    import(&mut doc, &stale_page, &ImportMode::Merge { newer: false }, NOW);
    assert!(!doc.values.contains_key("ccm.a"));
    let recent = &mut doc.clone();
    recent.imported.as_mut().unwrap().at = iso(NOW - DAY_MS);
    assert_eq!(gc_tombstones(recent, NOW, false), 0);
    apply(&mut doc, &[rm("ccm.fresh")], NOW - DAY_MS);
    assert_eq!(gc_tombstones(&mut doc, NOW, false), 1);
    assert!(doc.tombstones.contains_key("ccm.fresh"));
    assert!(!doc.revs.contains_key("ccm.a"));
    import(&mut doc, &stale_page, &ImportMode::Merge { newer: false }, NOW);
    assert_eq!(doc.values["ccm.a"], "1");
}
