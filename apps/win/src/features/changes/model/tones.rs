use super::*;

pub fn is_code(kind: DiffRowKind) -> bool {
    matches!(kind, DiffRowKind::Added | DiffRowKind::Removed | DiffRowKind::Context)
}

pub fn line_tone(kind: DiffRowKind) -> LineTone {
    match kind {
        DiffRowKind::Added => LineTone::Added,
        DiffRowKind::Removed => LineTone::Removed,
        DiffRowKind::Hunk => LineTone::Hunk,
        DiffRowKind::Meta | DiffRowKind::Note => LineTone::Meta,
        DiffRowKind::Context => LineTone::Plain,
    }
}

pub fn kind_tone(kind: GitChangeKind) -> Tone {
    match kind {
        GitChangeKind::Added | GitChangeKind::Untracked => Tone::Status(Status::Done),
        GitChangeKind::Deleted | GitChangeKind::Conflicted => Tone::Status(Status::Error),
        GitChangeKind::Renamed | GitChangeKind::TypeChanged => Tone::Accent,
        GitChangeKind::Modified => Tone::Status(Status::Waiting),
    }
}

pub fn error_key(e: &GitError) -> &'static str {
    match e {
        GitError::Unavailable => "changes.err.unavailable",
        GitError::NotRepository => "changes.err.notRepo",
        GitError::TimedOut => "changes.err.timeout",
        GitError::Failed(_) | GitError::Rejected(_) => "changes.err.failed",
        GitError::InvalidName => "changes.err.invalid",
        GitError::Blocked(key) => *key,
        GitError::Stash(_) => "changes.err.failed",
    }
}
