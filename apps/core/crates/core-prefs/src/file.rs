use std::fs;
use std::io::{ErrorKind, Write};
use std::path::{Path, PathBuf};

use serde_json::Value;

use crate::doc::{Doc, FORMAT, VERSION};
use crate::time::now_ms;

pub const FILE: &str = "prefs.json";
pub const TMP: &str = "prefs.json.tmp";
pub const BAK: &str = "prefs.json.bak";
pub const BACKUPS: &str = "backups";
pub const IMPORT_PREFIX: &str = "prefs-import-";
pub const KEEP_IMPORTS: usize = 3;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Source {
    Missing,
    Main,
    Backup,
    Corrupt,
    Foreign,
    Unreadable,
}

#[derive(Debug)]
pub struct Loaded {
    pub doc: Doc,
    pub source: Source,
    pub read_only: bool,
}

pub fn upgrade(raw: Value) -> Result<Doc, Source> {
    let format = raw.get("format").and_then(Value::as_str);
    let version = raw.get("version").and_then(Value::as_u64);
    match (format, version) {
        (Some(FORMAT), Some(v)) if v == u64::from(VERSION) => serde_json::from_value(raw).map_err(|_| Source::Corrupt),
        (Some(FORMAT), Some(v)) if v > u64::from(VERSION) => Err(Source::Foreign),
        (Some(FORMAT), Some(_)) => Err(Source::Corrupt),
        _ => Err(Source::Foreign),
    }
}

fn parse(bytes: &[u8]) -> Result<Doc, Source> {
    let raw: Value = serde_json::from_slice(bytes).map_err(|_| Source::Corrupt)?;
    upgrade(raw)
}

fn read(path: &Path) -> Result<Option<Vec<u8>>, ()> {
    match fs::read(path) {
        Ok(b) => Ok(Some(b)),
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(None),
        Err(_) => Err(()),
    }
}

fn copy_aside(dir: &Path, name: &str) -> Option<PathBuf> {
    let to = dir.join(format!("{FILE}.{name}-{}", now_ms()));
    fs::copy(dir.join(FILE), &to).ok().map(|_| to)
}

fn newest(a: Option<Doc>, b: Option<Doc>) -> Option<Doc> {
    match (a, b) {
        (Some(a), Some(b)) => Some(if a.rev >= b.rev { a } else { b }),
        (a, b) => a.or(b),
    }
}

pub fn load(dir: &Path) -> Loaded {
    let main = read(&dir.join(FILE));
    let bak = || read(&dir.join(BAK)).ok().flatten().and_then(|b| parse(&b).ok());
    match main {
        Err(()) => Loaded { doc: Doc::default(), source: Source::Unreadable, read_only: true },
        Ok(None) => match newest(read(&dir.join(TMP)).ok().flatten().and_then(|b| parse(&b).ok()), bak()) {
            Some(doc) => Loaded { doc, source: Source::Backup, read_only: false },
            None => Loaded { doc: Doc::default(), source: Source::Missing, read_only: false },
        },
        Ok(Some(bytes)) => match parse(&bytes) {
            Ok(doc) => Loaded { doc, source: Source::Main, read_only: false },
            Err(Source::Foreign) => {
                copy_aside(dir, "foreign");
                Loaded { doc: Doc::default(), source: Source::Foreign, read_only: true }
            }
            Err(_) => {
                let moved = fs::rename(dir.join(FILE), dir.join(format!("{FILE}.corrupt-{}", now_ms()))).is_ok();
                match bak() {
                    Some(doc) => Loaded { doc, source: Source::Backup, read_only: !moved },
                    None => Loaded { doc: Doc::default(), source: Source::Corrupt, read_only: !moved },
                }
            }
        },
    }
}

fn sync_dir(dir: &Path) {
    #[cfg(unix)]
    if let Ok(d) = fs::File::open(dir) {
        let _ = d.sync_all();
    }
    #[cfg(not(unix))]
    let _ = dir;
}

pub fn write_atomic(dir: &Path, bytes: &[u8]) -> std::io::Result<()> {
    fs::create_dir_all(dir)?;
    let tmp = dir.join(TMP);
    {
        let mut f = fs::File::create(&tmp)?;
        f.write_all(bytes)?;
        f.sync_all()?;
    }
    let main = dir.join(FILE);
    if main.exists() {
        fs::rename(&main, dir.join(BAK))?;
    }
    fs::rename(&tmp, &main)?;
    sync_dir(dir);
    Ok(())
}

pub fn write_import_backup(dir: &Path, bytes: &[u8], stamp: u64) -> std::io::Result<PathBuf> {
    let folder = dir.join(BACKUPS);
    fs::create_dir_all(&folder)?;
    let path = folder.join(format!("{IMPORT_PREFIX}{stamp}.json"));
    let tmp = folder.join(format!("{IMPORT_PREFIX}{stamp}.json.tmp"));
    {
        let mut f = fs::File::create(&tmp)?;
        f.write_all(bytes)?;
        f.sync_all()?;
    }
    fs::rename(&tmp, &path)?;
    prune_imports(&folder);
    Ok(path)
}

fn prune_imports(folder: &Path) {
    let Ok(list) = fs::read_dir(folder) else { return };
    let mut found: Vec<(u64, PathBuf)> = list
        .filter_map(Result::ok)
        .filter_map(|e| {
            let name = e.file_name().to_string_lossy().into_owned();
            let stamp = name.strip_prefix(IMPORT_PREFIX)?.strip_suffix(".json")?.parse::<u64>().ok()?;
            Some((stamp, e.path()))
        })
        .collect();
    found.sort_by_key(|f| std::cmp::Reverse(f.0));
    for (_, path) in found.into_iter().skip(KEEP_IMPORTS) {
        let _ = fs::remove_file(path);
    }
}
