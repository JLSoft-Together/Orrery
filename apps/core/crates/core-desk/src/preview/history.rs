use super::files::{random_hex, rename_retry};
use super::paths::root_key;
use crate::util::mtime_ms;
use regex::Regex;
use serde_json::{json, Value};
use sha1::{Digest, Sha1};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, OnceLock};

pub const LH_MAX_BYTES: u64 = 2 * 1024 * 1024;
pub const LH_KEEP: usize = 50;
pub const LH_MAX_AGE_MS: f64 = 7.0 * 24.0 * 60.0 * 60.0 * 1000.0;
pub const LH_AUTO_GAP_MS: f64 = 5.0 * 60.0 * 1000.0;
pub const NOTES_MAX_BYTES: usize = 1024 * 1024;

pub fn sha1_hex(s: &str) -> String {
    Sha1::digest(s.as_bytes()).iter().map(|b| format!("{b:02x}")).collect()
}

fn id_re() -> &'static Regex {
    static R: OnceLock<Regex> = OnceLock::new();
    R.get_or_init(|| Regex::new(r"^([0-9]{13})(?:-([0-9]{1,3}))?$").expect("regex"))
}

pub fn is_version_id(id: &Value) -> bool {
    id.as_str().map(|s| id_re().is_match(s)).unwrap_or(false)
}

fn time_of(id: &str) -> f64 {
    id_re().captures(id).and_then(|c| c[1].parse().ok()).unwrap_or(0.0)
}

fn seq_of(id: &str) -> f64 {
    id_re().captures(id).and_then(|c| c.get(2).map(|m| m.as_str().parse().unwrap_or(0.0))).unwrap_or(0.0)
}

fn keep_new(target: &Path, write: impl FnOnce(&mut std::fs::File) -> std::io::Result<()>) -> bool {
    let Ok(mut f) = std::fs::OpenOptions::new().write(true).create_new(true).open(target) else { return false };
    let done = write(&mut f).is_ok();
    drop(f);
    if !done {
        let _ = std::fs::remove_file(target);
    }
    done
}

pub struct LocalHistory {
    data_dir: PathBuf,
    lock: Mutex<()>,
    swept: AtomicBool,
    auto: Mutex<HashMap<String, (String, f64)>>,
}

impl LocalHistory {
    pub fn new(data_dir: PathBuf) -> Self {
        LocalHistory { data_dir, lock: Mutex::new(()), swept: AtomicBool::new(false), auto: Mutex::default() }
    }

    pub fn dir_of(&self, file: &str) -> PathBuf {
        self.data_dir.join("history").join(sha1_hex(&root_key(file)))
    }

    pub fn record_save(&self, file: &str, previous: &str, next: &str, auto: bool) {
        self.record_save_at(file, previous, next, auto, crate::util::now_ms());
    }

    fn record_save_at(&self, file: &str, previous: &str, next: &str, auto: bool, now: f64) {
        let mark = |s: &str| sha1_hex(&s.trim_start_matches('\u{feff}').replace('\r', ""));
        let seen = mark(previous);
        let follows = auto && self.auto.lock().unwrap().get(file).is_some_and(|(m, at)| *m == seen && now - at <= LH_AUTO_GAP_MS);
        let kept = follows || self.record(file, previous);
        let mut last = self.auto.lock().unwrap();
        if auto && kept {
            last.insert(file.to_owned(), (mark(next), now));
        } else {
            last.remove(file);
        }
    }

    pub fn record(&self, file: &str, previous: &str) -> bool {
        if previous.contains('\0') || previous.len() as u64 > LH_MAX_BYTES {
            return false;
        }
        let _g = self.lock.lock().unwrap();
        let dir = self.dir_of(file);
        if std::fs::create_dir_all(&dir).is_err() {
            return false;
        }
        let now = crate::util::now_ms().floor();
        let stamp = format!("{:013}", now as u64);
        let names = crate::fs_tree::read_names(&dir);
        let mut id = stamp.clone();
        let mut n = 1;
        while names.iter().any(|x| *x == format!("{id}.txt")) && n < 1000 {
            id = format!("{stamp}-{n}");
            n += 1;
        }
        let target = dir.join(format!("{id}.txt"));
        if !keep_new(&target, |f| std::io::Write::write_all(f, previous.as_bytes())) {
            return false;
        }
        self.prune(&dir, now);
        if !self.swept.swap(true, Ordering::SeqCst) {
            self.sweep(now);
        }
        true
    }

    fn ids(&self, dir: &Path) -> Vec<String> {
        let mut ids: Vec<String> = crate::fs_tree::read_names(dir)
            .into_iter()
            .filter_map(|n| n.strip_suffix(".txt").map(String::from))
            .filter(|id| id_re().is_match(id))
            .collect();
        ids.sort_by(|a, b| (time_of(b), seq_of(b)).partial_cmp(&(time_of(a), seq_of(a))).unwrap_or(std::cmp::Ordering::Equal));
        ids
    }

