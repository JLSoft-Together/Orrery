use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::Instant;

use super::heal::{absorb_dir, merge_lines};
use super::link::{self, is_link_dir, points_to, remove_link_dir, same_file};
use super::provision::{import_line, prepare};
use super::remove::{remove_account, remove_home};
use super::tests::tmp;
use super::Provider;

const ID: &str = "ab12cd34";

fn put(p: &Path, text: &str) {
    fs::create_dir_all(p.parent().unwrap()).unwrap();
    fs::write(p, text).unwrap();
}

fn snapshot(root: &Path) -> BTreeMap<PathBuf, Vec<u8>> {
    let mut out = BTreeMap::new();
    let mut stack = vec![root.to_path_buf()];
    while let Some(d) = stack.pop() {
        for e in fs::read_dir(&d).unwrap().map(Result::unwrap) {
            let p = e.path();
            let m = fs::symlink_metadata(&p).unwrap();
            if m.is_dir() {
                stack.push(p);
            } else if m.is_file() {
                out.insert(p.strip_prefix(root).unwrap().to_path_buf(), fs::read(&p).unwrap());
            }
        }
    }
    out
}

struct Fixture {
    root: PathBuf,
    d: PathBuf,
    h: PathBuf,
}

impl Fixture {
    fn new(name: &str) -> Self {
        let root = tmp(name);
        let d = root.join("dot claude é");
        let h = root.join("data").join("accounts").join("claude").join(ID).join("home");
        put(&d.join("projects").join("F--work").join("s1.jsonl"), "{\"a\":1}\n");
        put(&d.join("skills").join("jin").join("SKILL.md"), "# skill\n");
        put(&d.join("plugins").join("cache").join("p").join("x.js"), "x");
        put(&d.join("jin").join("hooks").join("h.js"), "h");
        put(&d.join("todos").join("t.json"), "[]");
        put(&d.join("history.jsonl"), "{\"d\":1}\n{\"d\":2}\n");
        put(&d.join("CLAUDE.md"), "# root\n");
        put(&d.join("RTK.md"), "# rtk\n");
        put(&d.join("settings.json"), "{}");
        put(&d.join(".credentials.json"), "{\"secret\":1}");
        put(&d.join("statsig").join("s"), "s");
        put(&d.join("settings.json.bak"), "old");
        fs::create_dir_all(d.join("empty-dir")).unwrap();
        Fixture { root, d, h }
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = remove_home(&self.h);
        let _ = fs::remove_dir_all(&self.root);
    }
}

#[test]
fn accounts_provision_links_and_is_idempotent() {
    let f = Fixture::new("prov");
    let r1 = prepare(Provider::Claude, &f.d, &f.h).unwrap();
    assert!(r1.warnings.iter().all(|w| w.contains("import path has spaces")), "{:?}", r1.warnings);
    for dir in ["projects", "skills", "plugins", "jin", "todos", "empty-dir"] {
        let p = f.h.join(dir);
        assert!(is_link_dir(&p), "{dir}");
        assert!(points_to(&p, &f.d.join(dir)), "{dir}");
    }
    assert_eq!(fs::read_to_string(f.h.join("skills").join("jin").join("SKILL.md")).unwrap(), "# skill\n");
    assert!(same_file(&f.d.join("history.jsonl"), &f.h.join("history.jsonl")).unwrap());
    assert!(same_file(&f.d.join("RTK.md"), &f.h.join("RTK.md")).unwrap());
    for private in [".credentials.json", "statsig", "settings.json", "settings.json.bak"] {
        assert!(fs::symlink_metadata(f.h.join(private)).is_err(), "{private}");
    }
    assert!(r1.skipped.contains(&"settings.json".to_string()));
    let snap_h = fs::read_dir(&f.h).unwrap().count();
    let r2 = prepare(Provider::Claude, &f.d, &f.h).unwrap();
    assert!(r2.linked.is_empty(), "{:?}", r2.linked);
    assert!(r2.healed.is_empty(), "{:?}", r2.healed);
    assert_eq!(r1.warnings, r2.warnings);
    assert_eq!(fs::read_dir(&f.h).unwrap().count(), snap_h);
}

