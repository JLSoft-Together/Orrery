use super::git::{GitDiffSide, GitError};
use core_vm::diff::DiffWhitespace;
use core_vm::merge::{Conflicts, Pick, parse_conflicts, resolve_conflict};
use std::sync::Arc;
use std::sync::atomic::AtomicBool;

pub const MOVED: &str = "changes.block.moved";
pub const PUSHED: &str = "changes.block.pushed";
pub const NOTHING: &str = "changes.block.nothing";
pub const CANCELLED: &str = "changes.block.cancelled";
pub const CONFLICTS: &str = "changes.block.conflicts";
pub const MERGING: &str = "changes.block.merging";
pub const NO_MERGE: &str = "changes.block.noMerge";
pub const NO_ABORT: &str = "changes.block.noAbort";
pub const NOT_FILE: &str = "changes.block.notFile";
pub const NOT_TEXT: &str = "changes.block.notText";
pub const MISSING: &str = "changes.block.missing";
pub const TOO_LARGE: &str = "changes.block.tooLarge";
pub const MARKERS: &str = "changes.block.markers";
pub const MIXED_EOL: &str = "changes.block.mixedEol";
pub const WRITE_BUSY: &str = "changes.block.writeBusy";
pub const INTENT: &str = "changes.block.intent";
pub const LOSSY: &str = "changes.block.encoding";
pub const NO_BACKUP: &str = "changes.block.noBackup";
pub const STOPPED: &str = "changes.block.stopped";
pub const MARKER_SIZE: usize = 7;

pub type CancelFlag = Arc<AtomicBool>;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct IndexStamp {
    pub head: String,
    pub branch: String,
    pub index: u64,
    pub staged: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CommitReq {
    pub message: String,
    pub amend: bool,
    pub seen: IndexStamp,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HeadInfo {
    pub hash: String,
    pub label: String,
    pub message: String,
}

#[derive(Clone, Debug, PartialEq)]
pub struct HunkSeen {
    pub side: GitDiffSide,
    pub ws: DiffWhitespace,
    pub diff: Arc<str>,
}

pub fn is_lossy(diff: &str) -> bool {
    diff.contains(char::REPLACEMENT_CHARACTER)
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TreeGuard {
    pub stamp: IndexStamp,
    pub files: u64,
    pub count: usize,
    pub merge: Option<String>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ConflictFile {
    pub text: String,
    pub bom: bool,
    pub mtime_ms: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ConflictDoc {
    pub file: ConflictFile,
    pub parsed: Conflicts,
    pub markers: bool,
    pub mixed: bool,
}

impl ConflictDoc {
    pub fn new(file: ConflictFile) -> ConflictDoc {
        let parsed = parse_conflicts(&file.text);
        let (markers, mixed) = (has_markers(&file.text), !uniform_eol(&file.text));
        ConflictDoc { file, parsed, markers, mixed }
    }
}

pub fn uniform_eol(text: &str) -> bool {
    let crlf = text.matches("\r\n").count();
    text.matches('\r').count() == crlf && (crlf == 0 || text.matches('\n').count() == crlf)
}

pub fn has_markers(text: &str) -> bool {
    has_markers_of(text, MARKER_SIZE)
}

pub fn has_markers_of(text: &str, min: usize) -> bool {
    text.lines().any(|l| {
        ['<', '>'].iter().any(|m| {
            let rest = l.trim_start_matches(*m);
            l.len() - rest.len() >= min.max(1) && (rest.is_empty() || rest.starts_with(' '))
        })
    })
}

pub fn pick_block(text: &str, index: usize, pick: Pick) -> Result<String, GitError> {
    if !uniform_eol(text) {
        return Err(GitError::Blocked(MIXED_EOL));
    }
    let count = parse_conflicts(text).count;
    if index >= count {
        return Err(GitError::Blocked(MOVED));
    }
    let next = resolve_conflict(text, index, pick);
    if parse_conflicts(&next).count + 1 != count {
        return Err(GitError::Blocked(MARKERS));
    }
    Ok(next)
}

#[cfg(test)]
mod tests {
    use super::*;

    const TWO: &str = "a\n<<<<<<< HEAD\nmine\n=======\ntheirs\n>>>>>>> side\nb\n<<<<<<< HEAD\nm2\n||||||| base\nold\n=======\nt2\n>>>>>>> side\nc\n";

    #[test]
    fn picks_one_block_and_leaves_the_rest() {
        let next = pick_block(TWO, 0, Pick::Theirs).expect("pick");
        assert!(next.starts_with("a\ntheirs\nb\n<<<<<<< HEAD\nm2\n"));
        assert_eq!(parse_conflicts(&next).count, 1);
        let done = pick_block(&next, 0, Pick::Both).expect("both");
        assert_eq!(done, "a\ntheirs\nb\nm2\nt2\nc\n");
        assert!(!has_markers(&done));
        assert_eq!(pick_block(&done, 0, Pick::Ours), Err(GitError::Blocked(MOVED)));
    }

    #[test]
    fn crlf_stays_crlf_and_mixed_endings_are_refused() {
        let crlf = TWO.replace('\n', "\r\n");
        let next = pick_block(&crlf, 1, Pick::Ours).expect("pick");
        assert!(uniform_eol(&next) && next.contains("\r\nm2\r\nc\r\n"));
        let mixed = TWO.replacen('\n', "\r\n", 1);
        assert_eq!(pick_block(&mixed, 0, Pick::Ours), Err(GitError::Blocked(MIXED_EOL)));
        assert!(!uniform_eol("a\rb\n") && uniform_eol("a\nb") && uniform_eol("") && uniform_eol("a\r\nb"));
    }

    #[test]
    fn broken_markers_are_still_seen() {
        let doc = ConflictDoc::new(ConflictFile { text: "<<<<<<< HEAD\nmine\n".into(), bom: false, mtime_ms: 1.0 });
        assert_eq!(doc.parsed.count, 0);
        assert!(doc.markers && !doc.mixed);
        assert!(has_markers("<<<<<<<<< nine\n") && !has_markers("<<<<< five\n") && has_markers_of("<<<<< five\n", 5));
        assert!(!has_markers("======= \ntext >>>>>>> x\n<<<<<<<x\n"));
        assert!(has_markers("x\r\n>>>>>>> side\r\n"));
    }
}
