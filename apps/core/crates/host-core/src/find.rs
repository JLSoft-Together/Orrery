use core_desk::preview::changes::toplevel;
use core_desk::preview::search as desk_search;
use serde_json::{Value, json};
use std::sync::Arc;
use std::sync::atomic::AtomicBool;

pub fn files(root: &str, max: usize) -> Value {
    let mut listed = crate::preview::files::list_files(root, max);
    if listed["source"] == "git" {
        if let Some(files) = listed.get_mut("files").and_then(Value::as_array_mut) {
            let base = std::path::Path::new(root);
            files.retain(|f| f.as_str().is_some_and(|p| base.join(p).is_file()));
        }
    }
    listed
}

pub fn search(dir: &str, query: &Value, signal: Arc<AtomicBool>) -> Value {
    match desk_search::clean_query(query) {
        Some(q) => desk_search::search(dir, &q, signal),
        None => json!({ "ok": false, "error": "bad-query" }),
    }
}

pub fn is_repo(dir: &str) -> bool {
    toplevel(dir).is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::{Path, PathBuf};
    use std::process::Command;

    fn git(dir: &Path, args: &[&str]) {
        let out = Command::new("git").arg("-C").arg(dir).args(["-c", "user.name=T", "-c", "user.email=t@x.y"]).args(args).output().expect("git");
        assert!(out.status.success(), "{args:?}: {}", String::from_utf8_lossy(&out.stderr));
    }

    fn repo(tag: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("host-find-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("src")).expect("dir");
        git(&dir, &["init", "-q", "-b", "main"]);
        std::fs::write(dir.join("a.txt"), "one\n// TODO: first\n").expect("write");
        std::fs::write(dir.join("src").join("b.rs"), "fn main() {}\n// FIXME later\n").expect("write");
        git(&dir, &["add", "."]);
        git(&dir, &["commit", "-q", "-m", "init"]);
        dir
    }

    #[test]
    fn lists_files_and_searches_a_temp_repo_from_the_top_and_from_a_subfolder() {
        let dir = repo("all");
        let root = dir.to_string_lossy().into_owned();
        assert!(is_repo(&root));
        let listed = files(&root, 100);
        assert_eq!(listed["files"], json!(["a.txt", "src/b.rs"]));
        let hit = search(&root, &json!({ "q": "TODO|FIXME", "regex": true, "caseSensitive": true, "word": true }), Arc::new(AtomicBool::new(false)));
        assert_eq!(hit["ok"], true, "{hit}");
        assert_eq!(hit["matches"].as_array().map(Vec::len), Some(2));
        let sub = dir.join("src").to_string_lossy().into_owned();
        let in_sub = search(&sub, &json!({ "q": "FIXME" }), Arc::new(AtomicBool::new(false)));
        assert_eq!(in_sub["matches"][0]["path"], "b.rs");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn deleted_files_and_submodule_entries_are_not_listed() {
        let dir = repo("gone");
        let root = dir.to_string_lossy().into_owned();
        std::fs::remove_file(dir.join("a.txt")).expect("rm");
        git(&dir, &["update-index", "--add", "--cacheinfo", "160000,0123456789012345678901234567890123456789,vendor/sub"]);
        let listed = files(&root, 100);
        assert_eq!(listed["files"], json!(["src/b.rs"]));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn case_insensitive_fixed_search_folds_vietnamese_letters_under_the_forced_c_locale() {
        let dir = repo("vi");
        std::fs::write(dir.join("v.txt"), "\u{110}\u{103}ng nh\u{1ead}p\n\u{111}\u{103}ng xu\u{1ea5}t\n").expect("write");
        git(&dir, &["add", "."]);
        let root = dir.to_string_lossy().into_owned();
        let hit = search(&root, &json!({ "q": "\u{111}\u{103}ng" }), Arc::new(AtomicBool::new(false)));
        assert_eq!(hit["matches"].as_array().map(Vec::len), Some(2), "{hit}");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn bad_queries_and_non_repos_report_errors() {
        let dir = repo("bad");
        let root = dir.to_string_lossy().into_owned();
        assert_eq!(search(&root, &json!({ "q": "" }), Arc::new(AtomicBool::new(false)))["error"], "bad-query");
        let cut = search(&root, &json!({ "q": "(", "regex": true }), Arc::new(AtomicBool::new(false)));
        assert_eq!(cut["ok"], false);
        let plain = std::env::temp_dir().join(format!("host-find-plain-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&plain);
        std::fs::create_dir_all(&plain).expect("dir");
        assert!(!is_repo(&plain.to_string_lossy()));
        let _ = std::fs::remove_dir_all(&dir);
        let _ = std::fs::remove_dir_all(&plain);
    }
}
