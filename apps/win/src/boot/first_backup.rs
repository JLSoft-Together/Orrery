use std::fs;
use std::io::{self, ErrorKind, Write};
use std::path::{Path, PathBuf};

pub const MARKER: &str = "native-first.json";
pub const DIR_PREFIX: &str = "native-first-";
pub const BACKUPS: &str = "backups";
pub const REMOTE: &str = "remote";
pub const REMOTE_SKIP: [&str; 1] = ["apk"];

#[derive(Debug, PartialEq, Eq)]
pub enum Outcome {
    Already,
    Done { dir: Option<PathBuf>, files: usize, bytes: u64 },
}

#[derive(Debug)]
pub struct Failure {
    pub file: Option<PathBuf>,
    pub kind: ErrorKind,
}

impl Failure {
    fn at(file: Option<&Path>, e: &io::Error) -> Failure {
        Failure { file: file.map(Path::to_path_buf), kind: e.kind() }
    }

    pub fn disk_full(&self) -> bool {
        self.kind == ErrorKind::StorageFull
    }
}

pub type CopyFn<'a> = &'a dyn Fn(&Path, &Path) -> io::Result<u64>;

pub fn done(data_dir: &Path) -> bool {
    data_dir.join(MARKER).is_file()
}

fn is_json(name: &Path) -> bool {
    name.extension().is_some_and(|e| e.eq_ignore_ascii_case("json"))
}

fn walk(root: &Path, rel: &Path, out: &mut Vec<PathBuf>) -> io::Result<()> {
    for entry in fs::read_dir(root.join(rel))? {
        let entry = entry?;
        let kind = entry.file_type()?;
        let child = rel.join(entry.file_name());
        if kind.is_symlink() {
            continue;
        }
        if kind.is_dir() {
            if rel == Path::new(REMOTE) && REMOTE_SKIP.iter().any(|s| entry.file_name() == *s) {
                continue;
            }
            walk(root, &child, out)?;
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
        if kind.is_file() && is_json(&name) {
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

fn copy_all(data_dir: &Path, into: &Path, files: &[PathBuf], copy: CopyFn) -> Result<u64, Failure> {
    let mut total = 0u64;
    for rel in files {
        let fail = |e: &io::Error| Failure::at(Some(rel), e);
        let dest = into.join(rel);
        if let Some(parent) = dest.parent() {
            fs::create_dir_all(parent).map_err(|e| fail(&e))?;
        }
        let n = copy(&data_dir.join(rel), &dest).map_err(|e| fail(&e))?;
        let landed = fs::metadata(&dest).map_err(|e| fail(&e))?.len();
        if landed != n {
            return Err(Failure { file: Some(rel.clone()), kind: ErrorKind::InvalidData });
        }
        total += n;
    }
    Ok(total)
}

pub fn run(data_dir: &Path, stamp: &str, copy: CopyFn) -> Result<Outcome, Failure> {
    if done(data_dir) {
        return Ok(Outcome::Already);
    }
    let files = sources(data_dir).map_err(|e| Failure::at(None, &e))?;
    let marker_fail = |e: io::Error| Failure::at(Some(Path::new(MARKER)), &e);
    if files.is_empty() {
        write_marker(data_dir, stamp, None, 0, 0).map_err(marker_fail)?;
        return Ok(Outcome::Done { dir: None, files: 0, bytes: 0 });
    }
    let backups = data_dir.join(BACKUPS);
    fs::create_dir_all(&backups).map_err(|e| Failure::at(Some(Path::new(BACKUPS)), &e))?;
    let name = format!("{DIR_PREFIX}{stamp}");
    let partial = backups.join(format!("{name}.partial"));
    fs::create_dir(&partial).map_err(|e| Failure::at(Some(Path::new(BACKUPS)), &e))?;
    let bytes = match copy_all(data_dir, &partial, &files, copy) {
        Ok(b) => b,
        Err(f) => {
            let _ = fs::remove_dir_all(&partial);
            return Err(f);
        }
    };
    let dir = backups.join(&name);
    if let Err(e) = fs::rename(&partial, &dir) {
        let _ = fs::remove_dir_all(&partial);
        return Err(Failure::at(Some(Path::new(BACKUPS)), &e));
    }
    write_marker(data_dir, stamp, Some(&format!("{BACKUPS}/{name}")), files.len(), bytes).map_err(marker_fail)?;
    Ok(Outcome::Done { dir: Some(dir), files: files.len(), bytes })
}
