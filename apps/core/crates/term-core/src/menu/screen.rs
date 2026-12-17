use alacritty_terminal::grid::{Dimensions, Grid};
use alacritty_terminal::index::{Column, Line};
use alacritty_terminal::term::cell::{Cell, Flags};

use super::parse::TermCursor;
use crate::model::TermModel;
use crate::snapshot::row_text;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Screen {
    pub lines: Vec<String>,
    pub solid: Vec<String>,
    pub cursor: TermCursor,
    pub at_bottom: bool,
}

impl Screen {
    pub fn plain(lines: Vec<String>, cursor: TermCursor, at_bottom: bool) -> Screen {
        Screen {
            solid: lines.clone(),
            lines,
            cursor,
            at_bottom,
        }
    }
}

fn solid_row(grid: &Grid<Cell>, line: Line) -> String {
    let row = &grid[line];
    let cols = grid.columns();
    let faint = |col: usize| col < cols && row[Column(col)].flags.contains(Flags::DIM);
    let mut out = String::with_capacity(cols);
    for col in 0..cols {
        let cell = &row[Column(col)];
        if cell
            .flags
            .intersects(Flags::WIDE_CHAR_SPACER | Flags::LEADING_WIDE_CHAR_SPACER)
        {
            continue;
        }
        let caret_on_placeholder = cell.flags.contains(Flags::INVERSE) && faint(col + 1);
        let hidden = faint(col) || caret_on_placeholder;
        let extra = cell.zerowidth().unwrap_or_default();
        for c in std::iter::once(&cell.c).chain(extra) {
            out.push(if hidden || *c == '\t' { ' ' } else { *c });
        }
    }
    out
}

pub fn read_screen(model: &TermModel) -> Screen {
    let term = model.term();
    let grid = term.grid();
    let lines = (0..term.screen_lines() as i32)
        .map(|l| row_text(grid, Line(l)))
        .collect();
    let solid = (0..term.screen_lines() as i32)
        .map(|l| solid_row(grid, Line(l)))
        .collect();
    let point = grid.cursor.point;
    Screen {
        lines,
        solid,
        cursor: TermCursor {
            x: point.column.0 as i64,
            y: i64::from(point.line.0),
        },
        at_bottom: grid.display_offset() == 0,
    }
}
