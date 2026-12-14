use alacritty_terminal::event::EventListener;
use alacritty_terminal::grid::{Dimensions, Grid};
use alacritty_terminal::index::{Column, Line};
use alacritty_terminal::term::cell::{Cell, Flags};
use alacritty_terminal::term::Term;

pub fn row_text(grid: &Grid<Cell>, line: Line) -> String {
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
    out.truncate(out.trim_end_matches(' ').len());
    out
}

pub fn screen_text<L: EventListener>(term: &Term<L>) -> String {
    let grid = term.grid();
    let mut lines: Vec<String> = (0..term.screen_lines() as i32).map(|l| row_text(grid, Line(l))).collect();
    while lines.last().is_some_and(|l| l.trim().is_empty()) {
        lines.pop();
    }
    lines.join("\n")
}

pub fn snapshot_text<L: EventListener>(term: &Term<L>, rows: usize) -> String {
    if rows == 0 {
        return String::new();
    }
    let grid = term.grid();
    let top = -(grid.history_size() as i32);
    let mut end = grid.cursor.point.line.0;
    while end >= top && row_text(grid, Line(end)).trim().is_empty() {
        end -= 1;
    }
    if end < top {
        return String::new();
    }
    let start = (end - rows as i32 + 1).max(top);
    (start..=end).map(|l| row_text(grid, Line(l))).collect::<Vec<_>>().join("\n")
}
