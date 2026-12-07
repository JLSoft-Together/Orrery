use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use super::link;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RemoveReport {
    pub unlinked: usize,
    pub removed: usize,
    pub left: Vec<String>,
}

impl RemoveReport {
    fn fail(&mut self, p: &Path, e: io::Error) {
        self.left.push(format!("{}: {e}", p.display()));
    }
}

fn remove_file_any(p: &Path) -> io::Result<()> {
    match fs::remove_file(p) {
        Err(e) if e.kind() == io::ErrorKind::PermissionDenied => {
            let mut perm = fs::symlink_metadata(p)?.permissions();
            if !perm.readonly() {
                return Err(e);
            }
            #[allow(clippy::permissions_set_readonly_false)]
            perm.set_readonly(false);
            fs::set_permissions(p, perm)?;
            fs::remove_file(p)
        }
        r => r,
    }
}

fn remove_entry(p: &Path, r: &mut RemoveReport, stack: Option<&mut Vec<PathBuf>>) {
    let Ok(meta) = fs::symlink_metadata(p) else { return };
    if meta.file_type().is_symlink() {
        match link::remove_link(p) {
            Ok(()) => r.unlinked += 1,
            Err(e) => r.fail(p, e),
        }
        return;
    }
    if meta.is_dir() {
        if let Some(stack) = stack {
            stack.push(p.to_path_buf());
        }
        return;
    }
    match remove_file_any(p) {
        Ok(()) => r.removed += 1,
        Err(e) => r.fail(p, e),
    }
}

pub fn remove_tree_nofollow(root: &Path, r: &mut RemoveReport) {
    let Ok(meta) = fs::symlink_metadata(root) else { return };
    if meta.file_type().is_symlink() || !meta.is_dir() {
        return remove_entry(root, r, None);
    }
    let mut stack = vec![root.to_path_buf()];
    let mut order: Vec<PathBuf> = Vec::new();
    while let Some(dir) = stack.pop() {
        order.push(dir.clone());
        let rd = match fs::read_dir(&dir) {
            Ok(rd) => rd,
            Err(e) => {
                r.fail(&dir, e);
                continue;
            }
        };
        for entry in rd.filter_map(Result::ok) {
            remove_entry(&entry.path(), r, Some(&mut stack));
        }
    }
    for dir in order.into_iter().rev() {
        match fs::remove_dir(&dir) {
            Ok(()) => r.removed += 1,
            Err(e) if e.kind() == io::ErrorKind::NotFound => {}
            Err(e) => r.fail(&dir, e),
        }
    }
}

pub fn remove_home(home: &Path) -> RemoveReport {
    let mut r = RemoveReport::default();
    let Ok(meta) = fs::symlink_metadata(home) else { return r };
    if meta.file_type().is_symlink() {
        match link::remove_link(home) {
            Ok(()) => r.unlinked += 1,
            Err(e) => r.fail(home, e),
        }
        return r;
    }
    if !meta.is_dir() {
        r.fail(home, io::Error::new(io::ErrorKind::InvalidInput, "not a dir"));
        return r;
    }
    let entries: Vec<PathBuf> = match fs::read_dir(home) {
        Ok(rd) => rd.filter_map(Result::ok).map(|e| e.path()).collect(),
        Err(e) => {
            r.fail(home, e);
            return r;
        }
    };
    for p in entries {
        remove_tree_nofollow(&p, &mut r);
    }
    match fs::remove_dir(home) {
        Ok(()) => r.removed += 1,
        Err(e) => r.fail(home, e),
    }
    r
}

pub fn remove_account(account_dir: &Path) -> RemoveReport {
    let home = account_dir.join("home");
    let mut r = remove_home(&home);
    if fs::symlink_metadata(&home).is_ok() {
        return r;
    }
    if let Ok(rd) = fs::read_dir(account_dir) {
        for p in rd.filter_map(Result::ok).map(|e| e.path()) {
            remove_tree_nofollow(&p, &mut r);
        }
    }
    match fs::remove_dir(account_dir) {
        Ok(()) => r.removed += 1,
        Err(e) if e.kind() == io::ErrorKind::NotFound => {}
        Err(e) => r.fail(account_dir, e),
    }
    r
}
