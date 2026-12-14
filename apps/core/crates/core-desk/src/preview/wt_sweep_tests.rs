use super::*;
use std::cell::RefCell;
use std::path::PathBuf;
use std::process::Command;

fn tmp(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("orrery sweep {tag}-{}-{}", std::process::id(), crate::util::now_ms() as u64));
    std::fs::create_dir_all(&dir).unwrap();
    PathBuf::from(crate::claude::strip_verbatim(&dir.canonicalize().unwrap()))
}

fn sh(dir: &Path, args: &[&str]) -> String {
    let out = Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(args)
        .env("GIT_AUTHOR_NAME", "t")
        .env("GIT_AUTHOR_EMAIL", "t@t")
        .env("GIT_COMMITTER_NAME", "t")
        .env("GIT_COMMITTER_EMAIL", "t@t")
        .output()
        .unwrap();
    assert!(out.status.success(), "{args:?}: {}", String::from_utf8_lossy(&out.stderr));
    String::from_utf8_lossy(&out.stdout).to_string()
}

fn commit(dir: &Path, file: &str) {
    std::fs::write(dir.join(file), file).unwrap();
    sh(dir, &["add", file]);
    sh(dir, &["commit", "-q", "-m", file]);
}

struct Repo {
    base: PathBuf,
    main: PathBuf,
}

impl Repo {
    fn new(tag: &str) -> Repo {
        let base = tmp(tag);
        let main = base.join("main repo");
        std::fs::create_dir_all(&main).unwrap();
        sh(&main, &["init", "-q", "-b", "master"]);
        std::fs::write(main.join(".gitignore"), "node_modules/\n").unwrap();
        sh(&main, &["add", ".gitignore"]);
        sh(&main, &["commit", "-q", "-m", "init"]);
        Repo { base, main }
    }

    fn wt(&self, branch: &str, merge: bool) -> PathBuf {
        let path = self.base.join(format!("wt {branch}"));
        sh(&self.main, &["worktree", "add", "-q", "-b", branch, &path.to_string_lossy()]);
        commit(&path, &format!("{}.txt", branch.replace('/', "-")));
        if merge {
            sh(&self.main, &["merge", "-q", "--no-ff", "-m", "m", branch]);
        }
        path
    }

    fn row(&self, out: &Value, path: &Path) -> Value {
        out["repos"].as_array().unwrap().iter().flat_map(|r| r["worktrees"].as_array().unwrap().clone()).find(|w| key(w["path"].as_str().unwrap()) == key(&path.to_string_lossy())).unwrap()
    }
}

impl Drop for Repo {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.base);
    }
}

fn later() -> f64 {
    crate::util::now_ms() + 30.0 * DAY_MS
}

fn reasons(w: &Value) -> Vec<String> {
    w["reasons"].as_array().unwrap().iter().map(|r| r.as_str().unwrap().to_string()).collect()
}

#[test]
fn parses_porcelain_with_flags_and_detached_heads() {
    let text = "worktree F:/r\nHEAD aaa\nbranch refs/heads/master\n\nworktree F:/r-wt/a\nHEAD bbb\nbranch refs/heads/feat/a\nlocked reason\n\nworktree F:/gone\nHEAD ccc\ndetached\nprunable gitdir file points to non-existent location\n";
    let list = parse_porcelain(text);
    assert_eq!(list.len(), 3);
    assert_eq!(list[0].branch.as_deref(), Some("master"));
    assert!(list[1].locked && !list[1].prunable);
    assert_eq!(list[1].branch.as_deref(), Some("feat/a"));
    assert!(list[2].branch.is_none() && list[2].prunable);
}

#[test]
fn verdict_needs_merged_clean_no_link_and_idle() {
    let now = 100.0 * DAY_MS;
    let base = Facts { branch: Some("a".into()), merged: Some("master".into()), clean: Some(true), link: Link::None, locked: false, missing: false, is_base: false, last_commit: Some(10.0 * DAY_MS) };
    let (ok, why, idle) = verdict(&base, Some(80.0 * DAY_MS), false, now);
    assert!(ok, "{why:?}");
    assert_eq!(idle, Some(20.0));
    assert_eq!(verdict(&base, Some(90.0 * DAY_MS), false, now).1, vec!["recent"]);
    assert_eq!(verdict(&base, None, true, now).1, vec!["open"]);
    let bad = Facts { merged: None, clean: Some(false), link: Link::Found, locked: true, ..base };
    assert_eq!(verdict(&bad, None, false, now).1, vec!["locked", "notMerged", "dirty", "link"]);
    let big = Facts { link: Link::TooBig, clean: None, branch: None, merged: Some("master".into()), locked: false, missing: false, is_base: false, last_commit: None };
    assert_eq!(verdict(&big, None, false, now).1, vec!["unknown", "tooBig"]);
}

#[test]
fn inside_matches_whole_segments_only() {
    assert!(inside("F:\\w\\wt a\\src", "F:/w/wt a"));
    assert!(inside("F:/w/wt a/", "F:/w/wt a"));
    assert!(!inside("F:/w/wt ab", "F:/w/wt a"));
    assert!(!inside("F:/w", ""));
}