#[test]
fn accounts_provision_import_line() {
    let root = tmp("import");
    let d = root.join("claude_root");
    let h = root.join("a").join(ID).join("home");
    put(&d.join("CLAUDE.md"), "# root\n");
    put(&h.join("CLAUDE.md"), "my own notes\n");
    let r = prepare(Provider::Claude, &d, &h).unwrap();
    assert!(r.warnings.is_empty(), "{:?}", r.warnings);
    assert_eq!(fs::read_to_string(h.join("CLAUDE.md")).unwrap(), import_line(&d));
    assert!(import_line(&d).starts_with('@') && !import_line(&d).contains('\\'));
    assert_eq!(fs::read_to_string(h.join("CLAUDE.md.orrery-bak")).unwrap(), "my own notes\n");
    let r2 = prepare(Provider::Claude, &d, &h).unwrap();
    assert!(r2.healed.is_empty() && r2.linked.is_empty(), "{r2:?}");
    remove_home(&h);
    fs::remove_dir_all(&root).unwrap();
}

#[test]
fn accounts_remove_keeps_shared_data() {
    let f = Fixture::new("remove");
    let before = snapshot(&f.d);
    prepare(Provider::Claude, &f.d, &f.h).unwrap();
    put(&f.h.join(".credentials.json"), "{\"acc\":1}");
    put(&f.h.join("cache").join("deep").join("c.bin"), "c");
    put(&f.h.join("settings.json"), "{}");
    let ro = f.h.join("cache").join("ro.txt");
    put(&ro, "ro");
    let mut perm = fs::metadata(&ro).unwrap().permissions();
    perm.set_readonly(true);
    fs::set_permissions(&ro, perm).unwrap();
    let base = f.h.parent().unwrap().join("base");
    put(&base.join("settings.json"), "{}");
    let r = remove_account(f.h.parent().unwrap());
    assert!(r.left.is_empty(), "{:?}", r.left);
    assert!(r.unlinked >= 6, "{r:?}");
    assert!(fs::symlink_metadata(&f.h).is_err());
    assert!(fs::symlink_metadata(f.h.parent().unwrap()).is_err());
    assert_eq!(snapshot(&f.d), before);
}

#[test]
fn accounts_remove_home_that_is_link_only_unlinks() {
    let root = tmp("homelink");
    let d = root.join("d");
    put(&d.join("keep.txt"), "keep");
    let h = root.join("home");
    link::dir_link(&d, &h).unwrap();
    let r = remove_home(&h);
    assert_eq!(r.unlinked, 1);
    assert_eq!(fs::read_to_string(d.join("keep.txt")).unwrap(), "keep");
    assert!(remove_link_dir(&d).is_err());
    fs::remove_dir_all(&root).unwrap();
}

#[test]
fn accounts_heal_real_dir_moves_files_into_shared() {
    let f = Fixture::new("heal-dir");
    prepare(Provider::Claude, &f.d, &f.h).unwrap();
    let p = f.h.join("projects");
    remove_link_dir(&p).unwrap();
    put(&p.join("F--work").join("s1.jsonl"), "from account\n");
    put(&p.join("F--work").join("s2.jsonl"), "new\n");
    put(&p.join("G--other").join("s3.jsonl"), "g\n");
    let r = prepare(Provider::Claude, &f.d, &f.h).unwrap();
    assert!(r.healed.contains(&"projects".to_string()), "{r:?}");
    assert!(is_link_dir(&p) && points_to(&p, &f.d.join("projects")));
    let shared = f.d.join("projects");
    assert_eq!(fs::read_to_string(shared.join("F--work").join("s1.jsonl")).unwrap(), "{\"a\":1}\n");
    assert_eq!(fs::read_to_string(shared.join("F--work").join(format!("s1.jsonl.from-{ID}"))).unwrap(), "from account\n");
    assert_eq!(fs::read_to_string(shared.join("F--work").join("s2.jsonl")).unwrap(), "new\n");
    assert_eq!(fs::read_to_string(shared.join("G--other").join("s3.jsonl")).unwrap(), "g\n");
    remove_link_dir(&f.h.join("todos")).unwrap();
    fs::create_dir(f.h.join("todos")).unwrap();
    let r = prepare(Provider::Claude, &f.d, &f.h).unwrap();
    assert!(r.healed.contains(&"todos".to_string()));
    assert!(is_link_dir(&f.h.join("todos")));
}

