use super::comments::{COMMENTS_MAX, DiffComment};
use parking_lot::Mutex;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::{Path, PathBuf};

pub const NOTES_DIR: &str = "diff-notes-v1";

pub trait NoteStore: Send + Sync {
    fn load(&self, repo: &str) -> Vec<DiffComment>;
    fn save(&self, repo: &str, notes: &[DiffComment]);
}

#[derive(Serialize, Deserialize)]
struct NoteFile {
    repo: String,
    notes: Vec<DiffComment>,
}

pub fn repo_key(repo: &str) -> String {
    let norm = repo.trim_end_matches(['/', '\\']);
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in norm.bytes() {
        h ^= u64::from(b);
        h = h.wrapping_mul(0x0100_0000_01b3);
    }
    format!("{h:016x}")
}

pub fn capped(notes: &[DiffComment]) -> &[DiffComment] {
    &notes[notes.len().saturating_sub(COMMENTS_MAX)..]
}

pub struct FileNoteStore {
    dir: PathBuf,
}

impl FileNoteStore {
    pub fn new(base: &Path) -> FileNoteStore {
        FileNoteStore { dir: base.join(NOTES_DIR) }
    }

    fn path(&self, repo: &str) -> PathBuf {
        self.dir.join(format!("{}.json", repo_key(repo)))
    }

    fn write(&self, repo: &str, notes: &[DiffComment]) -> std::io::Result<()> {
        let path = self.path(repo);
        if notes.is_empty() {
            return match std::fs::remove_file(&path) {
                Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(e),
                _ => Ok(()),
            };
        }
        std::fs::create_dir_all(&self.dir)?;
        let file = NoteFile { repo: repo.to_owned(), notes: capped(notes).to_vec() };
        let tmp = path.with_extension("json.tmp");
        std::fs::write(&tmp, serde_json::to_vec(&file).map_err(std::io::Error::other)?)?;
        std::fs::rename(tmp, path)
    }
}

impl NoteStore for FileNoteStore {
    fn load(&self, repo: &str) -> Vec<DiffComment> {
        let Ok(text) = std::fs::read_to_string(self.path(repo)) else { return Vec::new() };
        match serde_json::from_str::<NoteFile>(&text) {
            Ok(f) if f.repo.trim_end_matches(['/', '\\']) == repo.trim_end_matches(['/', '\\']) => capped(&f.notes).to_vec(),
            _ => Vec::new(),
        }
    }

    fn save(&self, repo: &str, notes: &[DiffComment]) {
        if let Err(e) = self.write(repo, notes) {
            eprintln!("orrery-win: diff notes not saved: {e}");
        }
    }
}

#[derive(Default)]
pub struct MemoryNoteStore {
    map: Mutex<HashMap<String, Vec<DiffComment>>>,
}

impl NoteStore for MemoryNoteStore {
    fn load(&self, repo: &str) -> Vec<DiffComment> {
        self.map.lock().get(repo).cloned().unwrap_or_default()
    }

    fn save(&self, repo: &str, notes: &[DiffComment]) {
        self.map.lock().insert(repo.to_owned(), capped(notes).to_vec());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn note(id: u64) -> DiffComment {
        DiffComment { id, path: "a.rs".into(), start_line: Some(1), end_line: Some(1), snippet: vec!["x".into()], text: format!("n{id}"), side: None, stale: true }
    }

    #[test]
    fn notes_saved_before_sides_existed_still_load() {
        let old = r#"{"repo":"/r","notes":[{"id":1,"path":"a.rs","start_line":2,"end_line":null,"snippet":["x"],"text":"t"}]}"#;
        let file: NoteFile = serde_json::from_str(old).expect("old file");
        assert_eq!((file.notes[0].id, file.notes[0].side), (1, None));
    }

    #[test]
    fn file_store_round_trips_per_repo_and_caps() {
        let base = std::env::temp_dir().join(format!("orrery-win-notes-{}", std::process::id()));
        let s = FileNoteStore::new(&base);
        let many: Vec<_> = (0..(COMMENTS_MAX as u64 + 5)).map(note).collect();
        s.save("/r/app", &many);
        let back = s.load("/r/app/");
        assert_eq!(back.len(), COMMENTS_MAX);
        assert_eq!(back[0].id, 5);
        assert!(!back[0].stale);
        assert!(s.load("/r/other").is_empty());
        s.save("/r/app", &[]);
        assert!(s.load("/r/app").is_empty());
        std::fs::create_dir_all(base.join(NOTES_DIR)).expect("dir");
        std::fs::write(base.join(NOTES_DIR).join(format!("{}.json", repo_key("/r/x"))), "{bad").expect("write");
        assert!(s.load("/r/x").is_empty());
        let _ = std::fs::remove_dir_all(&base);
        assert_ne!(repo_key("/a"), repo_key("/b"));
        assert_eq!(repo_key("/a/"), repo_key("/a"));
    }
}
