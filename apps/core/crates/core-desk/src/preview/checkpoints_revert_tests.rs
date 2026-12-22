use super::super::checkpoints_wt::tests::Fx;
use super::*;
use std::fs;

fn lines(n: usize) -> String {
    (1..=n).map(|i| format!("line {i}\n")).collect()
}

fn hunk_of(diff: &Value) -> String {
    let text = diff["text"].as_str().unwrap();
    text[text.find("@@ ").unwrap()..].to_string()
}

fn leftovers(fx: &Fx) -> Vec<String> {
    fs::read_dir(&fx.root)
        .unwrap()
        .filter_map(|e| e.ok())
        .map(|e| e.file_name().to_string_lossy().to_string())
        .filter(|n| n.contains("orrery-revert"))
        .collect()
}

#[test]
fn file_changed_between_hash_and_replace_is_refused_and_keeps_the_new_write() {
    let fx = Fx::new("rvrace");
    let base = lines(30);
    fx.put("a.txt", base.as_bytes());
    let id = fx.cp("t");
    let edited = base.replace("line 2\n", "line 2 edited\n");
    fx.put("a.txt", edited.as_bytes());
    let d = fx.diff(&id, "a.txt");
    let patch = hunk_patch_for("a.txt", &json!(hunk_of(&d))).unwrap();
    let abs = fx.root.join("a.txt").to_string_lossy().to_string();
    let racer = format!("{edited}written by an agent meanwhile\n");
    let r = revert_file(&abs, &patch, &d["hash"], &|| fx.put("a.txt", racer.as_bytes()));
    assert_eq!(r, json!({"ok": false, "error": "changed"}));
    assert_eq!(fx.get("a.txt"), racer.as_bytes());
    assert!(leftovers(&fx).is_empty());
    let again = revert_file(&abs, &patch, &Value::Null, &|| fx.put("a.txt", base.as_bytes()));
    assert_eq!(again["error"], json!("changed"));
    assert_eq!(fx.get("a.txt"), base.as_bytes());
}

#[test]
fn successful_revert_swaps_the_file_in_one_step_without_leftovers() {
    let fx = Fx::new("rvok");
    fx.put("a.txt", b"one\ntwo\nthree\n");
    let id = fx.cp("t");
    fx.put("a.txt", b"one\n2\nthree\n");
    let d = fx.diff(&id, "a.txt");
    let abs = fx.root.join("a.txt").to_string_lossy().to_string();
    let patch = hunk_patch_for("a.txt", &json!(hunk_of(&d))).unwrap();
    let seen = std::cell::RefCell::new(Vec::new());
    let r = revert_file(&abs, &patch, &d["hash"], &|| seen.borrow_mut().push(fs::read(&abs).unwrap()));
    assert_eq!(r, json!({"ok": true}));
    assert_eq!(seen.borrow()[0], b"one\n2\nthree\n");
    assert_eq!(fx.get("a.txt"), b"one\ntwo\nthree\n");
    assert!(leftovers(&fx).is_empty());
}

#[test]
fn failed_replace_keeps_the_old_content_and_removes_the_temp_file() {
    let fx = Fx::new("rvfail");
    let target = fx.root.join("dir");
    fs::create_dir_all(&target).unwrap();
    fs::write(target.join("keep.txt"), b"old").unwrap();
    let perms = fs::metadata(fx.root.join("dir")).unwrap().permissions();
    let res = replace_atomically(&target, b"new", perms);
    assert!(res.is_err());
    assert_eq!(fs::read(target.join("keep.txt")).unwrap(), b"old");
    assert!(leftovers(&fx).is_empty());
}

#[test]
fn hunk_still_applies_without_a_hash_after_lines_shifted_above_it() {
    let fx = Fx::new("rvshift");
    let base = lines(40);
    fx.put("a.txt", base.as_bytes());
    let id = fx.cp("t");
    let edited = base.replace("line 30\n", "line 30 edited\n");
    fx.put("a.txt", edited.as_bytes());
    let d = fx.diff(&id, "a.txt");
    fx.put("a.txt", format!("top 1\ntop 2\ntop 3\n{edited}").as_bytes());
    let r = fx.store.revert_hunk(&fx.r(), &json!("a.txt"), &json!(hunk_of(&d)), &Value::Null);
    assert_eq!(r, json!({"ok": true}));
    assert_eq!(fx.get("a.txt"), format!("top 1\ntop 2\ntop 3\n{base}").as_bytes());
}

#[test]
fn missing_final_newline_and_mismatching_hunk_are_handled() {
    let fx = Fx::new("rvnoeol");
    fx.put("a.txt", b"one\ntwo");
    let id = fx.cp("t");
    fx.put("a.txt", b"one\nTWO");
    let d = fx.diff(&id, "a.txt");
    assert_eq!(fx.revert("a.txt", &d), json!({"ok": true}));
    assert_eq!(fx.get("a.txt"), b"one\ntwo");
    fx.put("a.txt", b"one\nsomething else\n");
    let r = fx.store.revert_hunk(&fx.r(), &json!("a.txt"), &json!(hunk_of(&d)), &Value::Null);
    assert_eq!(r["error"], json!("stale"));
    assert_eq!(fx.get("a.txt"), b"one\nsomething else\n");
}

