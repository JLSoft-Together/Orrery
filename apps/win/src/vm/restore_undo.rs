use super::prefs::Prefs;
use std::path::{Path, PathBuf};

pub const KEEP: usize = 3;
const PREFIX: &str = "prefs-before-restore-";
const SUFFIX: &str = ".json";

pub fn stamp_now() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_millis() as u64).unwrap_or(0)
}

pub fn file_name(stamp: u64) -> String {
    format!("{PREFIX}{stamp:016}{SUFFIX}")
}

pub fn list(dir: &Path) -> Vec<PathBuf> {
    let Ok(rd) = std::fs::read_dir(dir) else { return Vec::new() };
    let mut found: Vec<PathBuf> = rd
        .filter_map(Result::ok)
        .map(|e| e.path())
        .filter(|p| p.file_name().and_then(|n| n.to_str()).is_some_and(|n| n.starts_with(PREFIX) && n.ends_with(SUFFIX)))
        .collect();
    found.sort();
    found.reverse();
    found
}

pub fn prune(dir: &Path) {
    for old in list(dir).into_iter().skip(KEEP) {
        let _ = std::fs::remove_file(old);
    }
}

pub fn snapshot(dir: &Path, prefs: &Prefs, stamp: u64) -> std::io::Result<PathBuf> {
    std::fs::create_dir_all(dir)?;
    let path = dir.join(file_name(stamp));
    let tmp = dir.join(format!("{}.tmp", file_name(stamp)));
    let body = serde_json::to_vec_pretty(&prefs.clone().sanitized()).map_err(std::io::Error::other)?;
    write_private(&tmp, &body)?;
    std::fs::rename(tmp, &path)?;
    prune(dir);
    Ok(path)
}

fn write_private(path: &Path, body: &[u8]) -> std::io::Result<()> {
    use std::io::Write;
    let mut opts = std::fs::OpenOptions::new();
    opts.write(true).create(true).truncate(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut opts, 0o600);
    opts.open(path)?.write_all(body)
}

pub fn latest(dir: &Path) -> Option<PathBuf> {
    list(dir).into_iter().next()
}

pub fn read(path: &Path) -> Option<Prefs> {
    let text = std::fs::read_to_string(path).ok()?;
    serde_json::from_str::<Prefs>(&text).ok().map(Prefs::sanitized)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tmp(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("orrery-restore-undo-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        d
    }

    #[test]
    fn snapshot_keeps_only_the_three_newest() {
        let dir = tmp("keep");
        for i in 1..=5u64 {
            let p = Prefs { term_font: 10 + i as u8, ..Default::default() };
            snapshot(&dir, &p, i).unwrap();
        }
        let names: Vec<String> = list(&dir).iter().map(|p| p.file_name().unwrap().to_string_lossy().into_owned()).collect();
        assert_eq!(names, vec![file_name(5), file_name(4), file_name(3)]);
        assert_eq!(read(&latest(&dir).unwrap()).unwrap().term_font, 15);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[cfg(unix)]
    #[test]
    fn snapshot_file_is_owner_only() {
        use std::os::unix::fs::PermissionsExt;
        let dir = tmp("mode");
        let p = snapshot(&dir, &Prefs::default(), 1).unwrap();
        assert_eq!(std::fs::metadata(&p).unwrap().permissions().mode() & 0o777, 0o600);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn other_files_are_left_alone_and_missing_dir_is_empty() {
        let dir = tmp("other");
        assert!(list(&dir).is_empty() && latest(&dir).is_none());
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("prefs-v1.json"), "{}").unwrap();
        std::fs::write(dir.join(file_name(1)), "not json").unwrap();
        snapshot(&dir, &Prefs::default(), 2).unwrap();
        assert!(dir.join("prefs-v1.json").exists());
        assert_eq!(list(&dir).len(), 2);
        assert!(read(&dir.join(file_name(1))).is_none());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
