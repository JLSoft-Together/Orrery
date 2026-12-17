use super::git::GitError;
use super::git_flow::ConflictFile;

pub fn head_unpushed(_: &str) -> bool {
    false
}

pub fn merge_state(_: &str) -> Result<Option<String>, GitError> {
    Ok(None)
}

pub fn can_abort(_: &str) -> bool {
    false
}

pub fn abort(_: &str, _: &str) -> Result<(), GitError> {
    Err(GitError::Unavailable)
}

pub fn stash(_: &str, _: &str, _: bool) -> Result<(), GitError> {
    Err(GitError::Unavailable)
}

pub fn trash(_: &str) -> Result<(), GitError> {
    Err(GitError::Unavailable)
}

pub fn read_text(_: &str) -> Result<ConflictFile, GitError> {
    Err(GitError::Unavailable)
}

pub fn write_text(_: &str, _: &str, _: &ConflictFile, _: &str, _: &std::path::Path) -> Result<ConflictFile, GitError> {
    Err(GitError::Unavailable)
}