#[test]
fn text_auto_attributes_never_renormalize_the_other_lines() {
    let fx = Fx::new("rvattr");
    fx.put(".gitattributes", b"* text=auto\n");
    let base = "a\r\nb\r\nc\r\nd\r\ne\r\nf\r\ng\r\nh\r\ni\r\nj\r\n";
    fx.put("w.txt", base.as_bytes());
    let id = fx.cp("t");
    let edited = base.replace("e\r\n", "E\r\n");
    fx.put("w.txt", edited.as_bytes());
    let d = fx.diff(&id, "w.txt");
    assert_eq!(d["ok"], json!(true));
    assert_eq!(fx.revert("w.txt", &d), json!({"ok": true}));
    let after = fx.get("w.txt");
    assert_eq!(after, base.as_bytes());
    assert_eq!(after.iter().filter(|b| **b == b'\n').count(), after.windows(2).filter(|w| w == b"\r\n").count());
}

#[test]
fn mixed_line_endings_are_kept_on_untouched_lines() {
    let fx = Fx::new("rvmixed");
    fx.put(".gitattributes", b"* text=auto\n");
    let base = "a\nb\r\nc\nd\r\ne\n";
    fx.put("m.txt", base.as_bytes());
    let id = fx.cp("t");
    fx.put("m.txt", b"a\nb\r\nC\nd\r\ne\n");
    let d = fx.diff(&id, "m.txt");
    let r = fx.store.revert_hunk(&fx.r(), &json!("m.txt"), &json!(hunk_of(&d)), &d["hash"]);
    assert_eq!(r, json!({"ok": true}));
    let after = fx.get("m.txt");
    assert!(after.starts_with(b"a\nb\r\n") && after.ends_with(b"\nd\r\ne\n"), "{after:?}");
}

#[test]
fn symlink_to_a_huge_file_is_not_read_past_the_cap() {
    let fx = Fx::new("rvlink");
    let big = fx.root.join("big.bin");
    let f = fs::File::create(&big).unwrap();
    f.set_len(40 * 1024 * 1024).unwrap();
    drop(f);
    let link = fx.root.join("link.txt");
    #[cfg(windows)]
    let made = std::os::windows::fs::symlink_file(&big, &link);
    #[cfg(unix)]
    let made = std::os::unix::fs::symlink(&big, &link);
    if let Err(e) = made {
        eprintln!("symlink test skipped, cannot create symlink here: {e}");
        assert_eq!(file_hash(&big.to_string_lossy()), Ok(None));
        return;
    }
    let abs = link.to_string_lossy().to_string();
    assert_eq!(file_hash(&abs), Ok(None));
    let patch = "diff --git a/link.txt b/link.txt\n--- a/link.txt\n+++ b/link.txt\n@@ -1,1 +1,1 @@\n-a\n+b\n";
    assert_eq!(revert_file(&abs, patch, &json!("abc"), &|| {})["error"], json!("changed"));
    assert_eq!(revert_file(&abs, patch, &Value::Null, &|| {})["error"], json!("stale"));
    assert!(fs::symlink_metadata(&link).unwrap().file_type().is_symlink());
}

#[test]
fn big_file_hash_is_streamed_and_matches_the_in_memory_hash() {
    let fx = Fx::new("rvhash");
    let bytes: Vec<u8> = (0..300_000u32).map(|i| (i % 251) as u8).collect();
    fx.put("b.bin", &bytes);
    let abs = fx.root.join("b.bin").to_string_lossy().to_string();
    assert_eq!(file_hash(&abs), Ok(Some(hex_sha1(&bytes))));
}

#[test]
fn checkpoint_refs_are_create_only_and_retry_with_the_next_seq() {
    let fx = Fx::new("rvref");
    fx.put("a.txt", b"1\n");
    let a = fx.cp("a");
    fx.put("a.txt", b"2\n");
    let b = fx.cp("b");
    let root = fx.r();
    let mut seq = || 9_000_000_000_000;
    assert_eq!(fx.store.create_ref(&root, &a, &mut seq).unwrap(), "refs/cp/9000000000000");
    let mut again = || 9_000_000_000_000;
    let second = fx.store.create_ref(&root, &b, &mut again).unwrap();
    assert_eq!(second, "refs/cp/9000000000001");
    let first = fx.store.git(&root, &["rev-parse", "refs/cp/9000000000000"], 10_000);
    assert_eq!(first.stdout.trim(), a);
    let next = fx.store.git(&root, &["rev-parse", "refs/cp/9000000000001"], 10_000);
    assert_eq!(next.stdout.trim(), b);
    let mut stuck = || 9_000_000_000_000;
    let third = fx.store.create_ref(&root, &b, &mut stuck).unwrap();
    assert_eq!(third, "refs/cp/9000000000002");
}
