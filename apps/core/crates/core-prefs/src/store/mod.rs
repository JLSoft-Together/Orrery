use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, TryLockError};
use std::time::{Duration, Instant};

use serde::Serialize;
use serde_json::{json, Value};

use crate::doc::{Doc, Reject};
use crate::error::PrefsError;
use crate::file::{self, Source};
use crate::key::PrefKey;
use crate::ops::{self, ImportMode, ImportReport, Outcome, PrefOp};
use crate::time::now_ms;

pub const API_VERSION: u32 = 1;

pub type SubId = u64;
pub type Listener = Box<dyn Fn(&[String]) + Send + Sync>;
type Sub = Arc<dyn Fn(&[String]) + Send + Sync>;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum BootMode {
    Serve,
    Import,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PrefsSnapshot {
    pub rev: u64,
    pub values: BTreeMap<String, String>,
    pub revs: BTreeMap<String, u64>,
    pub tombstones: BTreeMap<String, String>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Applied {
    pub rev: u64,
    pub revs: BTreeMap<String, u64>,
    pub rejected: Vec<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ImportResult {
    pub report: ImportReport,
    pub revs: BTreeMap<String, u64>,
    pub rejected: Vec<String>,
}

struct State {
    doc: Doc,
    dirty: bool,
    read_only: bool,
    source: Source,
}

pub struct Prefs {
    dir: PathBuf,
    state: Mutex<State>,
    written: Mutex<u64>,
    subs: Mutex<Vec<(SubId, Sub)>>,
    next_sub: AtomicU64,
    rejected_log: Mutex<Vec<(String, Reject)>>,
}

fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

fn try_lock_until<T>(m: &Mutex<T>, deadline: Instant) -> Option<MutexGuard<'_, T>> {
    loop {
        match m.try_lock() {
            Ok(g) => return Some(g),
            Err(TryLockError::Poisoned(e)) => return Some(e.into_inner()),
            Err(TryLockError::WouldBlock) if Instant::now() >= deadline => return None,
            Err(TryLockError::WouldBlock) => std::thread::sleep(Duration::from_millis(5)),
        }
    }
}

impl Prefs {
    pub fn open(data_dir: &Path) -> Result<Prefs, PrefsError> {
        std::fs::create_dir_all(data_dir)?;
        let loaded = file::load(data_dir);
        let written = loaded.doc.rev;
        Ok(Prefs {
            dir: data_dir.to_path_buf(),
            state: Mutex::new(State { dirty: loaded.source == Source::Backup && !loaded.read_only, doc: loaded.doc, read_only: loaded.read_only, source: loaded.source }),
            written: Mutex::new(if loaded.source == Source::Main { written } else { 0 }),
            subs: Mutex::new(Vec::new()),
            next_sub: AtomicU64::new(1),
            rejected_log: Mutex::new(Vec::new()),
        })
    }

    pub fn dir(&self) -> &Path {
        &self.dir
    }

    pub fn source(&self) -> Source {
        lock(&self.state).source
    }

    pub fn read_only(&self) -> bool {
        lock(&self.state).read_only
    }

    pub fn is_dirty(&self) -> bool {
        lock(&self.state).dirty
    }

    pub fn mode(&self) -> BootMode {
        let s = lock(&self.state);
        if s.doc.imported.is_some() || !s.doc.values.is_empty() || !s.doc.tombstones.is_empty() {
            BootMode::Serve
        } else {
            BootMode::Import
        }
    }

    pub fn get(&self, key: &str) -> Option<String> {
        lock(&self.state).doc.values.get(key).cloned()
    }

    pub fn get_as<T>(&self, key: &PrefKey<T>) -> Option<T> {
        let raw = self.get(key.key)?;
        key.decode(&raw)
    }

    pub fn rev(&self) -> u64 {
        lock(&self.state).doc.rev
    }

    pub fn key_rev(&self, key: &str) -> u64 {
        lock(&self.state).doc.key_rev(key)
    }

    pub fn snapshot(&self) -> PrefsSnapshot {
        let s = lock(&self.state);
        PrefsSnapshot { rev: s.doc.rev, values: s.doc.values.clone(), revs: s.doc.revs.clone(), tombstones: s.doc.tombstones.clone() }
    }

    pub fn boot_value(&self) -> Value {
        let mode = self.mode();
        let snap = self.snapshot();
        json!({ "mode": mode, "apiVersion": API_VERSION, "rev": snap.rev, "values": snap.values, "revs": snap.revs, "tombstones": snap.tombstones })
    }

    pub fn take_rejected(&self) -> Vec<(String, Reject)> {
        std::mem::take(&mut *lock(&self.rejected_log))
    }

    fn finish(&self, s: MutexGuard<'_, State>, out: &Outcome) {
        drop(s);
        if !out.rejected.is_empty() {
            lock(&self.rejected_log).extend(out.rejected.iter().cloned());
        }
        if !out.changed.is_empty() {
            self.notify(&out.changed);
        }
    }

    fn rev_of(s: &State, keys: impl Iterator<Item = String>) -> BTreeMap<String, u64> {
        keys.map(|k| {
            let r = s.doc.key_rev(&k);
            (k, r)
        })
        .collect()
    }

    pub fn apply(&self, ops: &[PrefOp]) -> Result<Applied, PrefsError> {
        let mut s = lock(&self.state);
        let out = ops::apply(&mut s.doc, ops, now_ms());
        s.dirty |= !out.changed.is_empty();
        let all = Self::rev_of(&s, ops.iter().map(|o| o.key().to_owned()).filter(|k| !out.rejected.iter().any(|(r, _)| r == k)));
        let rev = s.doc.rev;
        self.finish(s, &out);
        Ok(Applied { rev, revs: all, rejected: out.rejected.into_iter().map(|(k, _)| k).collect() })
    }

    pub fn import(&self, entries: BTreeMap<String, String>, mode: ImportMode) -> Result<ImportResult, PrefsError> {
        let now = now_ms();
        let mut s = lock(&self.state);
        let first = mode == ImportMode::First && s.doc.imported.is_none() && !s.read_only;
        if first {
            let body = serde_json::to_vec(&json!({ "from": "localStorage", "at": crate::time::iso(now), "entries": entries }))?;
            file::write_import_backup(&self.dir, &body, now)?;
        }
        let mode = if mode == ImportMode::First && s.doc.imported.is_some() { ImportMode::Merge { newer: false } } else { mode };
        let (report, out) = ops::import(&mut s.doc, &entries, &mode, now);
        s.dirty |= !out.changed.is_empty() || first;
        let revs = Self::rev_of(&s, entries.keys().filter(|k| !out.rejected.iter().any(|(r, _)| r == *k)).cloned());
        let rejected = out.rejected.iter().map(|(k, _)| k.clone()).collect();
        self.finish(s, &out);
        if first || mode == ImportMode::Replace {
            self.flush()?;
        }
        Ok(ImportResult { report, revs, rejected })
    }

    pub fn merge_newer(&self, sets: BTreeMap<String, String>, removes: Vec<String>, page_revs: BTreeMap<String, u64>) -> Result<ImportResult, PrefsError> {
        let mut s = lock(&self.state);
        let (report, out) = ops::merge_newer(&mut s.doc, &sets, &removes, &page_revs, now_ms());
        s.dirty |= !out.changed.is_empty();
        let revs = Self::rev_of(&s, sets.keys().cloned().chain(removes.iter().cloned()));
        let rejected = out.rejected.iter().map(|(k, _)| k.clone()).collect();
        self.finish(s, &out);
        Ok(ImportResult { report, revs, rejected })
    }

    pub fn gc_tombstones(&self, legacy_feed_live: bool) -> usize {
        let mut s = lock(&self.state);
        let n = ops::gc_tombstones(&mut s.doc, now_ms(), legacy_feed_live);
        s.dirty |= n > 0;
        n
    }

    pub fn subscribe(&self, f: Listener) -> SubId {
        let id = self.next_sub.fetch_add(1, Ordering::Relaxed);
        lock(&self.subs).push((id, Arc::from(f)));
        id
    }

    pub fn unsubscribe(&self, id: SubId) {
        lock(&self.subs).retain(|(i, _)| *i != id);
    }

    fn notify(&self, keys: &[String]) {
        let subs: Vec<Sub> = lock(&self.subs).iter().map(|(_, f)| f.clone()).collect();
        for f in subs {
            f(keys);
        }
    }

    fn take_bytes(s: &mut State) -> Result<Option<(Vec<u8>, u64)>, PrefsError> {
        if !s.dirty || s.read_only {
            return Ok(None);
        }
        let bytes = serde_json::to_vec_pretty(&s.doc)?;
        s.dirty = false;
        Ok(Some((bytes, s.doc.rev)))
    }

    fn write(&self, mut written: MutexGuard<'_, u64>, bytes: &[u8], rev: u64) -> Result<(), PrefsError> {
        if rev <= *written {
            return Ok(());
        }
        match file::write_atomic(&self.dir, bytes) {
            Ok(()) => {
                *written = rev;
                Ok(())
            }
            Err(e) => {
                drop(written);
                lock(&self.state).dirty = true;
                Err(e.into())
            }
        }
    }

    pub fn flush(&self) -> Result<(), PrefsError> {
        let taken = Self::take_bytes(&mut lock(&self.state))?;
        let Some((bytes, rev)) = taken else { return Ok(()) };
        self.write(lock(&self.written), &bytes, rev)
    }

    pub fn flush_on_panic(&self, deadline: Duration) -> Result<(), PrefsError> {
        let until = Instant::now() + deadline;
        let taken = {
            let mut s = try_lock_until(&self.state, until).ok_or(PrefsError::Busy)?;
            Self::take_bytes(&mut s)?
        };
        let Some((bytes, rev)) = taken else { return Ok(()) };
        let written = try_lock_until(&self.written, until).ok_or(PrefsError::Busy)?;
        self.write(written, &bytes, rev)
    }
}

#[cfg(test)]
mod tests;