    fn prune(&self, dir: &Path, now: f64) -> usize {
        let ids = self.ids(dir);
        let mut kept = 0;
        for (i, id) in ids.iter().enumerate() {
            if i >= LH_KEEP || now - time_of(id) > LH_MAX_AGE_MS {
                let _ = std::fs::remove_file(dir.join(format!("{id}.txt")));
            } else {
                kept += 1;
            }
        }
        kept
    }

    fn sweep(&self, now: f64) {
        let base = self.data_dir.join("history");
        let hex = Regex::new(r"^[0-9a-f]{40}$").expect("regex");
        for d in crate::fs_tree::read_names(&base) {
            if !hex.is_match(&d) {
                continue;
            }
            let dir = base.join(&d);
            if self.prune(&dir, now) == 0 {
                let _ = std::fs::remove_dir(&dir);
            }
        }
    }

    pub fn list(&self, file: &str) -> Value {
        let dir = self.dir_of(file);
        let now = crate::util::now_ms();
        let mut out = Vec::new();
        for id in self.ids(&dir) {
            if now - time_of(&id) > LH_MAX_AGE_MS || out.len() >= LH_KEEP {
                continue;
            }
            if let Some(m) = std::fs::metadata(dir.join(format!("{id}.txt"))).ok().filter(|m| m.is_file()) {
                out.push(json!({"id": id, "time": time_of(&id) as i64, "size": m.len()}));
            }
        }
        json!({"ok": true, "versions": out})
    }

    pub fn read(&self, file: &str, id: &Value) -> Value {
        if !is_version_id(id) {
            return json!({"ok": false, "error": "denied"});
        }
        let id = id.as_str().unwrap_or("");
        let target = self.dir_of(file).join(format!("{id}.txt"));
        let Some(m) = std::fs::metadata(&target).ok().filter(|m| m.is_file()) else { return json!({"ok": false, "error": "missing"}) };
        if m.len() > LH_MAX_BYTES {
            return json!({"ok": false, "error": "failed"});
        }
        match std::fs::read(&target) {
            Ok(b) => json!({"ok": true, "text": String::from_utf8_lossy(&b), "time": time_of(id) as i64}),
            Err(_) => json!({"ok": false, "error": "failed"}),
        }
    }
}

pub struct NotesStore {
    data_dir: PathBuf,
    lock: Mutex<()>,
}

impl NotesStore {
    pub fn new(data_dir: PathBuf) -> Self {
        NotesStore { data_dir, lock: Mutex::new(()) }
    }

    pub fn file_of(&self, root: &str) -> PathBuf {
        self.data_dir.join("notes").join(format!("{}.md", sha1_hex(&root_key(root))))
    }

    pub fn read(&self, root: &str) -> Value {
        let file = self.file_of(root);
        let meta = match std::fs::metadata(&file) {
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return json!({"ok": true, "text": "", "mtimeMs": null}),
            Err(_) => return json!({"ok": false, "error": "failed"}),
            Ok(m) => m,
        };
        if !meta.is_file() {
            return json!({"ok": false, "error": "failed"});
        }
        if meta.len() as usize > NOTES_MAX_BYTES {
            return json!({"ok": false, "error": "too-large"});
        }
        match std::fs::read(&file) {
            Ok(b) => json!({"ok": true, "text": String::from_utf8_lossy(&b), "mtimeMs": mtime_ms(&meta)}),
            Err(_) => json!({"ok": false, "error": "failed"}),
        }
    }

