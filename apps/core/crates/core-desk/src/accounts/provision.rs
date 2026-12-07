use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use super::layout::{self, Kind};
use super::{heal, id_of_home, link, Provider};

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PrepareReport {
    pub linked: Vec<String>,
    pub healed: Vec<String>,
    pub skipped: Vec<String>,
    pub warnings: Vec<String>,
}

impl PrepareReport {
    fn warn(&mut self, name: &str, what: &str, e: impl std::fmt::Display) {
        self.warnings.push(format!("{name}: {what}: {e}"));
    }
}

pub const IMPORT_FILE: &str = "CLAUDE.md";

pub fn import_line(shared_root: &Path) -> String {
    let p = shared_root.join(IMPORT_FILE).to_string_lossy().replace('\\', "/");
    format!("@{p}\n")
}

fn exists(p: &Path) -> bool {
    fs::symlink_metadata(p).is_ok()
}

struct Item {
    name: String,
    is_dir: bool,
}

fn items_of(d: &Path, r: &mut PrepareReport) -> io::Result<Vec<Item>> {
    let mut out = Vec::new();
    for entry in fs::read_dir(d)? {
        let Ok(entry) = entry else { continue };
        let Some(name) = entry.file_name().to_str().map(str::to_string) else {
            r.warn(&entry.file_name().to_string_lossy(), "name", "not utf-8");
            continue;
        };
        let p = entry.path();
        match fs::metadata(&p) {
            Ok(m) => out.push(Item { name, is_dir: m.is_dir() }),
            Err(e) => r.warn(&name, "dangling", e),
        }
    }
    out.sort_by(|a, b| a.name.cmp(&b.name));
    Ok(out)
}

pub fn prepare(provider: Provider, d: &Path, h: &Path) -> io::Result<PrepareReport> {
    let id = id_of_home(h).unwrap_or_else(|| "account".into());
    let mut r = PrepareReport::default();
    if link::is_link(h) {
        return Err(io::Error::new(io::ErrorKind::InvalidInput, "home is a link"));
    }
    fs::create_dir_all(d)?;
    fs::create_dir_all(h)?;
    for name in layout::hardlink_required(provider) {
        let f = d.join(name);
        if !exists(&f) {
            if let Err(e) = fs::OpenOptions::new().create(true).append(true).open(&f) {
                r.warn(name, "create", e);
            }
        }
    }
    prune_dangling(d, h, &mut r);
    for item in items_of(d, &mut r)? {
        let (src, own) = (d.join(&item.name), h.join(&item.name));
        match layout::classify(provider, &item.name, item.is_dir) {
            Kind::ShareDir => share_dir(&src, &own, &item.name, &id, &mut r),
            Kind::ShareHardlink => share_hardlink(&src, &own, &item.name, &mut r),
            Kind::ShareImport => share_import(d, &src, &own, &item.name, &mut r),
            Kind::Sync => r.skipped.push(item.name),
            Kind::Private | Kind::Skip => {}
        }
    }
    if provider == Provider::Claude {
        match super::plugins::fix_paths(d, h) {
            Ok(files) => r.healed.extend(files.into_iter().map(|f| format!("plugins/{f}"))),
            Err(e) => r.warn("plugins", "paths", e),
        }
    }
    Ok(r)
}

fn prune_dangling(d: &Path, h: &Path, r: &mut PrepareReport) {
    let Ok(rd) = fs::read_dir(h) else { return };
    for entry in rd.filter_map(Result::ok) {
        let p = entry.path();
        if !link::is_link_dir(&p) || fs::metadata(&p).is_ok() {
            continue;
        }
        let name = entry.file_name().to_string_lossy().into_owned();
        let into_d = link::link_target(&p).is_some_and(|t| t.parent().is_some_and(|parent| link::same_path(parent, d)));
        if !into_d {
            r.warn(&name, "dangling link", "kept");
            continue;
        }
        match link::remove_link_dir(&p) {
            Ok(()) => r.healed.push(format!("{name} (removed)")),
            Err(e) => r.warn(&name, "unlink", e),
        }
    }
}

fn share_dir(src: &Path, own: &Path, name: &str, id: &str, r: &mut PrepareReport) {
    if link::is_link_dir(own) {
        if link::points_to(own, src) && fs::metadata(own).is_ok() {
            return;
        }
        if let Err(e) = link::remove_link_dir(own) {
            return r.warn(name, "unlink", e);
        }
        match link::dir_link(src, own) {
            Ok(()) => r.healed.push(name.into()),
            Err(e) => r.warn(name, "link", e),
        }
        return;
    }
    let meta = fs::symlink_metadata(own);
    if meta.is_err() {
        return match link::dir_link(src, own) {
            Ok(()) => r.linked.push(name.into()),
            Err(e) => r.warn(name, "link", e),
        };
    }
    if meta.is_ok_and(|m| !m.is_dir()) {
        return r.warn(name, "conflict", "file in home");
    }
    match heal::absorb_dir(own, src, id) {
        Ok(a) if a.left.is_empty() => match link::dir_link(src, own) {
            Ok(()) => r.healed.push(name.into()),
            Err(e) => r.warn(name, "link", e),
        },
        Ok(a) => r.warn(name, "absorb", format!("{} left", a.left.len())),
        Err(e) => r.warn(name, "absorb", e),
    }
}

fn share_hardlink(src: &Path, own: &Path, name: &str, r: &mut PrepareReport) {
    if !exists(own) {
        return match link::hard_link(src, own) {
            Ok(()) => r.linked.push(name.into()),
            Err(e) => r.warn(name, "hardlink", e),
        };
    }
    if link::same_file(src, own).unwrap_or(false) {
        return;
    }
    if fs::symlink_metadata(own).is_ok_and(|m| m.is_dir()) {
        return r.warn(name, "conflict", "dir in home");
    }
    match heal::heal_hardlink(src, own) {
        Ok(_) => r.healed.push(name.into()),
        Err(e) => r.warn(name, "heal", e),
    }
}

fn backup_name(own: &Path) -> PathBuf {
    let name = own.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    own.with_file_name(format!("{name}.orrery-bak"))
}

fn share_import(d: &Path, src: &Path, own: &Path, name: &str, r: &mut PrepareReport) {
    let line = import_line(d);
    if line.trim_end().contains(char::is_whitespace) {
        r.warnings.push(format!("{name}: import path has spaces, hardlink used"));
        return share_hardlink(src, own, name, r);
    }
    let meta = fs::symlink_metadata(own);
    if meta.as_ref().is_ok_and(|m| m.is_dir()) {
        return r.warn(name, "conflict", "dir in home");
    }
    let fresh = meta.is_err();
    if !fresh {
        if fs::read_to_string(own).ok().as_deref() == Some(line.as_str()) {
            return;
        }
        let shared = link::is_link(own) || link::same_file(src, own).unwrap_or(false);
        let res = if shared { fs::remove_file(own) } else { fs::rename(own, backup_name(own)) };
        if let Err(e) = res {
            return r.warn(name, "replace", e);
        }
    }
    match crate::util::write_atomic(own, &line) {
        Ok(()) if fresh => r.linked.push(name.into()),
        Ok(()) => r.healed.push(name.into()),
        Err(e) => r.warn(name, "write", e),
    }
}
