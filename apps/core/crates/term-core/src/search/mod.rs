mod job;
mod multi;
mod query;

use crate::model::TermModel;
use crate::rows::{tail_rows, RawRow};

pub use job::SearchJob;
pub use multi::{MultiSearch, PaneSource, Priority, RunResult};
pub use query::{compile_query, Compiled, SearchOptions};

pub const MAX_RESULTS: usize = 500;
pub const MAX_ROWS: usize = 5000;
pub const DEBOUNCE_MS: u64 = 200;
pub const CONTEXT_LINES: usize = 1;
pub const MAX_HIGHLIGHTS: usize = 1000;
pub(crate) const SHOWN_CHARS: usize = 200;
pub(crate) const LEAD_CHARS: usize = 60;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TermRow {
    pub text: String,
    pub wrapped: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TermDump {
    pub rows: Vec<TermRow>,
    pub first_row: i64,
    pub cols: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LogicalLine {
    pub text: String,
    pub row: i64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Range {
    pub start: usize,
    pub len: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Hit {
    pub row: i64,
    pub col: usize,
    pub len: usize,
    pub before: Vec<String>,
    pub after: Vec<String>,
    pub text: String,
    pub ranges: Vec<Range>,
    pub count: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PaneStatus {
    Ok,
    Unloaded,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PaneResult {
    pub key: String,
    pub status: PaneStatus,
    pub hits: Vec<Hit>,
    pub count: usize,
    pub more: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LinesOutcome {
    pub hits: Vec<Hit>,
    pub count: usize,
    pub more: bool,
}

pub fn join_rows(dump: &TermDump) -> Vec<LogicalLine> {
    let mut out: Vec<LogicalLine> = Vec::new();
    for (i, r) in dump.rows.iter().enumerate() {
        match out.last_mut() {
            Some(last) if r.wrapped => last.text.push_str(&r.text),
            _ => out.push(LogicalLine { text: r.text.clone(), row: dump.first_row + i as i64 }),
        }
    }
    out
}

pub fn search_lines(lines: &[LogicalLine], re: &regex::Regex, cols: usize, limit: usize, context: usize) -> LinesOutcome {
    let mut job = SearchJob::new(lines.to_vec(), re.clone(), cols, limit, context);
    job.run_all()
}

pub(crate) fn unloaded(key: &str) -> PaneResult {
    PaneResult { key: key.to_string(), status: PaneStatus::Unloaded, hits: Vec::new(), count: 0, more: false }
}

pub(crate) fn prepare(dump: TermDump) -> Option<TermDump> {
    if !dump.rows.iter().any(|r| !r.text.trim().is_empty()) {
        return None;
    }
    if dump.rows.len() <= MAX_ROWS {
        return Some(dump);
    }
    let drop = dump.rows.len() - MAX_ROWS;
    let TermDump { mut rows, first_row, cols } = dump;
    rows.drain(..drop);
    Some(TermDump { rows, first_row: first_row + drop as i64, cols })
}

pub fn search_dump(key: &str, dump: Option<TermDump>, re: &regex::Regex, limit: usize) -> PaneResult {
    let Some(dump) = dump.and_then(prepare) else {
        return unloaded(key);
    };
    let o = search_lines(&join_rows(&dump), re, dump.cols, limit, CONTEXT_LINES);
    PaneResult { key: key.to_string(), status: PaneStatus::Ok, hits: o.hits, count: o.count, more: o.more }
}

pub fn dump_model(model: &TermModel, max_rows: usize) -> TermDump {
    let rows: Vec<RawRow> = tail_rows(model, max_rows);
    let first_row = rows.first().map_or(0, |r| r.abs);
    TermDump {
        rows: rows.into_iter().map(|r| TermRow { text: r.text, wrapped: r.wrapped }).collect(),
        first_row,
        cols: usize::from(model.cols()),
    }
}
