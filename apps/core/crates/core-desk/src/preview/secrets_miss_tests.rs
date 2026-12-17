use super::tests::{push_scan, repo_with_commits, run, temp_repo, GH};
use super::walk::PIECE;
use super::*;
use std::path::{Path, PathBuf};
use std::time::Instant;

const PNG: &[u8] = b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR";

fn put(dir: &Path, name: &str, body: &[u8]) {
    let file = dir.join(name);
    std::fs::create_dir_all(file.parent().unwrap()).unwrap();
    std::fs::write(file, body).unwrap();
}

fn places(v: &Value) -> Vec<(String, u64, String)> {
    assert_eq!(v["ok"], true, "{v}");
    let mut out: Vec<_> = v["hits"].as_array().unwrap().iter().map(|h| (h["path"].as_str().unwrap().to_owned(), h["line"].as_u64().unwrap(), h["kind"].as_str().unwrap().to_owned())).collect();
    out.sort();
    out
}

fn at(path: &str, line: u64, kind: &str) -> (String, u64, String) {
    (path.to_owned(), line, kind.to_owned())
}

fn staged(name: &str, files: &[(&str, Vec<u8>)]) -> (PathBuf, Value) {
    let dir = temp_repo(name);
    for (n, body) in files {
        put(&dir, n, body);
    }
    run(&dir, &["add", "-A"]);
    let v = scan_staged(&dir.to_string_lossy());
    (dir, v)
}

#[test]
fn a_path_with_a_space_keeps_its_rules() {
    let (dir, v) = staged("tab", &[("my dir/.env", b"STRIPE_SECRET=Zq81kLmn02pX\n".to_vec()), ("my dir/.env.example", b"STRIPE_SECRET=Zq81kLmn02pX\n".to_vec())]);
    let _ = std::fs::remove_dir_all(dir);
    assert_eq!(places(&v), [at("my dir/.env", 1, "env")]);
}

