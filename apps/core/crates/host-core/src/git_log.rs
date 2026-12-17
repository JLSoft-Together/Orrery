use core_desk::preview::changes::toplevel;
use core_desk::preview::log as desk_log;
use serde_json::{Value, json};

pub fn refs(root: &str) -> Value {
    match toplevel(root) {
        Ok(top) => desk_log::list_refs(&top),
        Err(code) => json!({ "ok": false, "error": code }),
    }
}

pub fn page(root: &str, query: &Value) -> Value {
    desk_log::log_page(root, query)
}

pub fn commit(root: &str, hash: &str) -> Value {
    desk_log::commit_detail(root, &json!(hash))
}

pub fn contains(root: &str, hash: &str) -> Value {
    desk_log::branches_containing(root, &json!(hash))
}

pub fn diff(root: &str, hash: &str, path: &str, orig_path: Option<&str>) -> Value {
    let opts = json!({ "context": "hunks", "whitespace": "none" });
    let orig = orig_path.map(|o| json!(o));
    desk_log::commit_diff(root, &json!(hash), &json!(path), &opts, orig.as_ref())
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
        let dir = std::env::temp_dir().join(format!("host-git-log-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("dir");
        git(&dir, &["init", "-q", "-b", "main"]);
        std::fs::write(dir.join("a.txt"), "one\n").expect("write");
        git(&dir, &["add", "."]);
        git(&dir, &["commit", "-q", "-m", "first"]);
        std::fs::write(dir.join("a.txt"), "one\ntwo\n").expect("write");
        git(&dir, &["commit", "-q", "-am", "second"]);
        dir
    }

    #[test]
    fn reads_refs_page_commit_contains_and_diff_from_a_temp_repo() {
        let dir = repo("all");
        let root = dir.to_string_lossy().into_owned();
        let refs = refs(&root);
        assert_eq!(refs["ok"], true);
        assert_eq!(refs["head"]["branch"], "main");
        let page = page(&root, &json!({ "paths": [], "skip": 0 }));
        assert_eq!(page["ok"], true);
        let commits = page["commits"].as_array().expect("commits");
        assert_eq!(commits.len(), 2);
        assert_eq!(commits[0]["subject"], "second");
        let hash = commits[0]["hash"].as_str().expect("hash").to_owned();
        let detail = commit(&root, &hash);
        assert_eq!(detail["ok"], true);
        assert_eq!(detail["files"][0]["path"], "a.txt");
        let has = contains(&root, &hash);
        assert!(has["branches"].as_array().expect("branches").iter().any(|b| b == "main"));
        let d = diff(&root, &hash, "a.txt", None);
        assert_eq!(d["ok"], true);
        assert!(d["text"].as_str().unwrap_or_default().contains("+two"));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn opening_from_a_subfolder_uses_the_repo_top_so_file_diffs_resolve() {
        let dir = repo("sub");
        let sub = dir.join("src");
        std::fs::create_dir_all(&sub).expect("sub");
        std::fs::write(sub.join("b.txt"), "x\n").expect("write");
        git(&dir, &["add", "."]);
        git(&dir, &["commit", "-q", "-m", "third"]);
        let refs = refs(&sub.to_string_lossy());
        assert_eq!(refs["ok"], true);
        let root = refs["root"].as_str().expect("root").to_owned();
        assert!(!root.ends_with("src"));
        let page = page(&root, &json!({ "paths": [], "skip": 0 }));
        let hash = page["commits"][0]["hash"].as_str().expect("hash").to_owned();
        let d = diff(&root, &hash, "src/b.txt", None);
        assert!(d["text"].as_str().unwrap_or_default().contains("+x"), "{d}");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn hostile_hash_and_path_are_denied() {
        let dir = repo("deny");
        let root = dir.to_string_lossy().into_owned();
        assert_eq!(commit(&root, "--output=x")["ok"], false);
        assert_eq!(contains(&root, "HEAD; rm -rf /")["ok"], false);
        let page = page(&root, &json!({ "paths": [], "skip": 0 }));
        let hash = page["commits"][0]["hash"].as_str().expect("hash").to_owned();
        assert_eq!(diff(&root, &hash, "../outside.txt", None)["ok"], false);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_folder_that_is_not_a_repo_reports_not_ok() {
        let dir = std::env::temp_dir().join(format!("host-git-log-none-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("dir");
        assert_eq!(refs(&dir.to_string_lossy())["ok"], false);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
