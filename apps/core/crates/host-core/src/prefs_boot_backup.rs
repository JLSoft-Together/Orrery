use std::fs;
use std::io::{self, ErrorKind, Write};
use std::path::{Path, PathBuf};

pub const MARKER: &str = "native-first.json";
pub const DIR_PREFIX: &str = "native-first-";
pub const PARTIAL: &str = ".partial";
pub const BACKUPS: &str = "backups";
const REMOTE: &str = "remote";
const REMOTE_SKIP: &str = "apk";

#[derive(Debug, PartialEq, Eq)]
pub enum BackupOutcome {
    Already,
    Done { dir: Option<PathBuf>, files: usize, bytes: u64 },
}

#[derive(Debug, PartialEq, Eq)]
pub struct BackupFailure {
    pub file: Option<PathBuf>,
    pub kind: ErrorKind,
}

impl BackupFailure {
    fn at(file: impl Into<Option<PathBuf>>, e: &io::Error) -> BackupFailure {
        BackupFailure { file: file.into(), kind: e.kind() }
    }

    pub fn disk_full(&self) -> bool {
        matches!(self.kind, ErrorKind::StorageFull | ErrorKind::QuotaExceeded)
    }
}

pub type CopyFn<'a> = &'a dyn Fn(&Path, &Path) -> io::Result<u64>;

pub fn synced_copy(from: &Path, to: &Path) -> io::Result<u64> {
    let mut src = fs::File::open(from)?;
    let mut dest = fs::File::create_new(to)?;
    dest.set_permissions(src.metadata()?.permissions())?;
    let n = io::copy(&mut src, &mut dest)?;
    dest.sync_all()?;
    Ok(n)
}

fn sync_dir(dir: &Path) -> io::Result<()> {
    if cfg!(unix) {
        fs::File::open(dir)?.sync_all()?;
    }
    Ok(())
}

fn walk(root: &Path, rel: &Path, out: &mut Vec<PathBuf>) -> io::Result<()> {
    for entry in fs::read_dir(root.join(rel))? {
        let entry = entry?;
        let kind = entry.file_type()?;
        let child = rel.join(entry.file_name());
        if kind.is_dir() {
            if rel != Path::new(REMOTE) || entry.file_name() != REMOTE_SKIP {
                walk(root, &child, out)?;
            }
        } else if kind.is_file() {
            out.push(child);
        }
    }
    Ok(())
}

pub fn sources(data_dir: &Path) -> io::Result<Vec<PathBuf>> {
    let list = match fs::read_dir(data_dir) {
        Ok(l) => l,
        Err(e) if e.kind() == ErrorKind::NotFound => return Ok(Vec::new()),
        Err(e) => return Err(e),
    };
    let mut out = Vec::new();
    for entry in list {
        let entry = entry?;
        let kind = entry.file_type()?;
        let name = PathBuf::from(entry.file_name());
        if kind.is_file() && name.extension().is_some_and(|e| e.eq_ignore_ascii_case("json")) {
            out.push(name);
        } else if kind.is_dir() && name == Path::new(REMOTE) {
            walk(data_dir, &name, &mut out)?;
        }
    }
    out.sort();
    Ok(out)
}

fn write_marker(data_dir: &Path, stamp: &str, dir: Option<&str>, files: usize, bytes: u64) -> io::Result<()> {
    fs::create_dir_all(data_dir)?;
    let body = serde_json::json!({ "version": 1, "at": stamp, "dir": dir, "files": files, "bytes": bytes });
    let tmp = data_dir.join(format!("{MARKER}.tmp"));
    {
        let mut f = fs::File::create(&tmp)?;
        f.write_all(body.to_string().as_bytes())?;
        f.sync_all()?;
    }
    fs::rename(&tmp, data_dir.join(MARKER))
}