#[test]
fn scan_classifies_merged_dirty_unmerged_open_and_recent() {
    let r = Repo::new("scan");
    let merged = r.wt("feat/merged", true);
    let dirty = r.wt("feat/dirty", true);
    std::fs::write(dirty.join("wip.txt"), "x").unwrap();
    let unmerged = r.wt("feat/unmerged", false);
    let open = r.wt("feat/open", true);
    let recent = r.wt("feat/recent", true);
    let now = later();
    let act = Activity { sessions: vec![(recent.join("src").to_string_lossy().into_owned(), now - DAY_MS), (merged.to_string_lossy().into_owned(), now - 20.0 * DAY_MS)], busy: vec![open.to_string_lossy().into_owned()] };
    let roots = vec![r.main.to_string_lossy().into_owned(), merged.to_string_lossy().into_owned()];
    let out = scan(&roots, &act, now);
    assert_eq!(out["repos"].as_array().unwrap().len(), 1);
    let m = r.row(&out, &merged);
    assert_eq!(m["eligible"], true, "{m}");
    assert_eq!(m["mergedInto"], "master");
    assert_eq!(m["base"], "master");
    assert_eq!(m["idleDays"], 20.0);
    assert!(m["lastCommit"]["sha"].as_str().unwrap().len() >= 7);
    assert_eq!(reasons(&r.row(&out, &dirty)), vec!["dirty"]);
    assert_eq!(reasons(&r.row(&out, &unmerged)), vec!["notMerged"]);
    assert_eq!(reasons(&r.row(&out, &open)), vec!["open"]);
    assert_eq!(reasons(&r.row(&out, &recent)), vec!["recent"]);
    let fresh = scan(&roots, &Activity::default(), crate::util::now_ms());
    assert!(reasons(&r.row(&fresh, &merged)).contains(&"recent".to_string()));
}

#[cfg(windows)]
#[test]
fn a_junction_inside_an_ignored_folder_blocks_the_worktree() {
    let r = Repo::new("junction");
    let wt = r.wt("feat/link", true);
    let outside = r.base.join("keep me");
    std::fs::create_dir_all(&outside).unwrap();
    std::fs::write(outside.join("data.txt"), "precious").unwrap();
    std::fs::create_dir_all(wt.join("node_modules")).unwrap();
    let link = wt.join("node_modules").join("pkg");
    let ok = Command::new("cmd").args(["/C", "mklink", "/J"]).arg(&link).arg(&outside).output().unwrap().status.success();
    assert!(ok);
    assert_eq!(link_check(&wt, 1000), Link::Found);
    let out = scan(&[r.main.to_string_lossy().into_owned()], &Activity::default(), later());
    assert_eq!(reasons(&r.row(&out, &wt)), vec!["link"]);
    let res = remove(&[wt.to_string_lossy().into_owned()], &Activity::default(), later(), &|_| true);
    assert_eq!(res["error"], "nothing");
    assert!(wt.is_dir());
    assert_eq!(std::fs::read_to_string(outside.join("data.txt")).unwrap(), "precious");
    let _ = std::fs::remove_dir(&link);
}

#[test]
fn link_check_stops_at_the_entry_cap() {
    let dir = tmp("cap");
    for i in 0..5 {
        std::fs::write(dir.join(format!("f{i}")), "").unwrap();
    }
    assert_eq!(link_check(&dir, 3), Link::TooBig);
    assert_eq!(link_check(&dir, 10), Link::None);
    assert_eq!(link_check(&dir.join("nope"), 10), Link::Found);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn remove_asks_first_and_cancel_keeps_everything() {
    let r = Repo::new("cancel");
    let wt = r.wt("feat/a", true);
    let asked = RefCell::new(Value::Null);
    let res = remove(&[wt.to_string_lossy().into_owned()], &Activity::default(), later(), &|a| {
        *asked.borrow_mut() = a.clone();
        false
    });
    assert_eq!(res["error"], "cancelled");
    assert!(wt.is_dir());
    let ask = asked.borrow();
    assert_eq!(ask["kind"], "wtsweep");
    assert_eq!(ask["a"], "1");
    let lines: Vec<&str> = ask["lines"].as_array().unwrap().iter().map(|l| l.as_str().unwrap()).collect();
    assert!(lines[0].contains("worktree remove --") && !lines[0].contains("--force"));
    assert!(lines[1].ends_with("branch -d -- feat/a"));
}

#[test]
fn remove_deletes_only_eligible_worktrees_and_merged_branches() {
    let r = Repo::new("remove");
    let good = r.wt("feat/good", true);
    let dirty = r.wt("feat/dirty", true);
    std::fs::write(dirty.join("wip.txt"), "x").unwrap();
    let unmerged = r.wt("feat/unmerged", false);
    let paths: Vec<String> = [&good, &dirty, &unmerged].iter().map(|p| p.to_string_lossy().into_owned()).collect();
    let res = remove(&paths, &Activity::default(), later(), &|_| true);
    assert_eq!(res["ok"], true, "{res}");
    let results = res["results"].as_array().unwrap();
    assert_eq!(results.len(), 1);
    assert_eq!(results[0]["removed"], true);
    assert_eq!(results[0]["branch"], "deleted");
    assert!(!good.exists());
    assert!(dirty.join("wip.txt").is_file() && unmerged.is_dir());
    let skipped: Vec<Vec<String>> = res["skipped"].as_array().unwrap().iter().map(reasons).collect();
    assert_eq!(skipped, vec![vec!["dirty".to_string()], vec!["notMerged".to_string()]]);
    let branches = sh(&r.main, &["branch", "--list"]);
    assert!(!branches.contains("feat/good") && branches.contains("feat/unmerged") && branches.contains("feat/dirty"));
    assert_eq!(remove(&[], &Activity::default(), later(), &|_| true)["error"], "invalid");
}

#[test]
fn activity_reads_the_request() {
    let act = Activity::from_req(&json!({"sessions": [{"cwd": "F:/w/a", "at": 5.0}, {"cwd": 1}], "busy": ["F:/w/b", 3]}));
    assert_eq!(act.sessions, vec![("F:/w/a".to_string(), 5.0)]);
    assert_eq!(act.busy, vec!["F:/w/b".to_string()]);
    assert_eq!(act.last_in("F:/w/a"), Some(5.0));
    assert!(act.held("F:\\w\\b"));
}
