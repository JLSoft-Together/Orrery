use super::*;
use std::fs;
use std::path::PathBuf;
use std::process::Command;

pub(crate) struct Fx {
    pub(crate) root: PathBuf,
    pub(crate) data: PathBuf,
    pub(crate) store: CheckpointStore,
}

impl Fx {
    pub(crate) fn new(tag: &str) -> Fx {
        let base = std::env::temp_dir().join(format!("orrery-cpwt-{tag}-{}-{}", std::process::id(), crate::util::now_ms() as u64));
        let root = base.join("repo");
        let data = base.join("data");
        fs::create_dir_all(&root).unwrap();
        fs::create_dir_all(&data).unwrap();
        for args in [&["init", "-q", "-b", "main"][..], &["config", "core.autocrlf", "false"]] {
            let out = Command::new("git").arg("-C").arg(&root).args(args).env("GIT_CONFIG_GLOBAL", "/dev/null").output().unwrap();
            assert!(out.status.success());
        }
        let store = CheckpointStore::new(data.clone());
        store.set_on(&root.to_string_lossy(), true);
        Fx { root, data, store }
    }

    pub(crate) fn r(&self) -> String {
        self.root.to_string_lossy().to_string()
    }

    pub(crate) fn put(&self, rel: &str, bytes: &[u8]) {
        fs::write(self.root.join(rel), bytes).unwrap();
    }

    pub(crate) fn get(&self, rel: &str) -> Vec<u8> {
        fs::read(self.root.join(rel)).unwrap()
    }

    pub(crate) fn cp(&self, label: &str) -> String {
        let v = self.store.take(&self.r(), label);
        assert_eq!(v["ok"], json!(true), "{v}");
        v["id"].as_str().expect("new checkpoint").to_string()
    }

    pub(crate) fn diff(&self, id: &str, rel: &str) -> Value {
        self.store.file_diff_worktree(&self.r(), &json!(id), &json!(rel))
    }

    pub(crate) fn revert(&self, rel: &str, diff: &Value) -> Value {
        let text = diff["text"].as_str().unwrap();
        let from = text.find("@@ ").expect("hunk");
        self.store.revert_hunk(&self.r(), &json!(rel), &json!(&text[from..]), &diff["hash"])
    }
}

impl Drop for Fx {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(self.data.parent().unwrap());
    }
}

fn sha(bytes: &[u8]) -> String {
    Sha1::digest(bytes).iter().map(|b| format!("{b:02x}")).collect()
}

#[test]
fn modified_file_diffs_against_disk_and_the_hunk_reverts() {
    let fx = Fx::new("mod");
    fx.put("a.txt", b"one\ntwo\nthree\n");
    let id = fx.cp("t");
    fx.put("a.txt", b"one\nTWO\nthree\n");
    let d = fx.diff(&id, "a.txt");
    assert_eq!(d["ok"], json!(true));
    assert_eq!(d["tooLarge"], json!(false));
    assert_eq!(d["hash"], json!(sha(b"one\nTWO\nthree\n")));
    assert!(d["text"].as_str().unwrap().contains("-two\n+TWO\n"));
    assert_eq!(fx.revert("a.txt", &d), json!({"ok": true}));
    assert_eq!(fx.get("a.txt"), b"one\ntwo\nthree\n");
}

#[test]
fn unchanged_file_has_an_empty_diff_and_a_hash() {
    let fx = Fx::new("same");
    fx.put("a.txt", b"x\n");
    let id = fx.cp("t");
    let d = fx.diff(&id, "a.txt");
    assert_eq!(d["text"], json!(""));
    assert_eq!(d["hash"], json!(sha(b"x\n")));
}

