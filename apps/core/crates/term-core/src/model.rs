use alacritty_terminal::grid::Dimensions;
use alacritty_terminal::index::Line;
use alacritty_terminal::term::{Term, TermMode};
use alacritty_terminal::vte::ansi::Processor;
use term_proto::osc::Mark;

use crate::dump;
use crate::line_counted::{LineCounted, Size};
use crate::listener::{Listener, ModelEvent, Platform};
use crate::prescan::PreScan;
use crate::snapshot;
use crate::utf8::incomplete_tail;

pub const DEFAULT_SCROLLBACK: usize = 3000;

#[derive(Debug, Clone, Copy)]
pub struct ModelConfig {
    pub cols: u16,
    pub rows: u16,
    pub scrollback: usize,
    pub platform: Platform,
}

impl ModelConfig {
    pub fn new(cols: u16, rows: u16) -> Self {
        ModelConfig { cols, rows, scrollback: DEFAULT_SCROLLBACK, platform: Platform::host() }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MarkAt {
    pub mark: Mark,
    pub line: i64,
    pub col: u16,
    pub alt: bool,
}

pub struct TermModel {
    counted: LineCounted<Listener>,
    processor: Processor,
    prescan: PreScan,
    listener: Listener,
    carry: Vec<u8>,
}

fn size(cols: u16, rows: u16) -> Size {
    Size { cols: usize::from(cols.max(1)), rows: usize::from(rows.max(1)) }
}

impl TermModel {
    pub fn new(cfg: ModelConfig) -> Self {
        let listener = Listener::new(cfg.platform);
        TermModel {
            counted: LineCounted::new(size(cfg.cols, cfg.rows), cfg.scrollback, listener.clone()),
            processor: Processor::new(),
            prescan: PreScan::default(),
            listener,
            carry: Vec::with_capacity(3),
        }
    }

    pub fn feed(&mut self, data: &[u8]) -> Vec<MarkAt> {
        if self.carry.is_empty() {
            let keep = incomplete_tail(data);
            let (body, tail) = data.split_at(data.len() - keep);
            self.carry.extend_from_slice(tail);
            return self.feed_whole(body);
        }
        let mut joined = std::mem::take(&mut self.carry);
        joined.extend_from_slice(data);
        let keep = incomplete_tail(&joined);
        let (body, tail) = joined.split_at(joined.len() - keep);
        self.carry.extend_from_slice(tail);
        self.feed_whole(body)
    }

    fn feed_whole(&mut self, data: &[u8]) -> Vec<MarkAt> {
        let cuts = self.prescan.scan(data);
        if cuts.is_empty() {
            self.processor.advance(&mut self.counted, data);
            return Vec::new();
        }
        let mut out = Vec::with_capacity(cuts.len());
        let mut pos = 0;
        for (end, mark) in cuts {
            self.processor.advance(&mut self.counted, &data[pos..end]);
            pos = end;
            if !matches!(mark, Mark::Clipboard { .. }) {
                out.push(self.mark_at(mark));
            }
        }
        self.processor.advance(&mut self.counted, &data[pos..]);
        out
    }

    fn mark_at(&self, mark: Mark) -> MarkAt {
        let cursor = self.counted.term().grid().cursor.point;
        MarkAt { mark, line: self.counted.abs_of(cursor.line), col: cursor.column.0 as u16, alt: self.is_alt_screen() }
    }

    pub fn resize(&mut self, cols: u16, rows: u16) {
        self.counted.resize(size(cols, rows));
    }

    pub fn take_events(&self) -> Vec<ModelEvent> {
        self.listener.drain()
    }

    pub fn counted(&self) -> &LineCounted<Listener> {
        &self.counted
    }

    pub fn term(&self) -> &Term<Listener> {
        self.counted.term()
    }

    pub fn term_mut(&mut self) -> &mut Term<Listener> {
        self.counted.term_mut()
    }

    pub fn cols(&self) -> u16 {
        self.counted.term().columns() as u16
    }

    pub fn rows(&self) -> u16 {
        self.counted.term().screen_lines() as u16
    }

    pub fn total_scrolled(&self) -> u64 {
        self.counted.total_scrolled()
    }

    pub fn oldest_abs(&self) -> i64 {
        self.counted.oldest_abs()
    }

    pub fn is_alt_screen(&self) -> bool {
        self.counted.term().mode().contains(TermMode::ALT_SCREEN)
    }

    pub fn is_lost(&self, abs: i64) -> bool {
        self.counted.is_lost(abs)
    }

    pub fn line_text(&self, abs: i64) -> Option<String> {
        let line: Line = self.counted.line_of(abs)?;
        Some(snapshot::row_text(self.counted.term().grid(), line))
    }

    pub fn snapshot_text(&self, rows: usize) -> String {
        snapshot::snapshot_text(self.counted.term(), rows)
    }

    pub fn screen_text(&self) -> String {
        snapshot::screen_text(self.counted.term())
    }

    pub fn grid_json(&self) -> serde_json::Value {
        dump::grid_json(self.counted.term())
    }
}
