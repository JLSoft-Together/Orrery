use super::git::GitError;
use super::git_flow::{ConflictFile, MISSING, MOVED, NO_BACKUP, NOT_FILE, NOT_TEXT, NO_MERGE, TOO_LARGE, WRITE_BUSY};
use super::git_write::first_lines;
use host_core::git_ops::{self, TextFile};
use serde_json::Value;
use std::path::Path;

pub fn head_unpushed(top: &str) -> bool {
    git_ops::head_unpushed(top)
}

pub fn merge_state(top: &str) -> Result<Option<String>, GitError> {
    git_ops::merge_state(top).map(|k| k.map(str::to_owned)).map_err(|_| GitError::Failed(-1))
}

pub fn can_abort(kind: &str) -> bool {
    git_ops::can_abort(kind)
}

fn detail(v: &Value) -> Option<GitError> {
    v["detail"].as_str().map(first_lines).filter(|d| !d.is_empty()).map(GitError::Rejected)
}

pub fn abort(top: &str, kind: &str) -> Result<(), GitError> {
    let res = git_ops::abort(top, kind);
    if res["ok"] == true {
        return Ok(());
    }
    Err(match res["error"].as_str() {
        Some("none") => GitError::Blocked(NO_MERGE),
        Some("cancelled") => GitError::Blocked(MOVED),
        _ => detail(&res).unwrap_or(GitError::Failed(-1)),
    })
}

pub fn stash(top: &str, name: &str, untracked: bool) -> Result<(), GitError> {
    let res = git_ops::stash_push(top, name, untracked);
    if res["ok"] == true {
        return Ok(());
    }
    Err(detail(&res).unwrap_or_else(|| GitError::Stash(res["error"].as_str().unwrap_or("failed").to_owned())))
}

pub fn trash(path: &str) -> Result<(), GitError> {
    git_ops::trash(path).map_err(GitError::Rejected)
}

fn io_error(code: &str) -> GitError {
    match code {
        "conflict" => GitError::Blocked(MOVED),
        "missing" => GitError::Blocked(MISSING),
        "not-file" | "denied" => GitError::Blocked(NOT_FILE),
        "too-large" => GitError::Blocked(TOO_LARGE),
        "binary" | "encoding" => GitError::Blocked(NOT_TEXT),
        "busy" => GitError::Blocked(WRITE_BUSY),
        "no-backup" => GitError::Blocked(NO_BACKUP),
        other => GitError::Rejected(other.to_owned()),
    }
}

fn from_host(f: TextFile) -> ConflictFile {
    ConflictFile { text: f.text, bom: f.bom, mtime_ms: f.mtime_ms }
}

pub fn read_text(path: &str) -> Result<ConflictFile, GitError> {
    git_ops::read_text(path).map(from_host).map_err(io_error)
}

pub fn write_text(top: &str, path: &str, seen: &ConflictFile, next: &str, data_dir: &Path) -> Result<ConflictFile, GitError> {
    let seen = TextFile { text: seen.text.clone(), bom: seen.bom, mtime_ms: seen.mtime_ms };
    git_ops::write_text(top, path, &seen, next, data_dir).map(from_host).map_err(|e| io_error(&e))
}
