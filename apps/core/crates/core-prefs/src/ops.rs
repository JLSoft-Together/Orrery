use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::doc::{check_key, check_set, Doc, Reject};
use crate::time::{iso, parse_iso, DAY_MS};

pub const TOMBSTONE_KEEP_MS: u64 = 180 * DAY_MS;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "op", rename_all = "camelCase")]
pub enum PrefOp {
    Set { key: String, value: String },
    Remove { key: String },
}

impl PrefOp {
    pub fn key(&self) -> &str {
        match self {
            PrefOp::Set { key, .. } | PrefOp::Remove { key } => key,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ImportMode {
    First,
    Merge { newer: bool },
    Replace,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ImportReport {
    pub added: u32,
    pub updated: u32,
    pub removed: u32,
    pub skipped_existing: u32,
    pub skipped_tombstoned: u32,
    pub skipped_older: u32,
    pub rejected: u32,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Outcome {
    pub changed: Vec<String>,
    pub rejected: Vec<(String, Reject)>,
}

fn bump(doc: &mut Doc, now: u64) -> u64 {
    doc.rev += 1;
    doc.updated_at = iso(now);
    doc.rev
}

fn set(doc: &mut Doc, key: &str, value: &str, rev: u64) -> bool {
    let same = doc.values.get(key).is_some_and(|v| v == value) && !doc.tombstones.contains_key(key);
    if same {
        return false;
    }
    doc.values.insert(key.to_owned(), value.to_owned());
    doc.tombstones.remove(key);
    doc.revs.insert(key.to_owned(), rev);
    true
}

fn remove(doc: &mut Doc, key: &str, rev: u64, now: u64) -> bool {
    if doc.values.remove(key).is_none() && doc.tombstones.contains_key(key) {
        return false;
    }
    doc.tombstones.insert(key.to_owned(), iso(now));
    doc.revs.insert(key.to_owned(), rev);
    true
}

pub fn apply(doc: &mut Doc, ops: &[PrefOp], now: u64) -> Outcome {
    let mut out = Outcome::default();
    let rev = doc.rev + 1;
    for op in ops {
        let checked = match op {
            PrefOp::Set { key, value } => check_set(doc, key, value),
            PrefOp::Remove { key } => check_key(key),
        };
        if let Err(why) = checked {
            out.rejected.push((op.key().to_owned(), why));
            continue;
        }
        let changed = match op {
            PrefOp::Set { key, value } => set(doc, key, value, rev),
            PrefOp::Remove { key } => remove(doc, key, rev, now),
        };
        if changed && !out.changed.iter().any(|k| k == op.key()) {
            out.changed.push(op.key().to_owned());
        }
    }
    if !out.changed.is_empty() {
        bump(doc, now);
    }
    out
}

pub fn import(doc: &mut Doc, entries: &BTreeMap<String, String>, mode: &ImportMode, now: u64) -> (ImportReport, Outcome) {
    let mut report = ImportReport::default();
    let mut out = Outcome::default();
    let rev = doc.rev + 1;
    for (key, value) in entries {
        if let Err(why) = check_set(doc, key, value) {
            report.rejected += 1;
            out.rejected.push((key.clone(), why));
            continue;
        }
        let exists = doc.values.contains_key(key);
        let tomb = doc.tombstones.contains_key(key);
        let take = match mode {
            ImportMode::Replace => true,
            _ if exists => {
                report.skipped_existing += 1;
                false
            }
            _ if tomb => {
                report.skipped_tombstoned += 1;
                false
            }
            _ => true,
        };
        if take && set(doc, key, value, rev) {
            if exists {
                report.updated += 1;
            } else {
                report.added += 1;
            }
            out.changed.push(key.clone());
        }
    }
    if *mode == ImportMode::Replace {
        let gone: Vec<String> = doc.values.keys().filter(|k| !entries.contains_key(*k)).cloned().collect();
        for key in gone {
            if remove(doc, &key, rev, now) {
                report.removed += 1;
                out.changed.push(key);
            }
        }
    }
    if !out.changed.is_empty() {
        bump(doc, now);
    }
    if *mode == ImportMode::First && doc.imported.is_none() {
        doc.imported = Some(crate::doc::Imported { from: "localStorage".into(), at: iso(now), count: report.added });
        if out.changed.is_empty() {
            bump(doc, now);
        }
    }
    (report, out)
}

pub fn merge_newer(doc: &mut Doc, sets: &BTreeMap<String, String>, removes: &[String], page_revs: &BTreeMap<String, u64>, now: u64) -> (ImportReport, Outcome) {
    let mut report = ImportReport::default();
    let mut out = Outcome::default();
    let rev = doc.rev + 1;
    let newer = |doc: &Doc, key: &str| page_revs.get(key).copied().unwrap_or(0) > doc.key_rev(key);
    for (key, value) in sets {
        if let Err(why) = check_set(doc, key, value) {
            report.rejected += 1;
            out.rejected.push((key.clone(), why));
            continue;
        }
        if !newer(doc, key) {
            report.skipped_older += 1;
            continue;
        }
        let existed = doc.values.contains_key(key);
        if set(doc, key, value, rev) {
            if existed {
                report.updated += 1;
            } else {
                report.added += 1;
            }
            out.changed.push(key.clone());
        }
    }
    for key in removes {
        if check_key(key).is_err() {
            report.rejected += 1;
            continue;
        }
        if !newer(doc, key) {
            report.skipped_older += 1;
            continue;
        }
        if doc.values.contains_key(key) && remove(doc, key, rev, now) {
            report.removed += 1;
            out.changed.push(key.clone());
        }
    }
    if !out.changed.is_empty() {
        bump(doc, now);
    }
    (report, out)
}

pub fn gc_tombstones(doc: &mut Doc, now: u64, legacy_feed_live: bool) -> usize {
    if legacy_feed_live {
        return 0;
    }
    let old = |at: &str| parse_iso(at).is_some_and(|t| now.saturating_sub(t) > TOMBSTONE_KEEP_MS);
    if !doc.imported.as_ref().is_some_and(|i| old(&i.at)) {
        return 0;
    }
    let before = doc.tombstones.len();
    let gone: Vec<String> = doc.tombstones.iter().filter(|(_, at)| old(at)).map(|(k, _)| k.clone()).collect();
    for key in &gone {
        doc.tombstones.remove(key);
        doc.revs.remove(key);
    }
    if !gone.is_empty() {
        bump(doc, now);
    }
    before - doc.tombstones.len()
}
