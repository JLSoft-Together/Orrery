use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use alacritty_terminal::grid::Dimensions;
use alacritty_terminal::index::Column;
use alacritty_terminal::term::cell::{Cell, Flags};

use super::wrap::{breaks_inside_url, is_decor, max_url_rows, RowInfo, Rows};
use crate::model::TermModel;
use crate::snapshot::row_text;

pub(crate) fn is_spacer(cell: &Cell) -> bool {
    cell.flags.intersects(Flags::WIDE_CHAR_SPACER | Flags::LEADING_WIDE_CHAR_SPACER)
}

pub(crate) fn cell_char(cell: &Cell) -> char {
    if cell.c == '\t' || cell.c == '\0' {
        ' '
    } else {
        cell.c
    }
}

pub(crate) fn width_of(cell: &Cell) -> i64 {
    if cell.flags.contains(Flags::WIDE_CHAR) {
        2
    } else {
        1
    }
}

pub struct GridView<'a> {
    model: &'a TermModel,
    cache: RefCell<HashMap<i64, Option<Rc<RowInfo>>>>,
}

impl<'a> GridView<'a> {
    pub fn new(model: &'a TermModel) -> Self {
        GridView { model, cache: RefCell::new(HashMap::new()) }
    }

    pub fn model(&self) -> &TermModel {
        self.model
    }

    pub fn cols(&self) -> i64 {
        i64::from(self.model.cols())
    }

    pub fn exists(&self, abs: i64) -> bool {
        self.model.counted().line_of(abs).is_some()
    }

    pub fn wrapped(&self, abs: i64) -> bool {
        let counted = self.model.counted();
        let Some(prev) = counted.line_of(abs - 1) else {
            return false;
        };
        if counted.line_of(abs).is_none() {
            return false;
        }
        let grid = counted.term().grid();
        let last = grid.columns() - 1;
        grid[prev][Column(last)].flags.contains(Flags::WRAPLINE)
    }

    pub fn info(&self, abs: i64) -> Option<Rc<RowInfo>> {
        if let Some(hit) = self.cache.borrow().get(&abs) {
            return hit.clone();
        }
        let built = self.build(abs).map(Rc::new);
        self.cache.borrow_mut().insert(abs, built.clone());
        built
    }

    fn build(&self, abs: i64) -> Option<RowInfo> {
        let line = self.model.counted().line_of(abs)?;
        let grid = self.model.counted().term().grid();
        let row = &grid[line];
        let mut end = 0;
        for col in (0..grid.columns()).rev() {
            let cell = &row[Column(col)];
            if is_spacer(cell) || is_decor(cell_char(cell)) {
                continue;
            }
            end = col as i64 + width_of(cell);
            break;
        }
        Some(RowInfo { text: row_text(grid, line), end, wrapped: self.wrapped(abs) })
    }

    pub fn rows(&self) -> impl Fn(i64) -> Option<Rc<RowInfo>> + '_ {
        move |y| self.info(y)
    }

    pub fn breaks_inside_url(&self, abs: i64) -> bool {
        let rows = self.rows();
        let rows: Rows = &rows;
        breaks_inside_url(rows, abs, self.cols())
    }

    pub fn joins_above(&self, abs: i64) -> bool {
        self.wrapped(abs) || self.breaks_inside_url(abs - 1)
    }

    pub fn logical_span(&self, abs: i64) -> (i64, i64) {
        let max = max_url_rows() as i64;
        let mut first = abs;
        while self.exists(first - 1) && abs - first < max && self.joins_above(first) {
            first -= 1;
        }
        let mut last = abs;
        while last - abs < max && self.exists(last + 1) && self.joins_above(last + 1) {
            last += 1;
        }
        (first, last)
    }
}