#[test]
fn accounts_heal_broken_hardlink_merges_lines() {
    let f = Fixture::new("heal-hl");
    prepare(Provider::Claude, &f.d, &f.h).unwrap();
    let own = f.h.join("history.jsonl");
    fs::remove_file(&own).unwrap();
    fs::write(&own, "{\"d\":1}\n{\"h\":1}\n{\"h\":1}\n{\"h\":2}").unwrap();
    assert!(!same_file(&f.d.join("history.jsonl"), &own).unwrap());
    let r = prepare(Provider::Claude, &f.d, &f.h).unwrap();
    assert!(r.healed.contains(&"history.jsonl".to_string()), "{r:?}");
    assert!(same_file(&f.d.join("history.jsonl"), &own).unwrap());
    assert_eq!(fs::read_to_string(f.d.join("history.jsonl")).unwrap(), "{\"d\":1}\n{\"d\":2}\n{\"h\":1}\n{\"h\":2}\n");
}

#[test]
fn accounts_merge_lines_adds_newline_and_skips_dupes() {
    let root = tmp("merge");
    let (a, b) = (root.join("a"), root.join("b"));
    fs::write(&a, "x\r\ny\nz\n").unwrap();
    fs::write(&b, "x\ny").unwrap();
    assert_eq!(merge_lines(&a, &b).unwrap(), 1);
    assert_eq!(fs::read_to_string(&b).unwrap(), "x\ny\nz\n");
    assert_eq!(merge_lines(&a, &b).unwrap(), 0);
    assert_eq!(merge_lines(&a, &root.join("missing")).unwrap(), 3);
    fs::remove_dir_all(&root).unwrap();
}

#[test]
fn accounts_absorb_empty_dir_and_dangling_junction() {
    let f = Fixture::new("dangling");
    prepare(Provider::Claude, &f.d, &f.h).unwrap();
    let real = f.root.join("empty-real");
    fs::create_dir(&real).unwrap();
    let a = absorb_dir(&real, &f.d.join("todos"), ID).unwrap();
    assert!(a.left.is_empty() && a.moved == 0);
    assert!(fs::symlink_metadata(&real).is_err());
    fs::remove_dir_all(f.d.join("empty-dir")).unwrap();
    assert!(is_link_dir(&f.h.join("empty-dir")));
    let r = prepare(Provider::Claude, &f.d, &f.h).unwrap();
    assert!(r.healed.iter().any(|x| x.starts_with("empty-dir")), "{r:?}");
    assert!(fs::symlink_metadata(f.h.join("empty-dir")).is_err());
}

#[test]
fn accounts_codex_layout_provision() {
    let root = tmp("codex");
    let d = root.join("codex");
    let h = root.join("acc").join(ID).join("home");
    put(&d.join("state_5.sqlite"), "db");
    put(&d.join("state_5.sqlite-wal"), "wal");
    put(&d.join("auth.json"), "{}");
    put(&d.join("sessions").join("2026").join("r.jsonl"), "r");
    put(&d.join("AGENTS.md"), "# a");
    let r = prepare(Provider::Codex, &d, &h).unwrap();
    assert!(r.warnings.is_empty(), "{:?}", r.warnings);
    assert!(fs::symlink_metadata(h.join("state_5.sqlite")).is_err());
    assert!(fs::symlink_metadata(h.join("state_5.sqlite-wal")).is_err());
    assert!(fs::symlink_metadata(h.join("auth.json")).is_err());
    assert!(is_link_dir(&h.join("sessions")));
    assert!(same_file(&d.join("history.jsonl"), &h.join("history.jsonl")).unwrap());
    assert!(same_file(&d.join("session_index.jsonl"), &h.join("session_index.jsonl")).unwrap());
    assert!(same_file(&d.join("AGENTS.md"), &h.join("AGENTS.md")).unwrap());
    remove_home(&h);
    assert_eq!(fs::read_to_string(d.join("sessions").join("2026").join("r.jsonl")).unwrap(), "r");
    fs::remove_dir_all(&root).unwrap();
}

#[test]
fn accounts_prepare_40_items_is_fast() {
    let root = tmp("perf");
    let d = root.join("d");
    let h = root.join("a").join(ID).join("home");
    for i in 0..34 {
        fs::create_dir_all(d.join(format!("dir{i}"))).unwrap();
    }
    for i in 0..6 {
        put(&d.join(format!("n{i}.md")), "x");
    }
    prepare(Provider::Claude, &d, &h).unwrap();
    let t = Instant::now();
    let r = prepare(Provider::Claude, &d, &h).unwrap();
    let ms = t.elapsed().as_millis();
    assert!(r.linked.is_empty());
    assert!(ms < 50, "{ms} ms");
    remove_home(&h);
    fs::remove_dir_all(&root).unwrap();
}
