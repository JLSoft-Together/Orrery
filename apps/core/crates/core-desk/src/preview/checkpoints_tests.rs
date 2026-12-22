use super::*;
use std::fs;

struct Lab {
    base: PathBuf,
    root: PathBuf,
    store: CheckpointStore,
}

impl Drop for Lab {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.base);
    }
}

impl Lab {
    fn new(tag: &str) -> Lab {
        let base = std::env::temp_dir().join(format!("orrery-cp-{tag}-{}-{}", std::process::id(), crate::util::now_ms() as u64));
        let root = base.join("repo");
        fs::create_dir_all(&root).unwrap();
        fs::create_dir_all(base.join("data")).unwrap();
        let root = fs::canonicalize(&root).map(super::super::paths::strip_verbatim).unwrap();
        assert!(exec_git(&root, &["init", "-q", "-b", "main"], &ExecOpts::timeout(20_000)).ok());
        let store = CheckpointStore::new(base.join("data"));
        let lab = Lab { base, root, store };
        lab.store.set_on(&lab.r(), true);
        lab
    }

    fn r(&self) -> String {
        self.root.to_string_lossy().to_string()
    }

    fn write(&self, rel: &str, text: &str) {
        fs::write(self.root.join(rel), text).unwrap();
    }

    fn read(&self, rel: &str) -> String {
        fs::read_to_string(self.root.join(rel)).unwrap()
    }

    fn take(&self, label: &str) -> Value {
        let res = self.store.take(&self.r(), label);
        assert!(res["id"].is_string(), "{res}");
        res["id"].clone()
    }

    fn live(&self, from: &Value, rel: &str) -> Value {
        self.store.file_diff(&self.r(), from, &Value::Null, &json!(rel))
    }

    fn back(&self, from: &Value, seen: &Value, rel: &str, patch: &str) -> Value {
        self.store.revert_live_hunk(&self.r(), from, seen, &json!(rel), &json!(patch))
    }
}

fn hunks(diff: &Value) -> Vec<String> {
    let text = diff["text"].as_str().unwrap();
    let mut out: Vec<String> = Vec::new();
    for line in text.split_inclusive('\n') {
        if line.starts_with("@@ ") {
            out.push(line.into());
        } else if let Some(h) = out.last_mut() {
            h.push_str(line);
        }
    }
    out
}

fn lines(eol: &str) -> String {
    (1..=30).map(|i| format!("line {i}{eol}")).collect()
}

#[test]
fn one_hunk_of_an_edited_file_goes_back_and_the_other_stays() {
    let lab = Lab::new("edit");
    lab.write("a.txt", &lines("\n"));
    let id = lab.take("turn");
    lab.write("a.txt", &lines("\n").replace("line 2\n", "two\n").replace("line 28\n", "twenty eight\n"));
    let diff = lab.live(&id, "a.txt");
    let h = hunks(&diff);
    assert_eq!(h.len(), 2, "{diff}");
    assert_eq!(lab.back(&id, &diff["seen"], "a.txt", &h[0]), json!({"ok": true}));
    assert_eq!(lab.read("a.txt"), lines("\n").replace("line 28\n", "twenty eight\n"));
    let again = lab.live(&id, "a.txt");
    assert_eq!(hunks(&again).len(), 1);
    assert_ne!(again["seen"], diff["seen"]);
}

#[test]
fn crlf_files_keep_their_line_ends() {
    let lab = Lab::new("crlf");
    lab.write("a.txt", &lines("\r\n"));
    let id = lab.take("turn");
    lab.write("a.txt", &lines("\r\n").replace("line 5\r\n", "five\r\n"));
    let diff = lab.live(&id, "a.txt");
    assert_eq!(lab.back(&id, &diff["seen"], "a.txt", &hunks(&diff)[0]), json!({"ok": true}));
    assert_eq!(lab.read("a.txt"), lines("\r\n"));
}

