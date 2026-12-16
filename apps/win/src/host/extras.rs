use serde_json::{Map, Value};
use std::path::{Component, Path, PathBuf};

pub const PNG_MAGIC: &[u8] = b"\x89PNG\r\n\x1a\n";
pub const PAGE_PREFS_KEY: &str = "ccm.native.win.prefs";
pub const PAGE_STORAGE_MAX: u64 = 4 * 1024 * 1024;

pub fn is_png(bytes: &[u8]) -> bool {
    bytes.len() > PNG_MAGIC.len() && bytes.starts_with(PNG_MAGIC)
}

pub fn page_storage(dir: Option<&Path>) -> Option<Map<String, Value>> {
    let path = dir?.join(crate::vm::prefs::FILE);
    let mut out = Map::new();
    match std::fs::metadata(&path) {
        Ok(m) if m.len() > PAGE_STORAGE_MAX => return None,
        Ok(_) => {}
        Err(_) => return Some(out),
    }
    let raw = std::fs::read_to_string(&path).ok()?;
    serde_json::from_str::<Value>(&raw).ok().filter(Value::is_object)?;
    out.insert(PAGE_PREFS_KEY.to_owned(), Value::String(raw));
    Some(out)
}

pub fn resource_path(base: &Path, rel: &str) -> Option<PathBuf> {
    let rel = Path::new(rel);
    if rel.as_os_str().is_empty() || !rel.components().all(|c| matches!(c, Component::Normal(_))) {
        return None;
    }
    let full = base.join(rel);
    full.exists().then_some(full)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn png_check_needs_the_magic() {
        assert!(is_png(b"\x89PNG\r\n\x1a\n\0\0"));
        assert!(!is_png(PNG_MAGIC));
        assert!(!is_png(b"GIF89a....."));
    }

    #[test]
    fn page_storage_exports_prefs_as_one_string_key() {
        let dir = std::env::temp_dir().join(format!("orrery-win-page-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap_or_default();
        assert_eq!(page_storage(Some(&dir)).map(|m| m.len()), Some(0));
        std::fs::write(dir.join(crate::vm::prefs::FILE), "{\"theme\":\"galaxy\"}").unwrap_or_default();
        let m = page_storage(Some(&dir)).unwrap_or_default();
        assert_eq!(m.get(PAGE_PREFS_KEY).and_then(Value::as_str), Some("{\"theme\":\"galaxy\"}"));
        std::fs::write(dir.join(crate::vm::prefs::FILE), "[1]").unwrap_or_default();
        assert!(page_storage(Some(&dir)).is_none());
        assert!(page_storage(None).is_none());
        assert!(resource_path(&dir, crate::vm::prefs::FILE).is_some());
        assert!(resource_path(&dir, "../x").is_none() && resource_path(&dir, "/etc/hosts").is_none() && resource_path(&dir, "").is_none());
        assert!(resource_path(&dir, "missing.txt").is_none());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