#[test]
fn new_file_shows_as_added_and_a_hunk_revert_never_corrupts_it() {
    let fx = Fx::new("new");
    fx.put("a.txt", b"keep\n");
    let id = fx.cp("t");
    fx.put("n.txt", b"fresh\nlines\n");
    let d = fx.diff(&id, "n.txt");
    assert_eq!(d["ok"], json!(true));
    let text = d["text"].as_str().unwrap();
    assert!(text.contains("new file mode") && text.contains("+fresh\n+lines\n"), "{text}");
    assert_eq!(d["hash"], json!(sha(b"fresh\nlines\n")));
    let r = fx.revert("n.txt", &d);
    if r["ok"] != json!(true) {
        assert_eq!(fx.get("n.txt"), b"fresh\nlines\n");
    }
}

#[test]
fn deleted_file_shows_removed_lines_and_is_not_rewritten_by_a_hunk_revert() {
    let fx = Fx::new("del");
    fx.put("a.txt", b"one\ntwo\n");
    let id = fx.cp("t");
    fs::remove_file(fx.root.join("a.txt")).unwrap();
    let d = fx.diff(&id, "a.txt");
    assert_eq!(d["ok"], json!(true));
    assert_eq!(d["hash"], json!(ABSENT));
    let text = d["text"].as_str().unwrap();
    assert!(text.contains("deleted file mode") && text.contains("-one\n-two\n"), "{text}");
    let r = fx.revert("a.txt", &d);
    assert_eq!(r["ok"], json!(false), "{r}");
    assert!(!fx.root.join("a.txt").exists());
}

#[test]
fn crlf_file_keeps_its_line_endings_through_diff_and_revert() {
    let fx = Fx::new("crlf");
    fx.put("w.txt", b"a\r\nb\r\nc\r\n");
    let id = fx.cp("t");
    fx.put("w.txt", b"a\r\nB\r\nc\r\n");
    let d = fx.diff(&id, "w.txt");
    assert_eq!(d["ok"], json!(true));
    assert!(d["text"].as_str().unwrap().contains("-b\r\n+B\r\n"));
    assert_eq!(d["hash"], json!(sha(b"a\r\nB\r\nc\r\n")));
    assert_eq!(fx.revert("w.txt", &d), json!({"ok": true}));
    assert_eq!(fx.get("w.txt"), b"a\r\nb\r\nc\r\n");
}

#[test]
fn file_changed_after_viewing_refuses_and_leaves_the_content_alone() {
    let fx = Fx::new("race");
    let base: String = (1..=30).map(|i| format!("line {i}\n")).collect();
    fx.put("a.txt", base.as_bytes());
    let id = fx.cp("t");
    let edited = base.replace("line 2\n", "line 2 edited\n");
    fx.put("a.txt", edited.as_bytes());
    let d = fx.diff(&id, "a.txt");
    let later = format!("{edited}appended far away\n");
    fx.put("a.txt", later.as_bytes());
    let r = fx.revert("a.txt", &d);
    assert_eq!(r, json!({"ok": false, "error": "changed"}));
    assert_eq!(fx.get("a.txt"), later.as_bytes());
    fs::remove_file(fx.root.join("a.txt")).unwrap();
    assert_eq!(fx.revert("a.txt", &d)["error"], json!("changed"));
    assert!(!fx.root.join("a.txt").exists());
}

#[test]
fn guard_checks_only_when_a_hash_is_sent() {
    let fx = Fx::new("guard");
    fx.put("a.txt", b"one\ntwo\n");
    let id = fx.cp("t");
    fx.put("a.txt", b"one\n2\n");
    let d = fx.diff(&id, "a.txt");
    let text = d["text"].as_str().unwrap();
    let hunk = json!(&text[text.find("@@ ").unwrap()..]);
    let abs = fx.root.join("a.txt").to_string_lossy().to_string();
    assert_eq!(refuse_if_changed(&abs, &Value::Null), None);
    assert_eq!(refuse_if_changed(&abs, &json!(5)), Some(json!({"ok": false, "error": "denied"})));
    assert_eq!(fx.store.revert_hunk(&fx.r(), &json!("a.txt"), &hunk, &json!(5))["error"], json!("denied"));
    assert_eq!(fx.get("a.txt"), b"one\n2\n");
    assert_eq!(fx.store.revert_hunk(&fx.r(), &json!("a.txt"), &hunk, &Value::Null), json!({"ok": true}));
    assert_eq!(fx.get("a.txt"), b"one\ntwo\n");
}

