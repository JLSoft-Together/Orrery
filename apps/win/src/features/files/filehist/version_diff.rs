use crate::ui::kit::widest_line;
use crate::ui::syntax::{Lang, LineState, line_states};
use crate::vm::diff::{DiffRow, diff_counts, parse_diff};

#[derive(Debug, PartialEq)]
pub struct VersionDiff {
    pub rows: Vec<DiffRow>,
    pub states: Vec<LineState>,
    pub widest: usize,
    pub added: usize,
    pub removed: usize,
}

impl VersionDiff {
    pub fn build(path: &str, unified: &str) -> VersionDiff {
        let rows = parse_diff(unified);
        let states = Lang::detect(path).map(|l| line_states(l, rows.iter().map(|r| r.text.as_str()))).unwrap_or_default();
        let (added, removed) = diff_counts(&rows);
        let widest = widest_line(&rows.iter().map(|r| r.text.as_str()).collect::<Vec<_>>());
        VersionDiff { rows, states, widest, added, removed }
    }
}