    pub fn write(&self, root: &str, text: &Value, expected: Option<f64>) -> Value {
        let Some(text) = text.as_str() else { return json!({"ok": false, "error": "denied"}) };
        if crate::js::len(text) > NOTES_MAX_BYTES || text.len() > NOTES_MAX_BYTES {
            return json!({"ok": false, "error": "too-large"});
        }
        let _g = self.lock.lock().unwrap();
        let file = self.file_of(root);
        let failed = json!({"ok": false, "error": "failed"});
        if let Some(want) = expected {
            let held = std::fs::metadata(&file).ok().is_some_and(|m| (mtime_ms(&m) - want).abs() <= 0.5);
            if !held {
                return json!({"ok": false, "error": "conflict"});
            }
        }
        if text.is_empty() {
            return match std::fs::remove_file(&file) {
                Ok(()) => json!({"ok": true, "mtimeMs": null}),
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => json!({"ok": true, "mtimeMs": null}),
                Err(_) => failed,
            };
        }
        if std::fs::create_dir_all(self.data_dir.join("notes")).is_err() {
            return failed;
        }
        let mut tmp = file.as_os_str().to_owned();
        tmp.push(format!(".{}.tmp", random_hex(4)));
        let tmp = PathBuf::from(tmp);
        if std::fs::write(&tmp, text).is_err() {
            return failed;
        }
        if rename_retry(&tmp, &file, 5).is_err() {
            let _ = std::fs::remove_file(&tmp);
            return failed;
        }
        match std::fs::metadata(&file) {
            Ok(m) => json!({"ok": true, "mtimeMs": mtime_ms(&m)}),
            Err(_) => failed,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::preview::files::write_text_file_kept;

    fn dir(tag: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("orrery-lh-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).expect("dir");
        d
    }

    #[test]
    fn a_half_written_version_is_removed() {
        let d = dir("half");
        let target = d.join("1.txt");
        let kept = keep_new(&target, |f| {
            std::io::Write::write_all(f, b"ha")?;
            Err(std::io::Error::other("disk full"))
        });
        assert!(!kept && !target.exists());
        assert!(keep_new(&target, |f| std::io::Write::write_all(f, b"all")) && target.exists());
        let _ = std::fs::remove_dir_all(d);
    }

    #[test]
    fn a_write_that_needs_history_stops_when_nothing_can_be_kept() {
        let d = dir("need");
        let file = d.join("a.txt");
        std::fs::write(&file, "old\n").expect("file");
        let history = LocalHistory::new(d.join("data"));
        assert!(!history.record("x", "a\0b"));
        let req = json!({"path": file.to_string_lossy(), "text": "new\n"});
        let roots = [d.to_string_lossy().into_owned()];
        let refused = write_text_file_kept(&req, &roots, &|_, _| false);
        assert_eq!(refused["error"], json!("history"));
        assert_eq!(std::fs::read_to_string(&file).expect("read"), "old\n");
        let done = write_text_file_kept(&req, &roots, &|real, prev| history.record(real, prev));
        assert_eq!(done["ok"], json!(true));
        assert_eq!(std::fs::read_to_string(&file).expect("read"), "new\n");
        let _ = std::fs::remove_dir_all(d);
    }

    #[test]
    fn a_run_of_autosaves_keeps_only_the_version_before_it() {
        let dir = std::env::temp_dir().join(format!("orrery-lh-auto-{}", std::process::id()));
        let h = LocalHistory::new(dir.clone());
        let count = || h.list("/w/a.rs")["versions"].as_array().map_or(0, Vec::len);
        h.record_save("/w/a.rs", "one\r\n", "two\n", true);
        h.record_save("/w/a.rs", "two\r\n", "three\n", true);
        h.record_save("/w/a.rs", "three\n", "four\n", true);
        assert_eq!(count(), 1);
        h.record_save("/w/a.rs", "agent wrote this\n", "five\n", true);
        assert_eq!(count(), 2);
        h.record_save("/w/a.rs", "five\n", "six\n", false);
        assert_eq!(count(), 3);
        h.record_save("/w/a.rs", "six\n", "seven\n", true);
        assert_eq!(count(), 4);
        h.record_save_at("/w/a.rs", "seven\n", "eight\n", true, crate::util::now_ms() + LH_AUTO_GAP_MS - 1000.0);
        assert_eq!(count(), 4);
        h.record_save_at("/w/a.rs", "eight\n", "nine\n", true, crate::util::now_ms() + 2.0 * LH_AUTO_GAP_MS);
        assert_eq!(count(), 5);
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn notes_write_refuses_when_the_file_changed_since_it_was_read() {
        let d = dir("notes-mtime");
        let n = NotesStore::new(d.clone());
        let root = d.to_string_lossy().to_string();
        assert_eq!(n.write(&root, &json!("x"), Some(1.0))["error"], "conflict");
        let first = n.write(&root, &json!("one"), None);
        assert_eq!(first["ok"], true);
        let seen = first["mtimeMs"].as_f64();
        let second = n.write(&root, &json!("two"), seen);
        assert_eq!(second["ok"], true);
        let file = n.file_of(&root);
        let touched = std::time::SystemTime::now() + std::time::Duration::from_secs(5);
        std::fs::OpenOptions::new().write(true).open(&file).unwrap().set_modified(touched).unwrap();
        let stale = n.write(&root, &json!("three"), second["mtimeMs"].as_f64());
        assert_eq!(stale, json!({"ok": false, "error": "conflict"}));
        assert_eq!(std::fs::read_to_string(&file).unwrap(), "two");
        assert_eq!(n.write(&root, &json!(""), second["mtimeMs"].as_f64())["error"], "conflict");
        assert!(file.exists());
        assert_eq!(n.write(&root, &json!("four"), None)["ok"], true);
        let _ = std::fs::remove_dir_all(&d);
    }
}
