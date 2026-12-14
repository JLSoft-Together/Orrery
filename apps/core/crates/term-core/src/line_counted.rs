use alacritty_terminal::event::EventListener;
use alacritty_terminal::grid::Dimensions;
use alacritty_terminal::index::Line;
use alacritty_terminal::term::{Config, Term, TermMode};

pub const SLACK_LINES: usize = 2048;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Size {
    pub cols: usize,
    pub rows: usize,
}

impl Dimensions for Size {
    fn total_lines(&self) -> usize {
        self.rows
    }

    fn screen_lines(&self) -> usize {
        self.rows
    }

    fn columns(&self) -> usize {
        self.cols
    }
}

pub struct LineCounted<L: EventListener> {
    pub(crate) term: Term<L>,
    scrollback: usize,
    total_scrolled: u64,
    last_history: usize,
}

impl<L: EventListener> LineCounted<L> {
    pub fn new(size: Size, scrollback: usize, listener: L) -> Self {
        let config = Config { scrolling_history: scrollback + SLACK_LINES, ..Config::default() };
        LineCounted { term: Term::new(config, &size, listener), scrollback, total_scrolled: 0, last_history: 0 }
    }

    pub fn term(&self) -> &Term<L> {
        &self.term
    }

    pub fn term_mut(&mut self) -> &mut Term<L> {
        &mut self.term
    }

    pub fn scrollback(&self) -> usize {
        self.scrollback
    }

    pub fn total_scrolled(&self) -> u64 {
        self.total_scrolled
    }

    pub fn history_size(&self) -> usize {
        self.term.grid().history_size()
    }

    pub fn oldest_abs(&self) -> i64 {
        self.total_scrolled as i64 - self.history_size() as i64
    }

    pub fn abs_of(&self, line: Line) -> i64 {
        self.total_scrolled as i64 + i64::from(line.0)
    }

    pub fn line_of(&self, abs: i64) -> Option<Line> {
        let line = abs - self.total_scrolled as i64;
        let top = -(self.history_size() as i64);
        let bottom = self.term.screen_lines() as i64 - 1;
        (line >= top && line <= bottom).then_some(Line(line as i32))
    }

    pub fn is_lost(&self, abs: i64) -> bool {
        abs < self.oldest_abs()
    }

    pub fn resize(&mut self, size: Size) {
        self.term.resize(size);
        self.resync();
    }

    #[inline]
    pub(crate) fn settle(&mut self) {
        let h = self.term.grid().history_size();
        if h != self.last_history {
            self.settle_slow(h);
        }
    }

    #[cold]
    fn settle_slow(&mut self, h: usize) {
        if h > self.last_history {
            self.total_scrolled += (h - self.last_history) as u64;
        }
        self.last_history = h;
        self.trim();
    }

    pub(crate) fn resync(&mut self) {
        self.last_history = if self.term.mode().contains(TermMode::ALT_SCREEN) {
            0
        } else {
            self.term.grid().history_size()
        };
        self.trim();
    }

    fn trim(&mut self) {
        if self.last_history > self.scrollback {
            let grid = self.term.grid_mut();
            grid.update_history(self.scrollback);
            grid.update_history(self.scrollback + SLACK_LINES);
            self.last_history = self.scrollback;
        }
    }
}
