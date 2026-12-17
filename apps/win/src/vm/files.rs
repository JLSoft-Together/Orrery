use std::path::Path;
use thiserror::Error;

pub const READ_LIMIT: u64 = 2 << 20;
pub const MAX_DIR_ENTRIES: usize = 5000;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FileEntry {
    pub name: String,
    pub path: String,
    pub is_dir: bool,
    pub size: Option<u64>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FileRead {
    Text(String),
    Binary(u64),
    TooLarge(u64),
}

#[derive(Clone, Copy, Debug, Error, PartialEq, Eq)]
pub enum FileError {
    #[error("unavailable")]
    Unavailable,
    #[error("not found")]
    NotFound,
    #[error("denied")]
    Denied,
}

pub trait FileSource: Send + Sync {
    fn list(&self, dir: &str) -> Result<Vec<FileEntry>, FileError>;
    fn read(&self, path: &str, limit: u64) -> Result<FileRead, FileError>;

    fn is_sample(&self) -> bool {
        false
    }
}

pub const HIDDEN: [&str; 3] = [".git", ".DS_Store", "Thumbs.db"];

pub fn sort_entries(mut v: Vec<FileEntry>) -> Vec<FileEntry> {
    v.retain(|e| !HIDDEN.contains(&e.name.as_str()));
    v.sort_by(|a, b| b.is_dir.cmp(&a.is_dir).then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase())));
    v.truncate(MAX_DIR_ENTRIES);
    v
}

pub fn classify(bytes: Vec<u8>, size: u64, limit: u64) -> FileRead {
    if size > limit {
        return FileRead::TooLarge(size);
    }
    if bytes.iter().take(8192).any(|b| *b == 0) {
        return FileRead::Binary(size);
    }
    FileRead::Text(String::from_utf8_lossy(&bytes).into_owned())
}

pub fn join(dir: &str, name: &str) -> String {
    Path::new(dir).join(name).to_string_lossy().into_owned()
}

pub struct LocalFileSource;

fn io_err(e: &std::io::Error) -> FileError {
    match e.kind() {
        std::io::ErrorKind::NotFound => FileError::NotFound,
        std::io::ErrorKind::PermissionDenied => FileError::Denied,
        _ => FileError::Unavailable,
    }
}

impl FileSource for LocalFileSource {
    fn list(&self, dir: &str) -> Result<Vec<FileEntry>, FileError> {
        let rd = std::fs::read_dir(dir).map_err(|e| io_err(&e))?;
        let mut out = Vec::new();
        for e in rd.flatten().take(MAX_DIR_ENTRIES * 2) {
            let name = e.file_name().to_string_lossy().into_owned();
            let meta = e.metadata().ok();
            let is_dir = e.file_type().is_ok_and(|t| t.is_dir()) || (e.file_type().is_ok_and(|t| t.is_symlink()) && e.path().is_dir());
            out.push(FileEntry { path: join(dir, &name), name, is_dir, size: meta.filter(|m| m.is_file()).map(|m| m.len()) });
        }
        Ok(sort_entries(out))
    }

    fn read(&self, path: &str, limit: u64) -> Result<FileRead, FileError> {
        let meta = std::fs::metadata(path).map_err(|e| io_err(&e))?;
        if meta.len() > limit {
            return Ok(FileRead::TooLarge(meta.len()));
        }
        let bytes = std::fs::read(path).map_err(|e| io_err(&e))?;
        Ok(classify(bytes, meta.len(), limit))
    }
}

pub struct SampleFileSource;

impl FileSource for SampleFileSource {
    fn is_sample(&self) -> bool {
        true
    }

    fn list(&self, dir: &str) -> Result<Vec<FileEntry>, FileError> {
        let names: &[(&str, bool)] = if dir.ends_with("/src") || dir.ends_with("/rail") {
            &[("rail", true), ("fold.rs", false), ("prefs.rs", false), ("tree_cache.rs", false)]
        } else {
            &[("apps", true), ("docs", true), ("src", true), (".gitignore", false), ("Cargo.toml", false), ("README.md", false)]
        };
        Ok(sort_entries(names.iter().map(|(n, d)| FileEntry { name: (*n).into(), path: join(dir, n), is_dir: *d, size: (!d).then_some(2048) }).collect()))
    }

    fn read(&self, _: &str, _: u64) -> Result<FileRead, FileError> {
        let mut lines = vec!["use std::collections::HashSet;".to_owned(), String::new(), "pub struct FoldState {".to_owned()];
        for i in 1..=240 {
            lines.push(if i % 12 == 0 {
                "    pub fn toggle(&mut self, id: &str) -> bool { self.fold_key(id) }".to_owned()
            } else {
                format!("    let line_{i} = fold_state.rows[{i}].clone();")
            });
        }
        lines.push("}".into());
        Ok(FileRead::Text(lines.join("\n")))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sorts_dirs_first_and_hides_git() {
        let e = |n: &str, d| FileEntry { name: n.into(), path: n.into(), is_dir: d, size: None };
        let v = sort_entries(vec![e("b.rs", false), e(".git", true), e("Src", true), e("a.rs", false), e("apps", true)]);
        assert_eq!(v.iter().map(|x| x.name.as_str()).collect::<Vec<_>>(), ["apps", "Src", "a.rs", "b.rs"]);
    }

    #[test]
    fn classifies_binary_and_large() {
        assert_eq!(classify(vec![b'a', 0, b'b'], 3, 10), FileRead::Binary(3));
        assert_eq!(classify(vec![], 11, 10), FileRead::TooLarge(11));
        assert_eq!(classify(b"hi".to_vec(), 2, 10), FileRead::Text("hi".into()));
    }

    #[test]
    fn local_source_lists_and_reads_this_crate() {
        let dir = env!("CARGO_MANIFEST_DIR");
        let list = LocalFileSource.list(dir).expect("list");
        assert!(list.iter().any(|e| e.name == "src" && e.is_dir));
        assert!(matches!(LocalFileSource.read(&join(dir, "Cargo.toml"), READ_LIMIT), Ok(FileRead::Text(t)) if t.contains("orrery-win")));
        assert_eq!(LocalFileSource.read(&join(dir, "nope.txt"), READ_LIMIT), Err(FileError::NotFound));
    }
}