#[test]
fn a_quoted_path_is_decoded() {
    for (raw, path) in [(r#""b/th\306\260 m\341\273\245c/.env""#, "thư mục/.env"), (r#""b/a \"b\"/.env""#, "a \"b\"/.env"), ("b/thư mục/.env\t", "thư mục/.env")] {
        let d = format!("diff --git a/x b/x\n+++ {raw}\n@@ -0,0 +1 @@\n+STRIPE_SECRET=Zq81kLmn02pX\n");
        let s = scan_diff(&d, &Allow::default(), Instant::now() + SCAN_BUDGET).unwrap();
        assert_eq!(s.hits.iter().map(|h| (h.path.as_str(), h.kind)).collect::<Vec<_>>(), [(path, "env")]);
    }
}

#[test]
fn text_hidden_by_gitattributes_is_scanned_and_real_binaries_are_not() {
    let image = [PNG, GH.as_bytes()].concat();
    let files = [
        (".gitattributes", b"*.ts -diff\n*.key binary\n*.png binary\n.env -diff\n".to_vec()),
        ("src/my api.ts", format!("let a = 1\nlet b = '{GH}'\n").into_bytes()),
        ("k.key", b"-----BEGIN RSA PRIVATE KEY-----\n".to_vec()),
        ("a.png", image.clone()),
        ("b.bin", image),
        (".env", b"A=1\n".to_vec()),
    ];
    let (dir, v) = staged("attr", &files);
    let _ = std::fs::remove_dir_all(dir);
    assert_eq!(places(&v), [at(".env", 1, "env"), at("k.key", 1, "private-key"), at("src/my api.ts", 2, "github")]);
    assert!(blocked(&v).is_some());
}

#[test]
fn a_push_also_scans_text_hidden_by_gitattributes_in_the_commit_that_added_it() {
    let (dir, root) = repo_with_commits("attrpush", 1);
    run(&dir, &["checkout", "-q", "-f", "main"]);
    put(&dir, ".gitattributes", b"*.ts -diff\n");
    put(&dir, "a.ts", format!("let b = '{GH}'\n").as_bytes());
    run(&dir, &["add", "a.ts", ".gitattributes"]);
    run(&dir, &["commit", "-q", "-m", "a"]);
    let short = String::from_utf8(std::process::Command::new("git").arg("-C").arg(&dir).args(["rev-parse", "--short", "HEAD"]).output().unwrap().stdout).unwrap();
    put(&dir, "a.ts", b"let b = 1\n");
    run(&dir, &["commit", "-q", "-am", "b"]);
    let v = push_scan(&root);
    let _ = std::fs::remove_dir_all(&dir);
    assert_eq!(places(&v), [at("a.ts", 1, "github")]);
    assert_eq!(v["hits"][0]["commit"], short.trim());
}

#[test]
fn a_secret_deep_in_a_big_file_or_a_long_line_is_found() {
    let big = format!("{}{GH}\n", "let some_name = other_name;\n".repeat(60_000));
    let long = format!("{}'{GH}';{}\n", "a=b(c);".repeat(90_000), "d=e;".repeat(90_000));
    let (dir, v) = staged("big", &[("big.ts", big.into_bytes()), ("min.js", long.into_bytes())]);
    let _ = std::fs::remove_dir_all(dir);
    assert_eq!(places(&v), [at("big.ts", 60_001, "github"), at("min.js", 1, "github")]);
    assert_eq!(v["truncated"], false);
}

#[test]
fn a_token_on_any_piece_edge_is_found_once() {
    for pad in (PIECE - GH.len() - 2)..(PIECE + 2) {
        let d = format!("diff --git a/x b/x\n+++ b/x\n@@ -0,0 +1 @@\n+{} {GH} {}\n", "é".repeat(pad / 2), "b ".repeat(PIECE));
        let s = scan_diff(&d, &Allow::default(), Instant::now() + SCAN_BUDGET).unwrap();
        assert_eq!(s.hits.len(), 1, "{pad}");
    }
}

#[test]
fn a_big_clean_lock_file_and_a_minified_bundle_are_pushed_without_a_question() {
    let (dir, root) = repo_with_commits("clean", 1);
    run(&dir, &["checkout", "-q", "-f", "main"]);
    let mut lock = String::from("{\n  \"packages\": {\n");
    let mut i = 0u64;
    while lock.len() < 2 * 1024 * 1024 {
        i += 1;
        let sum: String = (0..86).map(|k| char::from(b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/"[((i * 2_654_435_761 + k * k * 7_919 + k * i) % 64) as usize])).collect();
        lock.push_str(&format!("    \"node_modules/pkg-{i}\": {{\n      \"version\": \"1.{i}.0\",\n      \"resolved\": \"https://registry.npmjs.org/pkg-{i}/-/pkg-{i}-1.{i}.0.tgz\",\n      \"integrity\": \"sha512-{sum}==\",\n      \"license\": \"MIT\"\n    }},\n"));
    }
    let js: String = (0..40_000).map(|n| format!("function t{n}(e,t){{return e.k{n}=t}}")).collect::<String>();
    assert!(js.len() > 1024 * 1024);
    put(&dir, "package-lock.json", lock.as_bytes());
    put(&dir, "dist/app.min.js", js.as_bytes());
    run(&dir, &["add", "package-lock.json", "dist"]);
    run(&dir, &["commit", "-q", "-m", "a"]);
    let t = Instant::now();
    let v = push_scan(&root);
    println!("MEASURE clean push scan {} + {} bytes: {} ms", lock.len(), js.len(), t.elapsed().as_millis());
    let _ = std::fs::remove_dir_all(&dir);
    assert!(blocked(&v).is_none(), "{v}");
    assert!(t.elapsed() < SCAN_BUDGET);
}

#[test]
fn only_what_is_past_the_shared_limit_is_reported_as_partial() {
    let t = Instant::now();
    let (dir, v) = staged("huge", &[("huge.txt", "word ".repeat(4 * 1024 * 1024).into_bytes())]);
    println!("MEASURE 16 MiB scan: {} ms", t.elapsed().as_millis());
    let _ = std::fs::remove_dir_all(dir);
    assert_eq!(blocked(&v).unwrap()["scanError"], "partial");
}

fn utf16(text: &str) -> Vec<u8> {
    [0xFEFFu16].into_iter().chain(text.encode_utf16()).flat_map(u16::to_le_bytes).collect()
}

#[test]
fn a_file_that_was_binary_before_and_is_text_now_is_scanned() {
    let dir = temp_repo("was-binary");
    put(&dir, "conf.toml", &utf16("a = 1\n"));
    run(&dir, &["add", "-A"]);
    run(&dir, &["commit", "-q", "-m", "a"]);
    put(&dir, "conf.toml", format!("a = 1\nb = \"{GH}\"\n").as_bytes());
    run(&dir, &["add", "-A"]);
    let v = scan_staged(&dir.to_string_lossy());
    let _ = std::fs::remove_dir_all(dir);
    assert_eq!(places(&v), [at("conf.toml", 2, "github")]);
}

#[test]
fn a_link_that_becomes_a_file_is_scanned() {
    let dir = temp_repo("link");
    put(&dir, "target", b"x");
    let out = std::process::Command::new("git").arg("-C").arg(&dir).args(["hash-object", "-w", "target"]).output().unwrap();
    let id = String::from_utf8(out.stdout).unwrap();
    run(&dir, &["update-index", "--add", "--cacheinfo", &format!("120000,{},k.ts", id.trim())]);
    run(&dir, &["commit", "-q", "-m", "a"]);
    put(&dir, "k.ts", format!("let b = '{GH}'\n").as_bytes());
    let out = std::process::Command::new("git").arg("-C").arg(&dir).args(["hash-object", "-w", "k.ts"]).output().unwrap();
    let id = String::from_utf8(out.stdout).unwrap();
    run(&dir, &["update-index", "--cacheinfo", &format!("100644,{},k.ts", id.trim())]);
    let v = scan_staged(&dir.to_string_lossy());
    let _ = std::fs::remove_dir_all(dir);
    assert_eq!(places(&v), [at("k.ts", 1, "github")]);
}

#[test]
fn hidden_text_undone_on_a_merged_side_branch_is_still_found() {
    let (dir, root) = repo_with_commits("side", 1);
    run(&dir, &["checkout", "-q", "-f", "main"]);
    put(&dir, ".gitattributes", b"*.toml -diff\n");
    put(&dir, "c.toml", b"a = 1\n");
    run(&dir, &["add", ".gitattributes", "c.toml"]);
    run(&dir, &["commit", "-q", "-m", "a"]);
    run(&dir, &["checkout", "-q", "-b", "side"]);
    put(&dir, "c.toml", format!("a = \"{GH}\"\n").as_bytes());
    run(&dir, &["commit", "-q", "-am", "b"]);
    put(&dir, "c.toml", b"a = 1\n");
    run(&dir, &["commit", "-q", "-am", "c"]);
    run(&dir, &["checkout", "-q", "main"]);
    put(&dir, "other.txt", b"x\n");
    run(&dir, &["add", "other.txt"]);
    run(&dir, &["commit", "-q", "-m", "d"]);
    run(&dir, &["merge", "-q", "--no-ff", "-m", "m", "side"]);
    let v = push_scan(&root);
    let _ = std::fs::remove_dir_all(&dir);
    assert_eq!(places(&v), [at("c.toml", 1, "github")]);
}

#[test]
fn repo_settings_cannot_hide_the_first_commit_or_small_text() {
    let dir = temp_repo("settings");
    let bare = dir.join(".git/bare.git");
    run(&dir, &["init", "-q", "--bare", &bare.to_string_lossy()]);
    run(&dir, &["remote", "add", "origin", &bare.to_string_lossy()]);
    run(&dir, &["symbolic-ref", "HEAD", "refs/heads/main"]);
    run(&dir, &["config", "log.showRoot", "false"]);
    run(&dir, &["config", "core.bigFileThreshold", "10"]);
    put(&dir, "k.ts", format!("let b = '{GH}'\n").as_bytes());
    run(&dir, &["add", "-A"]);
    assert_eq!(places(&scan_staged(&dir.to_string_lossy())), [at("k.ts", 1, "github")]);
    run(&dir, &["commit", "-q", "-m", "a"]);
    let v = push_scan(&dir.to_string_lossy());
    let _ = std::fs::remove_dir_all(&dir);
    assert_eq!(places(&v), [at("k.ts", 1, "github")]);
}

fn conflict(name: &str, resolved: &str) -> (PathBuf, String) {
    let (dir, root) = repo_with_commits(name, 1);
    run(&dir, &["checkout", "-q", "-f", "main"]);
    put(&dir, "k.ts", b"one\nbase\nend\n");
    run(&dir, &["add", "k.ts"]);
    run(&dir, &["commit", "-q", "-m", "a"]);
    run(&dir, &["checkout", "-q", "-b", "side"]);
    put(&dir, "k.ts", b"one\nside\nend\n");
    run(&dir, &["commit", "-q", "-am", "b"]);
    run(&dir, &["checkout", "-q", "main"]);
    put(&dir, "k.ts", b"one\nmain\nend\n");
    run(&dir, &["commit", "-q", "-am", "c"]);
    let _ = std::process::Command::new("git").arg("-C").arg(&dir).args(["merge", "-q", "side"]).output().unwrap();
    put(&dir, "k.ts", resolved.as_bytes());
    run(&dir, &["add", "k.ts"]);
    run(&dir, &["commit", "-q", "-m", "m"]);
    (dir, root)
}

#[test]
fn a_secret_typed_while_resolving_a_conflict_is_found_on_its_line() {
    let (dir, root) = conflict("merge-bad", &format!("one\nmain\nside\nlet b = '{GH}'\nend\n"));
    let v = push_scan(&root);
    let _ = std::fs::remove_dir_all(&dir);
    assert_eq!(places(&v), [at("k.ts", 4, "github")]);
}

#[test]
fn a_clean_conflict_resolution_is_not_asked_about() {
    let (dir, root) = conflict("merge-ok", "one\nmain\nside\nboth\nend\n");
    let v = push_scan(&root);
    let _ = std::fs::remove_dir_all(&dir);
    assert!(blocked(&v).is_none(), "{v}");
}

#[test]
fn a_utf16_file_is_reported_as_not_fully_checked() {
    let (dir, v) = staged("utf16", &[("a.strings", utf16(&format!("k = {GH}\n")))]);
    let _ = std::fs::remove_dir_all(dir);
    assert_eq!(blocked(&v).unwrap()["scanError"], "partial");
}
