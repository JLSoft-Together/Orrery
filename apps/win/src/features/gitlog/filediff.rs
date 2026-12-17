use crate::ui::kit::widest_line;
use crate::ui::syntax::{Lang, LineState, line_states};
use crate::vm::diff::{DiffRow, DiffRowKind, diff_counts, parse_diff};
use crate::vm::git_log::LogDiff;
use std::sync::Arc;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct FileDiff {
    pub path: Option<String>,
    pub loading: bool,
    pub error: Option<String>,
    pub binary: bool,
    pub too_large: bool,
    pub rows: Arc<Vec<DiffRow>>,
    pub states: Arc<Vec<LineState>>,
    pub hunks: Vec<usize>,
    pub widest: usize,
    pub added: usize,
    pub removed: usize,
}

impl FileDiff {
    pub fn loading(path: &str) -> FileDiff {
        FileDiff { path: Some(path.to_owned()), loading: true, ..FileDiff::default() }
    }

    pub fn failed(path: &str, error: String) -> FileDiff {
        FileDiff { path: Some(path.to_owned()), error: Some(error), ..FileDiff::default() }
    }

    pub fn build(path: &str, d: LogDiff) -> FileDiff {
        let mut out = FileDiff { path: Some(path.to_owned()), binary: d.binary, too_large: d.too_large, ..FileDiff::default() };
        if d.binary || d.too_large {
            return out;
        }
        let rows = parse_diff(&d.text);
        out.hunks = rows.iter().enumerate().filter(|(_, r)| r.kind == DiffRowKind::Hunk).map(|(i, _)| i).collect();
        out.states = Arc::new(Lang::detect(path).map(|l| line_states(l, rows.iter().map(|r| r.text.as_str()))).unwrap_or_default());
        (out.added, out.removed) = diff_counts(&rows);
        let texts: Vec<&str> = rows.iter().map(|r| r.text.as_str()).collect();
        out.widest = widest_line(&texts);
        out.rows = Arc::new(rows);
        out
    }

    pub fn is_empty(&self) -> bool {
        self.rows.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEXT: &str = "diff --git a/x.rs b/x.rs\n--- a/x.rs\n+++ b/x.rs\n@@ -1,2 +1,3 @@\n keep\n-old\n+new\n+more\n@@ -10,1 +11,1 @@\n-a\n+b\n";

    #[test]
    fn rows_hunks_and_counts_come_from_the_unified_text() {
        let d = FileDiff::build("x.rs", LogDiff { text: TEXT.into(), ..LogDiff::default() });
        assert_eq!(d.hunks, [3, 8]);
        assert_eq!((d.added, d.removed), (3, 2));
        assert_eq!(d.states.len(), d.rows.len());
        assert!(!d.is_empty() && !d.loading);
        assert!(d.widest < d.rows.len());
    }

    #[test]
    fn binary_and_oversized_diffs_carry_no_rows() {
        let b = FileDiff::build("a.png", LogDiff { binary: true, text: TEXT.into(), ..LogDiff::default() });
        assert!(b.binary && b.is_empty());
        let big = FileDiff::build("a.rs", LogDiff { too_large: true, ..LogDiff::default() });
        assert!(big.too_large && big.is_empty());
    }

    #[test]
    fn unknown_languages_have_no_line_states() {
        let d = FileDiff::build("notes.zzz", LogDiff { text: TEXT.into(), ..LogDiff::default() });
        assert!(d.states.is_empty());
        assert_eq!(d.hunks.len(), 2);
    }

    #[test]
    fn loading_and_failed_markers_keep_the_path() {
        assert!(FileDiff::loading("a").loading);
        assert_eq!(FileDiff::failed("a", "denied".into()).error.as_deref(), Some("denied"));
    }
}
