use crate::js;
use crate::preview::paths::root_key;
use crate::util::write_atomic;
use serde_json::{json, Map, Value};
use sha1::{Digest, Sha1};
use std::path::{Path, PathBuf};

pub const DIR: &str = "build-check";
pub const HISTORY_MAX: usize = 30;
pub const SKIPS_MAX: usize = 50;
const FILE_MAX_BYTES: u64 = 24 * 1024 * 1024;

#[derive(Clone, Default)]
pub struct Doc {
    pub certs: Map<String, Value>,
    pub skips: Vec<String>,
    pub history: Vec<Value>,
}

impl Doc {
    pub fn cert(&self, app: &str) -> Option<String> {
        self.certs.get(app).and_then(|c| c["sha256"].as_str()).map(String::from)
    }

    pub fn set_cert(&mut self, app: &str, sha: &str, at: i64) {
        self.certs.insert(app.to_string(), json!({"sha256": sha, "at": at}));
    }

    pub fn is_skipped(&self, key: &str) -> bool {
        self.skips.iter().any(|k| k == key)
    }

    pub fn skip(&mut self, key: &str) {
        if self.is_skipped(key) {
            return;
        }
        self.skips.push(key.to_string());
        while self.skips.len() > SKIPS_MAX {
            self.skips.remove(0);
        }
    }

    pub fn record(&mut self, entry: Value) {
        let key = entry["key"].as_str().unwrap_or("").to_string();
        self.history.retain(|e| e["key"].as_str() != Some(key.as_str()));
        self.history.push(entry);
        while self.history.len() > HISTORY_MAX {
            self.history.remove(0);
        }
    }

    pub fn find(&self, key: &str) -> Option<&Value> {
        self.history.iter().find(|e| e["key"].as_str() == Some(key))
    }

    pub fn find_id(&self, id: &str) -> Option<&Value> {
        self.history.iter().find(|e| e["id"].as_str() == Some(id))
    }

    fn to_value(&self) -> Value {
        json!({"certs": self.certs, "skips": self.skips, "history": self.history})
    }

    fn from_value(v: &Value) -> Doc {
        Doc {
            certs: v.get("certs").and_then(Value::as_object).cloned().unwrap_or_default(),
            skips: v.get("skips").and_then(Value::as_array).map(|a| a.iter().filter_map(|s| s.as_str().map(String::from)).collect()).unwrap_or_default(),
            history: v.get("history").and_then(Value::as_array).map(|a| a.iter().filter(|e| e["key"].is_string() && e["id"].is_string()).cloned().collect()).unwrap_or_default(),
        }
    }
}

pub struct Store {
    dir: PathBuf,
}

impl Store {
    pub fn new(data_dir: &Path) -> Self {
        Store { dir: data_dir.join(DIR) }
    }

    pub fn file_of(&self, root: &str) -> PathBuf {
        let hex: String = Sha1::digest(root_key(root).as_bytes()).iter().map(|b| format!("{b:02x}")).collect();
        self.dir.join(format!("{hex}.json"))
    }

    pub fn load(&self, root: &str) -> Doc {
        let file = self.file_of(root);
        match std::fs::metadata(&file) {
            Ok(m) if m.len() <= FILE_MAX_BYTES => std::fs::read_to_string(&file).ok().and_then(|t| js::parse(&t)).map(|v| Doc::from_value(&v)).unwrap_or_default(),
            _ => Doc::default(),
        }
    }

    pub fn save(&self, root: &str, doc: &Doc) -> bool {
        std::fs::create_dir_all(&self.dir).is_ok() && write_atomic(&self.file_of(root), &js::stringify(&doc.to_value())).is_ok()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(id: &str, key: &str) -> Value {
        json!({"id": id, "key": key})
    }

    #[test]
    fn record_replaces_same_build_and_caps() {
        let mut d = Doc::default();
        d.record(entry("1", "k"));
        d.record(entry("2", "k"));
        assert_eq!(d.history.len(), 1);
        assert_eq!(d.history[0]["id"], "2");
        for i in 0..40 {
            d.record(entry(&format!("x{i}"), &format!("k{i}")));
        }
        assert_eq!(d.history.len(), HISTORY_MAX);
        assert!(d.find("k39").is_some());
        assert!(d.find("k0").is_none());
    }

    #[test]
    fn skip_cert_and_roundtrip() {
        let tmp = std::env::temp_dir().join(format!("ccm-bc-{}", crate::util::uuid()));
        let st = Store::new(&tmp);
        let mut d = Doc::default();
        d.set_cert("com.a", "AA", 5);
        d.skip("k1");
        d.skip("k1");
        d.record(entry("1", "k1"));
        assert!(st.save("/p/proj", &d));
        let back = st.load("/p/proj");
        assert_eq!(back.cert("com.a").as_deref(), Some("AA"));
        assert_eq!(back.cert("com.b"), None);
        assert!(back.is_skipped("k1"));
        assert_eq!(back.skips.len(), 1);
        assert!(back.find_id("1").is_some());
        assert!(st.load("/other").history.is_empty());
        let _ = std::fs::remove_dir_all(&tmp);
    }

    #[test]
    fn corrupt_file_is_empty() {
        let tmp = std::env::temp_dir().join(format!("ccm-bc-{}", crate::util::uuid()));
        let st = Store::new(&tmp);
        std::fs::create_dir_all(&tmp.join(DIR)).unwrap();
        std::fs::write(st.file_of("/p"), "{nope").unwrap();
        assert!(st.load("/p").history.is_empty());
        let _ = std::fs::remove_dir_all(&tmp);
    }
}
