use std::collections::VecDeque;
use std::path::{Path, PathBuf};

use serde_json::{json, Value};

pub const CHANNEL: &str = "ccm:files-search";
pub const MAX_RESULTS: usize = 50;
const MAX_VISITED: usize = 50_000;
const MAX_DEPTH: usize = 12;
const MAX_QUERY: usize = 200;
const SKIP: [&str; 14] = [".git", "node_modules", "target", "build", "dist", ".gradle", ".idea", ".next", ".dart_tool", "Pods", "DerivedData", ".venv", "__pycache__", ".cache"];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Hit {
    pub path: PathBuf,
    pub rel: String,
    name_hit: bool,
}

fn terms(query: &str) -> Vec<String> {
    query.chars().take(MAX_QUERY).collect::<String>().to_lowercase().split_whitespace().map(str::to_owned).collect()
}

pub fn search(root: &Path, query: &str, limit: usize) -> Vec<Hit> {
    let terms = terms(query);
    let limit = limit.clamp(1, MAX_RESULTS);
    if terms.is_empty() || !root.is_dir() {
        return Vec::new();
    }
    let mut hits: Vec<Hit> = Vec::new();
    let mut queue: VecDeque<(PathBuf, usize)> = VecDeque::from([(root.to_path_buf(), 0)]);
    let mut visited = 0usize;
    while let Some((dir, depth)) = queue.pop_front() {
        let Ok(read) = std::fs::read_dir(&dir) else { continue };
        let mut entries: Vec<_> = read.flatten().collect();
        entries.sort_by_key(|e| e.file_name());
        for e in entries {
            visited += 1;
            if visited > MAX_VISITED {
                return rank(hits, limit);
            }
            let name = e.file_name().to_string_lossy().into_owned();
            let Ok(kind) = e.file_type() else { continue };
            if kind.is_symlink() {
                continue;
            }
            let path = e.path();
            if kind.is_dir() {
                if depth < MAX_DEPTH && !SKIP.contains(&name.as_str()) {
                    queue.push_back((path, depth + 1));
                }
                continue;
            }
            let rel = path.strip_prefix(root).map(|r| r.to_string_lossy().replace('\\', "/")).unwrap_or_default();
            let low = rel.to_lowercase();
            if terms.iter().all(|t| low.contains(t.as_str())) {
                let base = name.to_lowercase();
                hits.push(Hit { path, rel, name_hit: terms.iter().any(|t| base.contains(t.as_str())) });
            }
        }
    }
    rank(hits, limit)
}

fn rank(mut hits: Vec<Hit>, limit: usize) -> Vec<Hit> {
    hits.sort_by(|a, b| b.name_hit.cmp(&a.name_hit).then(a.rel.len().cmp(&b.rel.len())).then(a.rel.cmp(&b.rel)));
    hits.truncate(limit);
    hits
}

pub fn dispatch(args: &[Value]) -> Result<Value, String> {
    let root = args.first().and_then(Value::as_str).map(PathBuf::from).filter(|p| p.is_absolute()).ok_or("root")?;
    let query = args.get(1).and_then(Value::as_str).unwrap_or("");
    let limit = args.get(2).and_then(Value::as_u64).map_or(MAX_RESULTS, |n| n as usize);
    let hits = search(&root, query, limit);
    Ok(Value::Array(hits.into_iter().map(|h| json!({ "path": h.path.to_string_lossy(), "rel": h.rel })).collect()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_files_by_all_terms_skips_heavy_dirs_and_ranks_name_hits_first() {
        let root = crate::config::test_temp_dir().join(format!("files-search-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        for d in ["src/rail", "node_modules/rail", "docs"] {
            std::fs::create_dir_all(root.join(d)).unwrap();
        }
        for f in ["src/rail/model.rs", "src/rail/rail_view.rs", "node_modules/rail/index.js", "docs/rail-notes.md"] {
            std::fs::write(root.join(f), b"x").unwrap();
        }
        let hits = search(&root, "RAIL", 50);
        let rels: Vec<&str> = hits.iter().map(|h| h.rel.as_str()).collect();
        assert_eq!(rels, ["docs/rail-notes.md", "src/rail/rail_view.rs", "src/rail/model.rs"]);
        assert_eq!(search(&root, "rail model", 50).len(), 1);
        assert_eq!(search(&root, "rail", 1).len(), 1);
        assert!(search(&root, "  ", 50).is_empty());
        assert!(dispatch(&[json!("relative"), json!("x")]).is_err());
        let out = dispatch(&[json!(root.to_string_lossy()), json!("notes")]).unwrap();
        assert_eq!(out[0]["rel"], "docs/rail-notes.md");
        let _ = std::fs::remove_dir_all(root);
    }
}
