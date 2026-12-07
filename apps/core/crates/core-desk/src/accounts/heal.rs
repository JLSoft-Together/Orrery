use std::collections::HashSet;
use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};

use super::link;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Absorb {
    pub moved: usize,
    pub renamed: usize,
    pub left: Vec<PathBuf>,
}

fn exists(p: &Path) -> bool {
    fs::symlink_metadata(p).is_ok()
}

pub fn free_name(dir: &Path, name: &str, id: &str) -> PathBuf {
    let first = dir.join(name);
    if !exists(&first) {
        return first;
    }
    let base = format!("{name}.from-{id}");
    let mut cand = dir.join(&base);
    let mut n = 2;
    while exists(&cand) {
        cand = dir.join(format!("{base}-{n}"));
        n += 1;
    }
    cand
}

fn move_one(src: &Path, dst: &Path, is_file: bool) -> io::Result<()> {
    match fs::rename(src, dst) {
        Ok(()) => Ok(()),
        Err(e) if is_file => {
            fs::copy(src, dst).map_err(|_| e)?;
            fs::remove_file(src)
        }
        Err(e) => Err(e),
    }
}

pub fn absorb_dir(real: &Path, shared: &Path, id: &str) -> io::Result<Absorb> {
    let mut out = Absorb::default();
    let mut dirs: Vec<PathBuf> = Vec::new();
    let mut stack: Vec<(PathBuf, PathBuf)> = vec![(real.to_path_buf(), shared.to_path_buf())];
    while let Some((src, dst)) = stack.pop() {
        dirs.push(src.clone());
        let mut entries: Vec<fs::DirEntry> = fs::read_dir(&src)?.filter_map(Result::ok).collect();
        entries.sort_by_key(|e| e.file_name());
        for entry in entries {
            let sp = entry.path();
            let Some(name) = entry.file_name().to_str().map(str::to_string) else {
                out.left.push(sp);
                continue;
            };
            let Ok(meta) = fs::symlink_metadata(&sp) else { continue };
            let ft = meta.file_type();
            if ft.is_dir() && !ft.is_symlink() {
                let dp = dst.join(&name);
                let target_dir = fs::symlink_metadata(&dp).map(|m| m.is_dir() || link::is_link_dir(&dp)).unwrap_or(false);
                if target_dir {
                    stack.push((sp, dp));
                    continue;
                }
                let dp = free_name(&dst, &name, id);
                match fs::create_dir_all(&dp) {
                    Ok(()) => stack.push((sp, dp)),
                    Err(_) => out.left.push(sp),
                }
                continue;
            }
            if let Err(e) = fs::create_dir_all(&dst) {
                out.left.push(sp);
                eprintln!("[accounts] heal mkdir: {e}");
                continue;
            }
            let dp = free_name(&dst, &name, id);
            let renamed = dp.file_name() != Some(entry.file_name().as_os_str());
            match move_one(&sp, &dp, ft.is_file()) {
                Ok(()) => {
                    out.moved += 1;
                    if renamed {
                        out.renamed += 1;
                    }
                }
                Err(_) => out.left.push(sp),
            }
        }
    }
    for d in dirs.into_iter().rev() {
        let _ = fs::remove_dir(&d);
    }
    if exists(real) && out.left.is_empty() {
        out.left.push(real.to_path_buf());
    }
    Ok(out)
}

fn split_lines(bytes: &[u8]) -> Vec<&[u8]> {
    let mut v: Vec<&[u8]> = bytes.split(|b| *b == b'\n').map(|l| l.strip_suffix(b"\r").unwrap_or(l)).collect();
    if v.last().is_some_and(|l| l.is_empty()) {
        v.pop();
    }
    v
}

pub fn merge_lines(from: &Path, into: &Path) -> io::Result<usize> {
    let src = fs::read(from)?;
    let dst = match fs::read(into) {
        Ok(b) => b,
        Err(e) if e.kind() == io::ErrorKind::NotFound => Vec::new(),
        Err(e) => return Err(e),
    };
    let mut seen: HashSet<&[u8]> = split_lines(&dst).into_iter().collect();
    let mut add: Vec<u8> = Vec::new();
    let mut n = 0;
    for line in split_lines(&src) {
        if line.is_empty() || !seen.insert(line) {
            continue;
        }
        add.extend_from_slice(line);
        add.push(b'\n');
        n += 1;
    }
    if n == 0 {
        return Ok(0);
    }
    let mut f = fs::OpenOptions::new().create(true).append(true).open(into)?;
    if !dst.is_empty() && !dst.ends_with(b"\n") {
        f.write_all(b"\n")?;
    }
    f.write_all(&add)?;
    f.sync_all()?;
    Ok(n)
}

pub fn relink_file(shared: &Path, own: &Path) -> io::Result<()> {
    let name = own.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    let tmp = own.with_file_name(format!("{name}.tmp-link"));
    let _ = fs::remove_file(&tmp);
    link::hard_link(shared, &tmp)?;
    if let Err(e) = fs::rename(&tmp, own) {
        let _ = fs::remove_file(&tmp);
        return Err(e);
    }
    Ok(())
}

pub fn heal_hardlink(shared: &Path, own: &Path) -> io::Result<usize> {
    if exists(own) && !link::is_link(own) {
        let n = merge_lines(own, shared)?;
        relink_file(shared, own)?;
        return Ok(n);
    }
    if link::is_link(own) {
        fs::remove_file(own)?;
    }
    link::hard_link(shared, own)?;
    Ok(0)
}
