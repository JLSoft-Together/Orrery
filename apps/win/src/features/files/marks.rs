use super::tree_sync::norm;
use crate::ui::theme::{Theme, readable};
use crate::ui::tokens::parts::FileMark;
use crate::vm::git::GitChangeKind;
use gpui::Hsla;
use std::collections::HashMap;

pub const MARK_MIN_CONTRAST: f32 = 3.0;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct GitMarks {
    files: HashMap<String, GitChangeKind>,
    dirs: HashMap<String, GitChangeKind>,
}

fn rank(k: GitChangeKind) -> u8 {
    match k {
        GitChangeKind::Conflicted => 5,
        GitChangeKind::Deleted => 4,
        GitChangeKind::Modified | GitChangeKind::TypeChanged => 3,
        GitChangeKind::Renamed | GitChangeKind::Added => 2,
        GitChangeKind::Untracked => 1,
    }
}

impl GitMarks {
    pub fn from_paths(root: &str, changes: &[(String, GitChangeKind)]) -> GitMarks {
        let root = norm(root);
        let mut out = GitMarks::default();
        for (path, kind) in changes {
            let key = norm(path);
            if !key.starts_with(&format!("{root}/")) {
                continue;
            }
            out.files.insert(key.clone(), *kind);
            let mut at = key.as_str();
            while let Some((dir, _)) = at.rsplit_once('/') {
                if dir.len() <= root.len() {
                    break;
                }
                let slot = out.dirs.entry(dir.to_owned()).or_insert(*kind);
                if rank(*kind) > rank(*slot) {
                    *slot = *kind;
                }
                at = dir;
            }
        }
        out
    }

    pub fn is_empty(&self) -> bool {
        self.files.is_empty()
    }

    pub fn of(&self, path: &str, is_dir: bool) -> Option<GitChangeKind> {
        let key = norm(path);
        if is_dir { self.dirs.get(&key) } else { self.files.get(&key) }.copied()
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MarksGate {
    running: bool,
    again: bool,
}

impl MarksGate {
    pub fn request(&mut self) -> bool {
        if self.running {
            self.again = true;
            false
        } else {
            self.running = true;
            true
        }
    }

    pub fn finish(&mut self) -> bool {
        if std::mem::take(&mut self.again) {
            true
        } else {
            self.running = false;
            false
        }
    }

    pub fn running(&self) -> bool {
        self.running
    }
}

pub fn mark_color(kind: GitChangeKind, th: &Theme) -> Hsla {
    let dark = th.is_dark();
    let base = match kind {
        GitChangeKind::Modified | GitChangeKind::TypeChanged => FileMark::modified(dark),
        GitChangeKind::Added | GitChangeKind::Untracked => th.diff_add,
        GitChangeKind::Deleted => FileMark::deleted(dark),
        GitChangeKind::Renamed => th.working,
        GitChangeKind::Conflicted => th.error,
    };
    readable(base, th.surface, MARK_MIN_CONTRAST)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn marks() -> GitMarks {
        GitMarks::from_paths("C:\\r", &[("C:/r/src/a.rs".into(), GitChangeKind::Modified), ("c:/r/src/deep/b.rs".into(), GitChangeKind::Untracked), ("C:/other/x".into(), GitChangeKind::Added)])
    }

    #[test]
    fn files_and_parent_folders_are_marked_regardless_of_slash_and_case() {
        let m = marks();
        assert_eq!(m.of("C:\\r\\src\\a.rs", false), Some(GitChangeKind::Modified));
        assert_eq!(m.of("C:/r/src", true), Some(GitChangeKind::Modified));
        assert_eq!(m.of("C:/r/src/deep", true), Some(GitChangeKind::Untracked));
        assert_eq!(m.of("C:/r", true), None);
        assert_eq!(m.of("C:/other/x", false), None);
        assert_eq!(m.of("C:/r/src/a.rs", true), None);
    }

    #[test]
    fn a_folder_shows_its_most_severe_child() {
        let m = GitMarks::from_paths("/r", &[("/r/d/a".into(), GitChangeKind::Untracked), ("/r/d/b".into(), GitChangeKind::Deleted), ("/r/d/c".into(), GitChangeKind::Modified)]);
        assert_eq!(m.of("/r/d", true), Some(GitChangeKind::Deleted));
    }
}