fn copy_all(data_dir: &Path, into: &Path, files: &[PathBuf], copy: CopyFn) -> Result<u64, BackupFailure> {
    let mut total = 0u64;
    for rel in files {
        let fail = |e: io::Error| BackupFailure::at(rel.clone(), &e);
        let dest = into.join(rel);
        if let Some(parent) = dest.parent() {
            fs::create_dir_all(parent).map_err(fail)?;
        }
        let n = copy(&data_dir.join(rel), &dest).map_err(fail)?;
        if fs::metadata(&dest).map_err(fail)?.len() != n {
            return Err(BackupFailure { file: Some(rel.clone()), kind: ErrorKind::InvalidData });
        }
        total += n;
    }
    Ok(total)
}

fn drop_partials(backups: &Path) {
    let Ok(list) = fs::read_dir(backups) else { return };
    for entry in list.flatten() {
        let name = entry.file_name();
        let name = name.to_string_lossy();
        if name.starts_with(DIR_PREFIX) && name.ends_with(PARTIAL) && entry.file_type().is_ok_and(|t| t.is_dir()) {
            let _ = fs::remove_dir_all(entry.path());
        }
    }
}

pub fn first_backup(data_dir: &Path, stamp: &str, copy: CopyFn) -> Result<BackupOutcome, BackupFailure> {
    if data_dir.join(MARKER).is_file() {
        return Ok(BackupOutcome::Already);
    }
    let files = sources(data_dir).map_err(|e| BackupFailure::at(None, &e))?;
    let marker_fail = |e: io::Error| BackupFailure::at(PathBuf::from(MARKER), &e);
    if files.is_empty() {
        write_marker(data_dir, stamp, None, 0, 0).map_err(marker_fail)?;
        return Ok(BackupOutcome::Done { dir: None, files: 0, bytes: 0 });
    }
    let backups = data_dir.join(BACKUPS);
    let dir_fail = |e: io::Error| BackupFailure::at(PathBuf::from(BACKUPS), &e);
    fs::create_dir_all(&backups).map_err(dir_fail)?;
    drop_partials(&backups);
    let name = format!("{DIR_PREFIX}{stamp}");
    let partial = backups.join(format!("{name}{PARTIAL}"));
    fs::create_dir(&partial).map_err(dir_fail)?;
    let dir = backups.join(&name);
    let landed = copy_all(data_dir, &partial, &files, copy).and_then(|bytes| {
        fs::rename(&partial, &dir).and_then(|()| sync_dir(&backups)).map_err(dir_fail)?;
        Ok(bytes)
    });
    let bytes = match landed {
        Ok(b) => b,
        Err(f) => {
            let _ = fs::remove_dir_all(&partial);
            return Err(f);
        }
    };
    write_marker(data_dir, stamp, Some(&format!("{BACKUPS}/{name}")), files.len(), bytes).map_err(marker_fail)?;
    Ok(BackupOutcome::Done { dir: Some(dir), files: files.len(), bytes })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tmp(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("orrery-pbb-test-{name}-{}-{}", std::process::id(), crate::config::random_hex(4)));
        fs::create_dir_all(&d).unwrap();
        d
    }

    fn seed(d: &Path) {
        fs::write(d.join("prefs.json"), "{\"a\":1}").unwrap();
        fs::write(d.join("shell.log"), "x").unwrap();
        fs::create_dir_all(d.join("remote/apk")).unwrap();
        fs::write(d.join("remote/devices.bin"), "dev").unwrap();
        fs::write(d.join("remote/apk/big.apk"), "apk").unwrap();
    }

    fn names(d: &Path) -> Vec<String> {
        let mut v: Vec<String> = fs::read_dir(d).unwrap().map(|e| e.unwrap().file_name().to_string_lossy().into_owned()).collect();
        v.sort();
        v
    }

    #[test]
    fn the_first_start_copies_once_and_the_second_start_does_nothing() {
        let d = tmp("once");
        seed(&d);
        let BackupOutcome::Done { dir: Some(dir), files, bytes } = first_backup(&d, "1", &synced_copy).unwrap() else { panic!("expected a copy") };
        assert_eq!((files, bytes), (2, 10));
        assert_eq!(fs::read_to_string(dir.join("prefs.json")).unwrap(), "{\"a\":1}");
        assert!(dir.join("remote/devices.bin").is_file());
        assert!(!dir.join("remote/apk").exists());
        fs::write(d.join("prefs.json"), "changed").unwrap();
        assert_eq!(first_backup(&d, "2", &synced_copy).unwrap(), BackupOutcome::Already);
        assert_eq!(names(&d.join(BACKUPS)), ["native-first-1"]);
        let _ = fs::remove_dir_all(d);
    }

    #[test]
    fn a_missing_data_dir_only_gets_the_marker() {
        let root = tmp("missing");
        let d = root.join("ccm");
        assert_eq!(first_backup(&d, "1", &synced_copy).unwrap(), BackupOutcome::Done { dir: None, files: 0, bytes: 0 });
        assert_eq!(names(&d), [MARKER]);
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn a_full_disk_leaves_no_marker_and_no_half_copy_so_the_next_start_retries() {
        let d = tmp("full");
        seed(&d);
        let full = |from: &Path, to: &Path| {
            if from.ends_with("prefs.json") {
                return synced_copy(from, to);
            }
            Err(io::Error::from(ErrorKind::StorageFull))
        };
        let f = first_backup(&d, "1", &full).unwrap_err();
        assert!(f.disk_full());
        assert_eq!(f.file.as_deref(), Some(Path::new("remote/devices.bin")));
        assert!(!d.join(MARKER).exists());
        assert!(names(&d.join(BACKUPS)).is_empty());
        assert!(matches!(first_backup(&d, "2", &synced_copy), Ok(BackupOutcome::Done { files: 2, .. })));
        let _ = fs::remove_dir_all(d);
    }

    #[test]
    fn a_copy_cut_by_a_power_loss_is_replaced_and_other_backups_stay() {
        let d = tmp("power");
        seed(&d);
        fs::create_dir_all(d.join("backups/native-first-1.partial")).unwrap();
        fs::write(d.join("backups/native-first-1.partial/prefs.json"), "").unwrap();
        fs::create_dir_all(d.join("backups/prefs-import-1")).unwrap();
        fs::create_dir_all(d.join("backups/native-first-0")).unwrap();
        assert!(matches!(first_backup(&d, "2", &synced_copy), Ok(BackupOutcome::Done { files: 2, .. })));
        assert_eq!(names(&d.join(BACKUPS)), ["native-first-0", "native-first-2", "prefs-import-1"]);
        let _ = fs::remove_dir_all(d);
    }

    #[test]
    fn a_short_copy_is_refused() {
        let d = tmp("short");
        seed(&d);
        let short = |from: &Path, to: &Path| synced_copy(from, to).map(|n| n + 1);
        assert_eq!(first_backup(&d, "1", &short).unwrap_err().kind, ErrorKind::InvalidData);
        assert!(!d.join(MARKER).exists());
        let _ = fs::remove_dir_all(d);
    }

    #[cfg(unix)]
    #[test]
    fn symlinks_are_skipped_and_private_modes_are_kept() {
        use std::os::unix::fs::PermissionsExt;
        let d = tmp("links");
        let outside = tmp("links-out");
        fs::write(outside.join("secret.json"), "s").unwrap();
        fs::write(d.join("a.json"), "{}").unwrap();
        fs::set_permissions(d.join("a.json"), fs::Permissions::from_mode(0o600)).unwrap();
        std::os::unix::fs::symlink(outside.join("secret.json"), d.join("b.json")).unwrap();
        std::os::unix::fs::symlink(&outside, d.join("remote")).unwrap();
        let BackupOutcome::Done { dir: Some(dir), files, .. } = first_backup(&d, "1", &synced_copy).unwrap() else { panic!("expected a copy") };
        assert_eq!(files, 1);
        assert_eq!(fs::metadata(dir.join("a.json")).unwrap().permissions().mode() & 0o777, 0o600);
        let _ = fs::remove_dir_all(d);
        let _ = fs::remove_dir_all(outside);
    }
}
