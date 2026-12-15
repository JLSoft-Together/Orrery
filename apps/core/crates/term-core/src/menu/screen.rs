use alacritty_terminal::grid::Dimensions;
use alacritty_terminal::index::Line;

use super::parse::TermCursor;
use crate::model::TermModel;
use crate::snapshot::row_text;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Screen {
    pub lines: Vec<String>,
    pub cursor: TermCursor,
    pub at_bottom: bool,
}

pub fn read_screen(model: &TermModel) -> Screen {
    let term = model.term();
    let grid = term.grid();
    let lines = (0..term.screen_lines() as i32)
        .map(|l| row_text(grid, Line(l)))
        .collect();
    let point = grid.cursor.point;
    Screen {
        lines,
        cursor: TermCursor {
            x: point.column.0 as i64,
            y: i64::from(point.line.0),
        },
        at_bottom: grid.display_offset() == 0,
    }
}
