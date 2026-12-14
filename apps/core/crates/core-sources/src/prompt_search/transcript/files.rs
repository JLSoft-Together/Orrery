use std::fs;
use std::path::{Path, PathBuf};

use super::{TsAgent, TS_FILES_MAX};
use crate::prompt_search::searcher::{is_session_id, list_transcripts, mtime_ms};

#[derive(Debug, Clone, PartialEq)]
pub struct TsFile {
    pub agent: TsAgent,
    pub file: PathBuf,
    pub mtime_ms: f64,
    pub session_id: Option<String>,
}

fn subdirs(dir: &Path) -> Vec<PathBuf> {
    let Ok(rd) = fs::read_dir(dir) else { return Vec::new() };
    rd.flatten().filter(|d| d.file_type().is_ok_and(|t| t.is_dir())).map(|d| d.path()).collect()
}

fn codex_id(name: &str) -> Option<String> {
    let stem = name.strip_prefix("rollout-")?.strip_suffix(".jsonl")?;
    let id = stem.get(stem.len().checked_sub(36)?..)?;
    is_session_id(id).then(|| id.to_owned())
}

pub fn list_codex(sessions: &Path) -> Vec<TsFile> {
    let mut out = Vec::new();
    for year in subdirs(sessions) {
        for month in subdirs(&year) {
            for day in subdirs(&month) {
                let Ok(rd) = fs::read_dir(&day) else { continue };
                for f in rd.flatten() {
                    if !f.file_type().is_ok_and(|t| t.is_file()) {
                        continue;
                    }
                    let name = f.file_name().to_string_lossy().into_owned();
                    if !name.starts_with("rollout-") || !name.ends_with(".jsonl") {
                        continue;
                    }
                    let Some(m) = f.metadata().ok().and_then(|m| mtime_ms(&m)) else { continue };
                    out.push(TsFile { agent: TsAgent::Codex, file: f.path(), mtime_ms: m, session_id: codex_id(&name) });
                }
            }
        }
    }
    out
}

pub fn list_files(claude_projects: &Path, codex_sessions: Option<&Path>) -> Vec<TsFile> {
    let mut out: Vec<TsFile> = list_transcripts(claude_projects, 0.0, None)
        .into_iter()
        .map(|c| TsFile { agent: TsAgent::Claude, file: c.file, mtime_ms: c.mtime_ms, session_id: Some(c.session_id) })
        .collect();
    if let Some(dir) = codex_sessions {
        out.extend(list_codex(dir));
    }
    out.sort_by(|a, b| b.mtime_ms.total_cmp(&a.mtime_ms));
    out.truncate(TS_FILES_MAX);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn codex_ids_come_from_the_file_name_tail() {
        assert_eq!(codex_id("rollout-2026-10-11T10-00-00-0199a1b2-c3d4-7e5f-8a9b-0c1d2e3f4a5b.jsonl").as_deref(), Some("0199a1b2-c3d4-7e5f-8a9b-0c1d2e3f4a5b"));
        assert_eq!(codex_id("rollout-x.jsonl"), None);
        assert_eq!(codex_id("rollout-2026-10-11T10-00-00-0199a1b2-c3d4-7e5f-8a9b-0c1d2e3f4a5b.jsonl.zst"), None);
    }
}
