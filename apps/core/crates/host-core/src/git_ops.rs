use core_desk::preview::history::LocalHistory;
use core_desk::preview::paths::real_or_null;
use core_desk::preview::{commit, files, gitmisc, stash};
use core_desk::util::mtime_ms;
use serde_json::{json, Value};
use std::path::Path;

#[derive(Debug, Clone, PartialEq)]
pub struct TextFile {
    pub text: String,
    pub bom: bool,
    pub mtime_ms: f64,
}

pub fn head_unpushed(root: &str) -> bool {
    commit::head_unpushed(root)
}

pub fn merge_state(root: &str) -> Result<Option<&'static str>, &'static str> {
    gitmisc::merge_state(root)
}

pub fn can_abort(kind: &str) -> bool {
    gitmisc::abort_args(kind).first() != Some(&"reset")
}

pub fn abort(root: &str, expected: &str) -> Value {
    gitmisc::abort_merge(root, &|kind, _| kind == expected && can_abort(kind))
}

pub fn stash_push(root: &str, name: &str, untracked: bool) -> Value {
    stash::push(root, Some(&json!(name)), untracked)
}

pub fn trash(path: &str) -> Result<(), String> {
    crate::disk::map::trash_path(path)
}

pub fn read_text(path: &str) -> Result<TextFile, &'static str> {
    let meta = std::fs::symlink_metadata(path).map_err(|_| "missing")?;
    if !meta.is_file() {
        return Err("not-file");
    }
    if meta.len() > files::MAX_VIEW_BYTES {
        return Err("too-large");
    }
    let bytes = std::fs::read(path).map_err(|_| "missing")?;
    if files::sniff_binary(&bytes) {
        return Err("binary");
    }
    let text = files::decode_utf8(&bytes).ok_or("encoding")?;
    Ok(TextFile { text, bom: files::has_bom(&bytes), mtime_ms: mtime_ms(&meta) })
}

fn keep_copy(data_dir: &Path, path: &str, text: &str) -> bool {
    let Some(real) = real_or_null(path) else { return false };
    let history = LocalHistory::new(data_dir.to_path_buf());
    history.record(&real, text);
    let newest = history.list(&real)["versions"][0]["id"].clone();
    history.read(&real, &newest)["text"] == json!(text)
}

pub fn write_text(root: &str, path: &str, seen: &TextFile, next: &str, data_dir: &Path) -> Result<TextFile, String> {
    if read_text(path)? != *seen {
        return Err("conflict".into());
    }
    if !keep_copy(data_dir, path, &seen.text) {
        return Err("no-backup".into());
    }
    let req = json!({ "path": path, "text": next, "expectedMtime": seen.mtime_ms });
    let res = files::write_text_file(&req, &[root.to_string()], &|_, _| {});
    if res["ok"] != json!(true) {
        return Err(res["error"].as_str().unwrap_or("failed").to_string());
    }
    let after = read_text(path)?;
    if after.text == next {
        Ok(after)
    } else {
        Err("conflict".into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn dir(tag: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("host-git-ops-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).expect("dir");
        d
    }

    #[test]
    fn writes_only_over_the_text_that_was_read_and_keeps_crlf_and_bom() {
        let d = dir("write");
        let root = d.to_string_lossy().into_owned();
        let file = d.join("a.txt");
        let path = file.to_string_lossy().into_owned();
        std::fs::write(&file, b"\xef\xbb\xbfone\r\ntwo\r\n").expect("write");
        let seen = read_text(&path).expect("read");
        assert!(seen.bom);
        assert_eq!(seen.text, "one\r\ntwo\r\n");
        let data = dir("write-data");
        let after = write_text(&root, &path, &seen, "one\r\n", &data).expect("save");
        let history = LocalHistory::new(data.clone());
        let real = real_or_null(&path).expect("real");
        let kept = history.list(&real);
        assert_eq!(history.read(&real, &kept["versions"][0]["id"])["text"], "one\r\ntwo\r\n");
        assert_eq!(after.text, "one\r\n");
        assert_eq!(std::fs::read(&file).expect("bytes"), b"\xef\xbb\xbfone\r\n");
        std::fs::write(&file, "someone else\n").expect("outside edit");
        assert_eq!(write_text(&root, &path, &after, "mine\n", &data), Err("conflict".to_string()));
        assert_eq!(std::fs::read_to_string(&file).expect("text"), "someone else\n");
        let now = read_text(&path).expect("read");
        assert_eq!(write_text(&root, &path, &now, "mine\n", &file), Err("no-backup".to_string()));
        assert_eq!(std::fs::read_to_string(&file).expect("text"), "someone else\n");
        let _ = std::fs::remove_dir_all(&data);
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn refuses_binary_bad_utf8_folders_and_paths_outside_the_root() {
        let d = dir("refuse");
        let inner = d.join("repo");
        std::fs::create_dir_all(&inner).expect("repo");
        let p = |n: &str| d.join(n).to_string_lossy().into_owned();
        std::fs::write(d.join("bin"), b"a\0b").expect("bin");
        std::fs::write(d.join("latin"), b"caf\xe9\n").expect("latin");
        std::fs::write(d.join("out.txt"), "x\n").expect("out");
        assert_eq!(read_text(&p("bin")), Err("binary"));
        assert_eq!(read_text(&p("latin")), Err("encoding"));
        assert_eq!(read_text(&p("repo")), Err("not-file"));
        assert_eq!(read_text(&p("gone")), Err("missing"));
        let seen = read_text(&p("out.txt")).expect("read");
        assert_eq!(write_text(&inner.to_string_lossy(), &p("out.txt"), &seen, "y\n", &d.join("data")), Err("denied".to_string()));
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn squash_is_never_aborted_because_it_would_reset() {
        assert!(!can_abort("squash"));
        for kind in ["merge", "rebase", "cherry-pick", "revert"] {
            assert!(can_abort(kind), "{kind}");
        }
    }
}
