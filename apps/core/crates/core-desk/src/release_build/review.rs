use crate::js;
use crate::preview::paths::root_key;
use crate::util::write_atomic;
use serde_json::{json, Value};
use sha1::{Digest, Sha1};
use std::path::{Path, PathBuf};

pub const DIR: &str = "release-review";
pub const ITEMS_MAX: usize = 60;
pub const STATUSES: [&str; 4] = ["uploaded", "inReview", "approved", "rejected"];
const TEXT_MAX: usize = 64;
const FILE_MAX: u64 = 128 * 1024;

fn clean_text(v: &Value) -> Option<String> {
    let s = v.as_str()?.trim();
    (!s.is_empty() && js::len(s) <= TEXT_MAX && !s.chars().any(char::is_control)).then(|| s.to_string())
}

fn clean_item(v: &Value) -> Option<Value> {
    let app = clean_text(&v["app"])?;
    let version = clean_text(&v["version"])?;
    let status = v["status"].as_str().filter(|s| STATUSES.contains(s))?;
    let since = v["since"].as_i64().filter(|n| *n > 0)?;
    let at = v["at"].as_i64().filter(|n| *n > 0).unwrap_or(since);
    Some(json!({"app": app, "version": version, "status": status, "since": since, "at": at, "source": "manual"}))
}

pub fn clean_doc(v: &Value) -> Vec<Value> {
    let mut items: Vec<Value> = v["items"].as_array().map(|a| a.iter().filter_map(clean_item).collect()).unwrap_or_default();
    if items.len() > ITEMS_MAX {
        items.drain(..items.len() - ITEMS_MAX);
    }
    items
}

pub fn set_status(items: &mut Vec<Value>, app: &Value, version: &Value, status: &Value, now: i64) -> Result<(), &'static str> {
    let (Some(app), Some(version)) = (clean_text(app), clean_text(version)) else { return Err("invalid") };
    let pos = items.iter().position(|i| i["app"] == json!(app) && i["version"] == json!(version));
    if status.is_null() {
        if let Some(p) = pos {
            items.remove(p);
        }
        return Ok(());
    }
    let Some(status) = status.as_str().filter(|s| STATUSES.contains(s)) else { return Err("invalid") };
    match pos {
        Some(p) if items[p]["status"] == json!(status) => {
            items[p]["at"] = json!(now);
        }
        Some(p) => {
            items[p] = json!({"app": app, "version": version, "status": status, "since": now, "at": now, "source": "manual"});
        }
        None => {
            items.push(json!({"app": app, "version": version, "status": status, "since": now, "at": now, "source": "manual"}));
            if items.len() > ITEMS_MAX {
                items.remove(0);
            }
        }
    }
    Ok(())
}

pub struct Store {
    dir: PathBuf,
}

impl Store {
    pub fn new(data_dir: &Path) -> Self {
        Store { dir: data_dir.join(DIR) }
    }

    fn file(&self, root: &str) -> PathBuf {
        let mut h = Sha1::new();
        h.update(root_key(root).as_bytes());
        let hex: String = h.finalize().iter().map(|b| format!("{b:02x}")).collect();
        self.dir.join(format!("{hex}.json"))
    }

    pub fn load(&self, root: &str) -> Vec<Value> {
        let f = self.file(root);
        if std::fs::metadata(&f).map(|m| m.len() > FILE_MAX).unwrap_or(true) {
            return Vec::new();
        }
        std::fs::read_to_string(&f).ok().and_then(|t| serde_json::from_str::<Value>(&t).ok()).map(|v| clean_doc(&v)).unwrap_or_default()
    }

    pub fn save(&self, root: &str, items: &[Value]) -> bool {
        if std::fs::create_dir_all(&self.dir).is_err() {
            return false;
        }
        write_atomic(&self.file(root), &json!({"items": items}).to_string()).is_ok()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn status_changes_reset_since_and_same_status_keeps_it() {
        let mut items = Vec::new();
        set_status(&mut items, &json!("/p/app"), &json!("1.4.2 (12)"), &json!("uploaded"), 100).unwrap();
        set_status(&mut items, &json!("/p/app"), &json!("1.4.2 (12)"), &json!("inReview"), 200).unwrap();
        assert_eq!(items[0]["since"], 200);
        set_status(&mut items, &json!("/p/app"), &json!("1.4.2 (12)"), &json!("inReview"), 300).unwrap();
        assert_eq!((items[0]["since"].as_i64(), items[0]["at"].as_i64()), (Some(200), Some(300)));
        assert_eq!(items[0]["source"], "manual");
        set_status(&mut items, &json!("/p/app"), &json!("1.4.2 (12)"), &Value::Null, 400).unwrap();
        assert!(items.is_empty());
    }

    #[test]
    fn rejects_bad_input_and_caps_the_list() {
        let mut items = Vec::new();
        assert_eq!(set_status(&mut items, &json!("/p"), &json!("1.0"), &json!("live"), 1), Err("invalid"));
        assert_eq!(set_status(&mut items, &json!(""), &json!("1.0"), &json!("approved"), 1), Err("invalid"));
        assert_eq!(set_status(&mut items, &json!("/p"), &json!("a\u{1}"), &json!("approved"), 1), Err("invalid"));
        for i in 0..(ITEMS_MAX + 5) {
            set_status(&mut items, &json!("/p"), &json!(format!("1.{i}")), &json!("approved"), 10 + i as i64).unwrap();
        }
        assert_eq!(items.len(), ITEMS_MAX);
        assert_eq!(items[0]["version"], "1.5");
    }

    #[test]
    fn clean_doc_drops_broken_rows() {
        let doc = json!({"items": [
            {"app": "/p", "version": "1.0", "status": "approved", "since": 5},
            {"app": "/p", "version": "1.1", "status": "nope", "since": 5},
            {"app": "/p", "version": "1.2", "status": "inReview"},
        ]});
        let items = clean_doc(&doc);
        assert_eq!(items.len(), 1);
        assert_eq!(items[0]["at"], 5);
    }

    #[test]
    fn store_round_trips() {
        let dir = std::env::temp_dir().join(format!("ccm-review-{}", crate::util::uuid()));
        let s = Store::new(&dir);
        let mut items = s.load("/p/root");
        set_status(&mut items, &json!("/p/root/app"), &json!("2.0"), &json!("approved"), 9).unwrap();
        assert!(s.save("/p/root", &items));
        assert_eq!(s.load("/p/root"), items);
        let _ = std::fs::remove_dir_all(dir);
    }
}
