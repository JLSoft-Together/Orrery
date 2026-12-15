use alacritty_terminal::grid::Dimensions;
use alacritty_terminal::index::Column;

use super::grid::{cell_char, is_spacer, GridView};
use super::wrap::is_decor;

pub struct LogicalLine {
    pub text: Vec<char>,
    pub cells: Vec<(i64, u16)>,
}

pub fn logical_line(view: &GridView, abs: i64) -> LogicalLine {
    let (first, last) = view.logical_span(abs);
    let counted = view.model().counted();
    let grid = counted.term().grid();
    let mut text = Vec::new();
    let mut cells = Vec::new();
    for y in first..=last {
        let Some(line) = counted.line_of(y) else {
            break;
        };
        let row = &grid[line];
        let cols = grid.columns();
        let hard_above = y > first && !view.wrapped(y);
        let hard_below = y < last && !view.wrapped(y + 1);
        let mut from = 0;
        let mut to = cols;
        if hard_above {
            while from < to && is_decor(cell_char(&row[Column(from)])) {
                from += 1;
            }
        }
        if hard_below {
            while to > from && is_decor(cell_char(&row[Column(to - 1)])) {
                to -= 1;
            }
        }
        for x in from..to {
            let cell = &row[Column(x)];
            if is_spacer(cell) {
                continue;
            }
            text.push(cell_char(cell));
            cells.push((y, x as u16));
            if let Some(extra) = cell.zerowidth() {
                for &z in extra {
                    text.push(z);
                    cells.push((y, x as u16));
                }
            }
        }
    }
    LogicalLine { text, cells }
}
