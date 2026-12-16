use std::path::Path;

pub const GROUP_CAP: usize = 5;
pub const FILES_MIN_QUERY: usize = 2;
pub const INDEX_MAX: usize = 20_000;
const SKIP: [&str; 14] = [".git", "node_modules", "target", "build", "dist", ".gradle", ".dart_tool", ".idea", "Pods", ".next", "out", "DerivedData", ".venv", "__pycache__"];

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CapRow<S> {
    Item(usize),
    More(S, usize),
}

pub fn cap_groups<S: Copy + PartialEq>(visible: &[usize], section: impl Fn(usize) -> S, cap: usize) -> Vec<CapRow<S>> {
    let mut out = Vec::new();
    let mut order: Vec<S> = Vec::new();
    for &ix in visible {
        let s = section(ix);
        if !order.contains(&s) {
            order.push(s);
        }
    }
    for s in order {
        let members: Vec<usize> = visible.iter().copied().filter(|ix| section(*ix) == s).collect();
        out.extend(members.iter().take(cap).map(|ix| CapRow::Item(*ix)));
        if members.len() > cap {
            out.push(CapRow::More(s, members.len() - cap));
        }
    }
    out
}

pub fn session_bucket(status: super::status::Status) -> u8 {
    use super::status::Status;
    use core_vm::search::next::{BUCKET_ORDER, BucketInput, bucket_of};
    let raw = match status {
        Status::Waiting => "waiting",
        Status::Error => "error",
        Status::Working => "working",
        Status::Idle => "idle",
        Status::Done => "done",
        Status::Stale => "stale",
        Status::Unknown => "unknown",
    };
    let input = BucketInput { status: raw.to_owned(), attention: (status == Status::Done).then(|| "done".to_owned()), needs: None };
    let bucket = bucket_of(&input);
    BUCKET_ORDER.iter().position(|b| *b == bucket).unwrap_or(0) as u8
}

pub fn walk_files(root: &Path, max: usize) -> (Vec<String>, bool) {
    let mut out = Vec::new();
    let mut stack = vec![root.to_path_buf()];
    while let Some(dir) = stack.pop() {
        let Ok(rd) = std::fs::read_dir(&dir) else { continue };
        let mut entries: Vec<_> = rd.flatten().collect();
        entries.sort_by_key(|e| e.file_name());
        for e in entries {
            let name = e.file_name().to_string_lossy().into_owned();
            let Ok(ft) = e.file_type() else { continue };
            if ft.is_symlink() {
                continue;
            }
            if ft.is_dir() {
                if !SKIP.contains(&name.as_str()) {
                    stack.push(e.path());
                }
            } else if let Ok(rel) = e.path().strip_prefix(root) {
                if out.len() >= max {
                    return (out, true);
                }
                out.push(rel.to_string_lossy().replace('\\', "/"));
            }
        }
    }
    (out, false)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn groups_cap_at_five_with_more_rows() {
        let vis: Vec<usize> = (0..9).collect();
        let rows = cap_groups(&vis, |i| if i < 7 { 'a' } else { 'b' }, GROUP_CAP);
        assert_eq!(rows.len(), 8);
        assert_eq!(rows[5], CapRow::More('a', 2));
        assert_eq!(rows[6], CapRow::Item(7));
    }

    #[test]
    fn buckets_order_needs_running_done_recent() {
        use crate::vm::status::Status;
        assert_eq!(session_bucket(Status::Waiting), 0);
        assert_eq!(session_bucket(Status::Working), 1);
        assert_eq!(session_bucket(Status::Error), 0);
        assert_eq!(session_bucket(Status::Done), 2);
        assert_eq!(session_bucket(Status::Idle), 3);
        assert_eq!(session_bucket(Status::Stale), 3);
    }

    #[test]
    fn walk_skips_heavy_dirs() {
        let dir = std::env::temp_dir().join(format!("orrery-walk-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("src")).unwrap();
        std::fs::create_dir_all(dir.join("node_modules/x")).unwrap();
        std::fs::write(dir.join("src/a.rs"), "").unwrap();
        std::fs::write(dir.join("node_modules/x/b.js"), "").unwrap();
        std::fs::write(dir.join("README.md"), "").unwrap();
        let (files, cut) = walk_files(&dir, 10);
        assert_eq!((files.len(), cut), (2, false));
        assert!(files.contains(&"src/a.rs".to_owned()));
        assert!(walk_files(&dir, 1).1);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