#[test]
fn crlf_forced_by_gitattributes_keeps_its_line_ends() {
    let lab = Lab::new("attr");
    lab.write(".gitattributes", "*.txt text eol=crlf\n");
    lab.write("a.txt", &lines("\r\n"));
    let id = lab.take("turn");
    lab.write("a.txt", &lines("\r\n").replace("line 5\r\n", "five\r\n"));
    let diff = lab.live(&id, "a.txt");
    assert_eq!(lab.back(&id, &diff["seen"], "a.txt", &hunks(&diff)[0]), json!({"ok": true}));
    assert_eq!(lab.read("a.txt"), lines("\r\n"));
}

#[test]
fn a_file_that_moved_on_since_it_was_shown_is_not_touched() {
    let lab = Lab::new("stale");
    lab.write("a.txt", &lines("\n"));
    let id = lab.take("turn");
    lab.write("a.txt", &lines("\n").replace("line 2\n", "two\n"));
    let diff = lab.live(&id, "a.txt");
    let moved = format!("{}typed later\n", lab.read("a.txt"));
    lab.write("a.txt", &moved);
    assert_eq!(lab.back(&id, &diff["seen"], "a.txt", &hunks(&diff)[0])["error"], "stale");
    assert_eq!(lab.read("a.txt"), moved);
    fs::remove_file(lab.root.join("a.txt")).unwrap();
    assert_eq!(lab.back(&id, &diff["seen"], "a.txt", &hunks(&diff)[0])["error"], "stale");
    assert!(!lab.root.join("a.txt").exists());
}

#[test]
fn new_and_deleted_files_show_a_diff_but_only_go_back_whole() {
    let lab = Lab::new("whole");
    lab.write("gone.txt", "old\n");
    let id = lab.take("turn");
    fs::remove_file(lab.root.join("gone.txt")).unwrap();
    lab.write("new.txt", "mine\n");
    let new = lab.live(&id, "new.txt");
    assert!(new["text"].as_str().unwrap().contains("+mine"), "{new}");
    assert_eq!(lab.back(&id, &new["seen"], "new.txt", &hunks(&new)[0])["error"], "whole");
    assert_eq!(lab.read("new.txt"), "mine\n");
    let gone = lab.live(&id, "gone.txt");
    assert!(gone["text"].as_str().unwrap().contains("-old"), "{gone}");
    assert_eq!(gone["seen"], "");
    assert_eq!(lab.back(&id, &gone["seen"], "gone.txt", &hunks(&gone)[0])["error"], "whole");
    assert!(!lab.root.join("gone.txt").exists());
}

#[test]
fn a_pair_of_checkpoints_still_answers_as_before() {
    let lab = Lab::new("pair");
    lab.write("a.txt", "one\n");
    let a = lab.take("before");
    lab.write("a.txt", "two\n");
    let b = lab.take("after");
    let res = lab.store.file_diff(&lab.r(), &a, &b, &json!("a.txt"));
    assert_eq!(res["ok"], true);
    assert!(res.get("seen").is_none());
    for bad in [json!("0".repeat(40)), json!(""), json!(3)] {
        assert_eq!(lab.store.file_diff(&lab.r(), &a, &bad, &json!("a.txt"))["error"], "unknown");
    }
    assert_eq!(lab.store.file_diff(&lab.r(), &json!("nope"), &Value::Null, &json!("a.txt"))["error"], "unknown");
}

#[test]
fn checkpoints_of_the_same_second_are_listed_newest_first() {
    let lab = Lab::new("order");
    let ids: Vec<Value> = (0..6)
        .map(|i| {
            lab.write("a.txt", &format!("{i}\n"));
            lab.take(&format!("turn {i}"))
        })
        .collect();
    let listed: Vec<Value> = lab.store.list(&lab.r()).iter().map(|c| c["id"].clone()).collect();
    assert_eq!(listed, ids.into_iter().rev().collect::<Vec<_>>());
}
