use crate::{arg, Desk, DeskEnv};
use serde_json::{json, Map, Value};
use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};
use std::sync::Mutex;

pub const MODULE: &str = "errseen";
pub const FILE: &str = "error-seen.json";
pub const VERSION: i64 = 1;
pub const KEYS_MAX: usize = 400;
pub const DAYS_MAX: usize = 60;
pub const IDS_MAX: usize = 200;
pub const TEXT_MAX: usize = 8000;
pub const LINES: usize = 20;
pub const LINE_MAX: usize = 160;
pub const KINDS: [&str; 3] = ["run", "tool", "pane"];

static LOCK: Mutex<()> = Mutex::new(());

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Rec {
    pub days: Vec<(String, i64)>,
    pub last: i64,
    pub prev: Option<i64>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Seen {
    pub keys: Vec<(String, Rec)>,
    pub ids: Vec<(String, String, Option<i64>)>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Hit {
    pub count: i64,
    pub prev: Option<i64>,
}

fn hex16(text: &str) -> String {
    Sha256::digest(text.as_bytes()).iter().take(8).map(|b| format!("{b:02x}")).collect()
}

fn strip_ansi(line: &str) -> String {
    let mut out = String::with_capacity(line.len());
    let mut it = line.chars().peekable();
    while let Some(c) = it.next() {
        if c == '\x1b' {
            if it.peek() == Some(&'[') {
                it.next();
                for n in it.by_ref() {
                    if n.is_ascii_alphabetic() || n == '~' {
                        break;
                    }
                }
            }
            continue;
        }
        if !c.is_control() {
            out.push(c);
        }
    }
    out
}

fn word(token: &str) -> String {
    let base = token.rsplit(['/', '\\']).next().unwrap_or(token);
    let base = if base.len() < token.len() { format!("<p>{base}") } else { base.to_string() };
    let mut out = String::with_capacity(base.len());
    for c in base.chars() {
        if c.is_ascii_digit() {
            if !out.ends_with('#') {
                out.push('#');
            }
        } else {
            out.push(c);
        }
    }
    while out.contains("#.#") {
        out = out.replace("#.#", "#");
    }
    let bare = out.trim_matches(|c: char| !c.is_alphanumeric() && c != '#');
    if bare.len() >= 8 && bare.chars().all(|c| c.is_ascii_hexdigit() || c == '#' || c == '-') {
        return "<h>".into();
    }
    out
}

pub fn norm_line(line: &str) -> String {
    let clean = strip_ansi(line).to_lowercase();
    let out = clean.split_whitespace().map(word).collect::<Vec<_>>().join(" ");
    if !out.chars().any(char::is_alphabetic) {
        return String::new();
    }
    out.chars().take(LINE_MAX).collect()
}

fn tail_chars(text: &str, max: usize) -> &str {
    let n = text.chars().count();
    if n <= max {
        return text;
    }
    let skip = text.char_indices().nth(n - max).map(|(i, _)| i).unwrap_or(0);
    &text[skip..]
}

pub fn signature(kind: &str, text: &str) -> Option<String> {
    if !KINDS.contains(&kind) {
        return None;
    }
    let lines: Vec<String> = tail_chars(text, TEXT_MAX).lines().map(norm_line).filter(|l| !l.is_empty()).collect();
    if lines.is_empty() {
        return None;
    }
    let last = &lines[lines.len().saturating_sub(LINES)..];
    Some(hex16(&format!("{kind}\n{}", last.join("\n"))))
}

pub fn run_text(code: &str, detail: &str) -> String {
    format!("{code}\n{detail}")
}

pub fn key_of(project: &str, sig: &str) -> String {
    hex16(&format!("{project}\u{0}{sig}"))
}

pub fn day_ok(day: &str) -> bool {
    let b = day.as_bytes();
    b.len() == 10 && b[4] == b'-' && b[7] == b'-' && b.iter().enumerate().all(|(i, c)| i == 4 || i == 7 || c.is_ascii_digit())
}

fn id_ok(id: &str) -> bool {
    (1..=128).contains(&id.len()) && !id.chars().any(char::is_control)
}

impl Seen {
    pub fn from_value(v: &Value) -> Seen {
        if v["v"].as_i64() != Some(VERSION) {
            return Seen::default();
        }
        let keys = v["keys"]
            .as_object()
            .map(|m| {
                m.iter()
                    .filter(|(k, _)| k.len() == 16)
                    .filter_map(|(k, r)| {
                        let days: Vec<(String, i64)> = r["days"].as_object()?.iter().filter(|(d, _)| day_ok(d)).filter_map(|(d, n)| Some((d.clone(), n.as_i64().filter(|n| *n > 0)?))).collect();
                        Some((k.clone(), Rec { days, last: r["last"].as_i64()?, prev: r["prev"].as_i64() }))
                    })
                    .collect()
            })
            .unwrap_or_default();
        let ids = v["ids"]
            .as_array()
            .map(|a| a.iter().filter_map(|x| Some((x[0].as_str().filter(|i| id_ok(i))?.to_string(), x[1].as_str().filter(|k| k.len() == 16)?.to_string(), x[2].as_i64()))).collect())
            .unwrap_or_default();
        let mut s = Seen { keys, ids };
        s.trim();
        s
    }

    pub fn to_value(&self) -> Value {
        let mut keys = Map::new();
        for (k, r) in &self.keys {
            let days: Map<String, Value> = r.days.iter().map(|(d, n)| (d.clone(), json!(n))).collect();
            let mut o = json!({"days": days, "last": r.last});
            if let Some(p) = r.prev {
                o["prev"] = json!(p);
            }
            keys.insert(k.clone(), o);
        }
        json!({"v": VERSION, "keys": keys, "ids": self.ids.iter().map(|(i, k, p)| json!([i, k, p])).collect::<Vec<_>>()})
    }

    fn trim(&mut self) {
        for (_, r) in self.keys.iter_mut() {
            r.days.sort_by(|a, b| a.0.cmp(&b.0));
            let extra = r.days.len().saturating_sub(DAYS_MAX);
            r.days.drain(..extra);
        }
        if self.keys.len() > KEYS_MAX {
            self.keys.sort_by_key(|(_, r)| std::cmp::Reverse(r.last));
            self.keys.truncate(KEYS_MAX);
        }
        let extra = self.ids.len().saturating_sub(IDS_MAX);
        self.ids.drain(..extra);
    }

    pub fn count(&self, key: &str) -> i64 {
        self.keys.iter().find(|(k, _)| k == key).map(|(_, r)| r.days.iter().map(|(_, n)| n).sum()).unwrap_or(0)
    }

    pub fn note(&mut self, id: &str, key: &str, day: &str, now: i64) -> Hit {
        if let Some((_, k, prev)) = self.ids.iter().find(|(i, _, _)| i == id).cloned() {
            return Hit { count: self.count(&k), prev };
        }
        let pos = match self.keys.iter().position(|(k, _)| k == key) {
            Some(p) => p,
            None => {
                self.keys.push((key.to_string(), Rec::default()));
                self.keys.len() - 1
            }
        };
        let rec = &mut self.keys[pos].1;
        let prev = (rec.last > 0).then_some(rec.last);
        rec.prev = prev;
        rec.last = now;
        match rec.days.iter_mut().find(|(d, _)| d == day) {
            Some((_, n)) => *n += 1,
            None => rec.days.push((day.to_string(), 1)),
        }
        self.ids.push((id.to_string(), key.to_string(), prev));
        let count = self.count(key);
        self.trim();
        Hit { count, prev }
    }
}

pub fn load(file: &Path) -> Seen {
    std::fs::read_to_string(file).ok().and_then(|t| serde_json::from_str::<Value>(&t).ok()).map(|v| Seen::from_value(&v)).unwrap_or_default()
}

pub fn note_file(file: &Path, project: &str, kind: &str, text: &str, id: &str, day: &str, now: i64) -> Option<Hit> {
    if !day_ok(day) || !id_ok(id) || project.is_empty() {
        return None;
    }
    let sig = signature(kind, text)?;
    let key = key_of(&crate::layouts::project_key(project), &sig);
    let _g = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut seen = load(file);
    let hit = seen.note(id, &key, day, now);
    let _ = crate::util::write_atomic(file, &crate::js::stringify(&seen.to_value()));
    Some(hit)
}

pub fn hit_value(hit: Option<Hit>) -> Value {
    match hit {
        Some(h) => json!({"count": h.count, "prev": h.prev}),
        None => Value::Null,
    }
}

pub fn file_in(dir: &Path) -> PathBuf {
    dir.join(FILE)
}

pub fn register(desk: &mut Desk, env: &DeskEnv) {
    let file = file_in(&env.data_dir);
    desk.on(MODULE, "ccm:error-seen", move |_, args| {
        let a = arg(args, 0);
        let s = |k: &str| a[k].as_str().unwrap_or("");
        let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_millis() as i64).unwrap_or(0);
        Ok(hit_value(note_file(&file, s("project"), s("kind"), s("text"), s("id"), s("day"), now)))
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_signature_ignores_numbers_paths_hashes_and_colors() {
        let a = signature("run", "\x1b[31mError\x1b[0m: /Users/a/app/lib/main.dart:12:5: Undefined name 'foo'\nbuild 3f2a9c1d8e7b failed in 12.3s").unwrap();
        let b = signature("run", "Error: C:\\work\\app\\lib\\main.dart:40:9: Undefined name 'foo'\nbuild 99aa00bb11cc failed in 4s").unwrap();
        assert_eq!(a, b);
        assert_eq!(a.len(), 16);
        assert_ne!(a, signature("tool", "Error: /x/main.dart:1:1: Undefined name 'foo'\nbuild 1 failed in 1s").unwrap());
        assert_ne!(a, signature("run", "Error: /x/other.dart:1:1: Undefined name 'foo'").unwrap());
        assert!(signature("run", "  \n 12:30 \n ---").is_none());
        assert!(signature("boom", "Error").is_none());
    }

    #[test]
    fn only_the_last_lines_count_and_long_text_is_cut() {
        let head: String = (0..50).map(|i| format!("noise line {}\n", "x".repeat(i + 1))).collect();
        let tail: String = (0..LINES).map(|i| format!("cause {}\n", "y".repeat(i + 1))).collect();
        assert_eq!(signature("pane", &format!("{head}{tail}")), signature("pane", &tail));
        let huge = format!("{}\nfinal error here", "z".repeat(TEXT_MAX * 3));
        assert!(signature("pane", &huge).is_some());
    }

    #[test]
    fn counts_per_day_and_dedupes_the_same_event() {
        let mut s = Seen::default();
        let h1 = s.note("run-1", "k000000000000001", "2026-12-14", 100);
        assert_eq!(h1, Hit { count: 1, prev: None });
        let h2 = s.note("run-2", "k000000000000001", "2026-12-15", 200);
        assert_eq!(h2, Hit { count: 2, prev: Some(100) });
        assert_eq!(s.note("run-2", "k000000000000001", "2026-12-15", 300), Hit { count: 2, prev: Some(100) });
        let h3 = s.note("run-3", "k000000000000001", "2026-12-15", 400);
        assert_eq!(h3, Hit { count: 3, prev: Some(200) });
        assert_eq!(s.keys[0].1.days, vec![("2026-12-14".to_string(), 1), ("2026-12-15".to_string(), 2)]);
        assert_eq!(Seen::from_value(&s.to_value()), s);
        assert_eq!(Seen::from_value(&json!({"v": 0, "keys": {}})), Seen::default());
    }

    #[test]
    fn the_store_stays_small() {
        let mut s = Seen::default();
        for i in 0..(KEYS_MAX + 50) {
            s.note(&format!("id{i}"), &format!("{i:016}"), "2026-12-15", i as i64 + 1);
        }
        assert_eq!(s.keys.len(), KEYS_MAX);
        assert_eq!(s.ids.len(), IDS_MAX);
        assert!(s.keys.iter().all(|(_, r)| r.last > 50));
        let mut d = Seen::default();
        for i in 0..(DAYS_MAX + 10) {
            d.note(&format!("x{i}"), "k000000000000001", &format!("2026-{:02}-{:02}", 1 + i / 28, 1 + i % 28), i as i64 + 1);
        }
        assert_eq!(d.keys[0].1.days.len(), DAYS_MAX);
    }

    #[test]
    fn the_channel_counts_through_the_file() {
        let dir = std::env::temp_dir().join(format!("ccm-errseen-{}", crate::util::uuid()));
        std::fs::create_dir_all(&dir).unwrap();
        let file = file_in(&dir);
        let p = dir.to_string_lossy().to_string();
        assert_eq!(note_file(&file, &p, "run", "Gradle build failed: exit 1", "s1", "2026-12-15", 10), Some(Hit { count: 1, prev: None }));
        assert_eq!(note_file(&file, &p, "run", "Gradle build failed: exit 2", "s2", "2026-12-15", 20), Some(Hit { count: 2, prev: Some(10) }));
        assert_eq!(note_file(&file, &p, "run", "x", "s3", "15/12", 30), None);
        let raw = std::fs::read_to_string(&file).unwrap();
        assert!(!raw.contains("Gradle"));
        assert!(raw.contains("\"v\":1"));
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
