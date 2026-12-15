use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use regex::Regex;

fn dir_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r#"((?:[A-Za-z]:)?[\\/][^'"\r\n]*?[\\/]_npx[\\/][0-9a-fA-F]{8,64})[\\/]package\.json"#).expect("npx cache regex"))
}

pub fn broken_dir(text: &str) -> Option<PathBuf> {
    if !text.contains("ENOENT") {
        return None;
    }
    let raw = dir_re().captures(text)?.get(1)?.as_str();
    let dir = PathBuf::from(raw);
    let under_npx = dir.parent().and_then(Path::file_name).is_some_and(|n| n == "_npx");
    (dir.is_absolute() && under_npx).then_some(dir)
}

pub fn heal(text: &str) -> bool {
    match broken_dir(text) {
        Some(dir) if dir.is_dir() && !dir.join("package.json").exists() => std::fs::remove_dir_all(&dir).is_ok(),
        _ => false,
    }
}