#[test]
fn checkpoint_pair_diff_is_unchanged_and_the_worktree_form_needs_a_known_checkpoint() {
    let fx = Fx::new("old");
    fx.put("a.txt", b"one\n");
    let a = fx.cp("a");
    fx.put("a.txt", b"two\n");
    let b = fx.cp("b");
    let pair = fx.store.file_diff(&fx.r(), &json!(a), &json!(b), &json!("a.txt"));
    assert_eq!(pair["ok"], json!(true));
    assert_eq!(pair["tooLarge"], json!(false));
    assert!(pair.get("hash").is_none());
    assert!(pair["text"].as_str().unwrap().contains("-one\n+two\n"));
    assert_eq!(fx.store.file_diff(&fx.r(), &json!(a), &json!("worktree"), &json!("a.txt"))["error"], json!("unknown"));
    assert_eq!(fx.store.file_diff(&fx.r(), &json!(a), &Value::Null, &json!("a.txt"))["error"], json!("unknown"));
    assert_eq!(fx.store.file_diff_worktree(&fx.r(), &json!("0".repeat(40)), &json!("a.txt"))["error"], json!("unknown"));
    assert_eq!(fx.store.file_diff_worktree(&fx.r(), &json!(a), &json!("../x"))["error"], json!("unknown"));
}

#[test]
fn checkpoints_taken_in_quick_succession_list_newest_first_with_unique_refs() {
    let fx = Fx::new("order");
    let mut ids = Vec::new();
    for i in 0..6 {
        fx.put("a.txt", format!("v{i}\n").as_bytes());
        ids.push(fx.cp(&format!("turn {i}")));
    }
    let list = fx.store.list(&fx.r());
    let got: Vec<&str> = list.iter().map(|c| c["id"].as_str().unwrap()).collect();
    let want: Vec<&str> = ids.iter().rev().map(String::as_str).collect();
    assert_eq!(got, want);
    let labels: Vec<&str> = list.iter().map(|c| c["label"].as_str().unwrap()).collect();
    assert_eq!(labels, ["turn 5", "turn 4", "turn 3", "turn 2", "turn 1", "turn 0"]);
}

#[test]
fn same_second_checkpoints_keep_their_order() {
    let fx = Fx::new("sec");
    fx.put("a.txt", b"0\n");
    fx.cp("seed");
    let dir = fx.store.dir(&fx.r());
    let tree = fx.store.tree(&fx.r()).unwrap();
    let env = [("GIT_AUTHOR_DATE", "1700000000 +0000"), ("GIT_COMMITTER_DATE", "1700000000 +0000")];
    for (i, name) in ["100", "200", "300"].iter().enumerate() {
        let out = Command::new("git").arg("--git-dir").arg(&dir).args(["commit-tree", &tree, "-m", &format!("same {i}")]).envs(env).env("GIT_AUTHOR_NAME", "t").env("GIT_AUTHOR_EMAIL", "t@t").env("GIT_COMMITTER_NAME", "t").env("GIT_COMMITTER_EMAIL", "t@t").output().unwrap();
        let id = String::from_utf8_lossy(&out.stdout).trim().to_string();
        let up = Command::new("git").arg("--git-dir").arg(&dir).args(["update-ref", &format!("refs/cp/{name}"), &id]).output().unwrap();
        assert!(up.status.success());
    }
    let list = fx.store.list(&fx.r());
    let labels: Vec<&str> = list.iter().filter(|c| c["label"].as_str().unwrap().starts_with("same")).map(|c| c["label"].as_str().unwrap()).collect();
    assert_eq!(labels, ["same 2", "same 1", "same 0"]);
}
