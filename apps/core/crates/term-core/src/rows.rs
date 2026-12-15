use alacritty_terminal::grid::{Dimensions, Grid};
use alacritty_terminal::index::{Column, Line};
use alacritty_terminal::term::cell::{Cell, Flags};

use crate::model::TermModel;
use crate::snapshot::row_text;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RawRow {
    pub text: String,
    pub wrapped: bool,
    pub abs: i64,
}

pub(crate) fn wraps(grid: &Grid<Cell>, line: Line) -> bool {
    let last = grid.columns().saturating_sub(1);
    grid[line][Column(last)].flags.contains(Flags::WRAPLINE)
}

fn raw_text(grid: &Grid<Cell>, line: Line, trim: bool) -> String {
    if trim {
        return row_text(grid, line);
    }
    let row = &grid[line];
    let mut out = String::with_capacity(grid.columns());
    for col in 0..grid.columns() {
        let cell = &row[Column(col)];
        if cell.flags.intersects(Flags::WIDE_CHAR_SPACER | Flags::LEADING_WIDE_CHAR_SPACER) {
            continue;
        }
        out.push(if cell.c == '\t' { ' ' } else { cell.c });
        if let Some(extra) = cell.zerowidth() {
            out.extend(extra.iter());
        }
    }
    out
}

pub fn tail_rows(model: &TermModel, max_rows: usize) -> Vec<RawRow> {
    let term = model.term();
    let grid = term.grid();
    let top = -(grid.history_size() as i32);
    let mut end = term.screen_lines() as i32 - 1;
    while end >= top && row_text(grid, Line(end)).trim().is_empty() {
        end -= 1;
    }
    if end < top || max_rows == 0 {
        return Vec::new();
    }
    let start = (end - max_rows as i32 + 1).max(top);
    let mut prev_wraps = start > top && wraps(grid, Line(start - 1));
    let mut out = Vec::with_capacity((end - start + 1) as usize);
    for l in start..=end {
        let line = Line(l);
        let this_wraps = wraps(grid, line);
        out.push(RawRow { text: raw_text(grid, line, !this_wraps), wrapped: prev_wraps, abs: model.counted().abs_of(line) });
        prev_wraps = this_wraps;
    }
    out
}

pub fn logical_lines(rows: &[RawRow], max: usize) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for r in rows {
        match out.last_mut() {
            Some(last) if r.wrapped => last.push_str(&r.text),
            _ => out.push(r.text.clone()),
        }
    }
    if out.len() > max {
        out.drain(..out.len() - max);
    }
    out
}
