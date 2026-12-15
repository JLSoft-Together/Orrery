use alacritty_terminal::grid::{Dimensions, Grid};
use alacritty_terminal::index::{Column, Line};
use alacritty_terminal::term::cell::{Cell, Flags};

use crate::model::TermModel;
use crate::rows::wraps;

fn row_from(grid: &Grid<Cell>, line: Line, from_x: usize) -> String {
    let row = &grid[line];
    let mut out = String::with_capacity(grid.columns());
    for col in from_x.min(grid.columns())..grid.columns() {
        let cell = &row[Column(col)];
        if cell.flags.intersects(Flags::WIDE_CHAR_SPACER | Flags::LEADING_WIDE_CHAR_SPACER) {
            continue;
        }
        out.push(if cell.c == '\t' || cell.c == '\0' { ' ' } else { cell.c });
        if let Some(extra) = cell.zerowidth() {
            out.extend(extra.iter());
        }
    }
    out.truncate(out.trim_end_matches(' ').len());
    out
}

pub fn range_text(model: &TermModel, from: i64, to: i64, from_x: u16) -> String {
    if from < 0 {
        return String::new();
    }
    let counted = model.counted();
    let grid = model.term().grid();
    let mut out = String::new();
    for y in from..to.max(from + 1) {
        let Some(line) = counted.line_of(y) else {
            continue;
        };
        let wrapped = line.0 > -(grid.history_size() as i32) && wraps(grid, line - 1);
        if y > from && !wrapped {
            out.push('\n');
        }
        out.push_str(&row_from(grid, line, if y == from { usize::from(from_x) } else { 0 }));
    }
    out
}
