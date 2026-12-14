use crate::{js, Desk, DeskEnv};
use serde_json::{json, Value};
use std::path::{Path, PathBuf};

const MODULE: &str = "jin-kit";
const MAX_INDEX_BYTES: u64 = 4 * 1024 * 1024;
const MAX_MODULES: usize = 2000;
const MAX_RULES: usize = 1500;

fn claude_dir(config: Option<String>, home: Option<String>) -> Option<PathBuf> {
    let pick = |v: Option<String>| v.map(|s| s.trim().to_string()).filter(|s| !s.is_empty());
    if let Some(c) = pick(config) {
        return Some(PathBuf::from(c));
    }
    pick(home).map(|h| PathBuf::from(h).join(".claude"))
}

fn base_dir() -> Option<PathBuf> {
    claude_dir(
        std::env::var("CLAUDE_CONFIG_DIR").ok(),
        std::env::var("HOME").ok().or_else(|| std::env::var("USERPROFILE").ok()),
    )
}

fn library_dir(base: &Path) -> PathBuf {
    match std::env::var("JIN_LIBRARY").ok().map(|s| s.trim().to_string()).filter(|s| !s.is_empty()) {
        Some(p) => PathBuf::from(p),
        None => base.join("jin-library"),
    }
}

fn read_capped(path: &Path, max: u64) -> Option<String> {
    let meta = std::fs::metadata(path).ok()?;
    if !meta.is_file() || meta.len() > max {
        return None;
    }
    std::fs::read_to_string(path).ok()
}

pub fn parse_modules(text: &str) -> Vec<Value> {
    let Ok(root) = serde_json::from_str::<Value>(text) else { return Vec::new() };
    let Some(list) = root.get("modules").and_then(Value::as_array) else { return Vec::new() };
    list.iter()
        .filter_map(|m| {
            let id = m.get("id")?.as_str()?;
            if id.is_empty() {
                return None;
            }
            let platform = m.get("platform").and_then(Value::as_str).unwrap_or("");
            let summary = m.get("summary").and_then(Value::as_str).unwrap_or("");
            let tags: Vec<Value> = m
                .get("tags")
                .and_then(Value::as_array)
                .map(|t| t.iter().filter_map(Value::as_str).take(12).map(|s| json!(js::slice(s, 40))).collect())
                .unwrap_or_default();
            Some(json!({"id": js::slice(id, 120), "platform": js::slice(platform, 40), "summary": js::slice(summary, 300), "tags": tags}))
        })
        .take(MAX_MODULES)
        .collect()
}

pub fn parse_rules(text: &str, out: &mut Vec<Value>) {
    for line in text.lines() {
        if line.trim().is_empty() || line.starts_with('#') {
            continue;
        }
        let cols: Vec<&str> = line.split('\t').collect();
        let avoid = cols.first().map(|s| s.trim()).unwrap_or("");
        let uses = cols.get(1).map(|s| s.trim()).unwrap_or("");
        if avoid.is_empty() || uses.is_empty() {
            continue;
        }
        let strict = cols.get(4).map(|s| s.trim() == "y").unwrap_or(false);
        out.push(json!({"avoid": js::slice(avoid, 200), "use": js::slice(uses, 200), "strict": strict}));
    }
}

fn read_rules(dir: &Path) -> Vec<Value> {
    let Ok(rd) = std::fs::read_dir(dir) else { return Vec::new() };
    let mut files: Vec<PathBuf> = rd.filter_map(|e| e.ok()).map(|e| e.path()).filter(|p| p.extension().is_some_and(|x| x == "tsv")).collect();
    files.sort();
    let mut out = Vec::new();
    for f in files {
        if let Some(text) = read_capped(&f, 512 * 1024) {
            parse_rules(&text, &mut out);
        }
    }
    out.truncate(MAX_RULES);
    out
}

pub fn register(desk: &mut Desk, _env: &DeskEnv) {
    desk.on(MODULE, "ccm:jin-lib-index", |_, _| {
        let Some(base) = base_dir() else { return Ok(Value::Null) };
        let Some(text) = read_capped(&library_dir(&base).join("index.json"), MAX_INDEX_BYTES) else { return Ok(Value::Null) };
        let modules = parse_modules(&text);
        Ok(if modules.is_empty() { Value::Null } else { Value::Array(modules) })
    });
    desk.on(MODULE, "ccm:jin-glossary", |_, _| {
        let Some(base) = base_dir() else { return Ok(Value::Null) };
        let rules = read_rules(&base.join("jin").join("claude").join("glossary"));
        Ok(if rules.is_empty() { Value::Null } else { Value::Array(rules) })
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn config_dir_wins_over_home() {
        assert_eq!(claude_dir(Some("/c".into()), Some("/h".into())), Some(PathBuf::from("/c")));
        assert_eq!(claude_dir(None, Some("/h".into())), Some(PathBuf::from("/h/.claude")));
        assert_eq!(claude_dir(Some("  ".into()), None), None);
    }

    #[test]
    fn modules_keep_id_platform_summary_tags_only() {
        let text = r#"{"modules":[{"id":"android/ads-aoa","platform":"android","summary":"App Open","tags":["ads","aoa"],"path":"/secret/x","requires":["a"]},{"platform":"x"},{"id":""}]}"#;
        let got = parse_modules(text);
        assert_eq!(got.len(), 1);
        assert_eq!(got[0]["id"], "android/ads-aoa");
        assert_eq!(got[0]["tags"], json!(["ads", "aoa"]));
        assert!(got[0].get("path").is_none());
    }

    #[test]
    fn modules_bad_json_is_empty() {
        assert!(parse_modules("not json").is_empty());
        assert!(parse_modules("{}").is_empty());
    }

    #[test]
    fn rules_skip_header_blank_and_incomplete() {
        let mut out = Vec::new();
        parse_rules("# avoid\tuse\n\ntrần\tmax\t31/08\tnote\ty\tsrc\nkho\tcache\t1\t\t\t\nonly\n\tx\n", &mut out);
        assert_eq!(out.len(), 2);
        assert_eq!(out[0], json!({"avoid": "trần", "use": "max", "strict": true}));
        assert_eq!(out[1]["strict"], false);
    }

    #[test]
    fn missing_dir_gives_no_rules() {
        assert!(read_rules(Path::new("/nonexistent/jin/glossary")).is_empty());
    }

    #[test]
    fn rules_read_every_tsv_in_dir() {
        let dir = std::env::temp_dir().join(format!("ccm-jin-kit-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("a.tsv"), "x\ty\t\t\ty\t\n").unwrap();
        std::fs::write(dir.join("b.tsv"), "m\tn\t\t\t\t\n").unwrap();
        std::fs::write(dir.join("c.md"), "q\tr\n").unwrap();
        let rules = read_rules(&dir);
        std::fs::remove_dir_all(&dir).ok();
        assert_eq!(rules.len(), 2);
    }
}
