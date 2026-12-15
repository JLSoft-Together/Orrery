use std::time::Duration;

use regex::Regex;

use super::{Hit, LinesOutcome, LogicalLine, Range, LEAD_CHARS, SHOWN_CHARS};
use crate::slice::{Budget, CancelToken, Step};

fn clip(text: &str) -> String {
    text.chars().take(SHOWN_CHARS).collect()
}

fn matches_in(text: &str, re: &Regex) -> Vec<Range> {
    let ascii = text.is_ascii();
    let mut out = Vec::new();
    let (mut byte_pos, mut char_pos) = (0usize, 0usize);
    for m in re.find_iter(text) {
        if m.as_str().is_empty() {
            continue;
        }
        let (start, len) = if ascii {
            (m.start(), m.len())
        } else {
            char_pos += text[byte_pos..m.start()].chars().count();
            byte_pos = m.start();
            (char_pos, m.as_str().chars().count())
        };
        out.push(Range { start, len });
    }
    out
}

pub struct SearchJob {
    lines: Vec<LogicalLine>,
    re: Regex,
    width: usize,
    limit: usize,
    context: usize,
    next: usize,
    out: LinesOutcome,
}

impl SearchJob {
    pub fn new(lines: Vec<LogicalLine>, re: Regex, cols: usize, limit: usize, context: usize) -> Self {
        SearchJob { lines, re, width: cols.max(1), limit, context, next: 0, out: LinesOutcome::default() }
    }

    pub fn run_all(&mut self) -> LinesOutcome {
        loop {
            if let Step::Done(o) = self.step(Duration::from_secs(3600), &CancelToken::new()) {
                return o;
            }
        }
    }

    pub fn step(&mut self, budget: Duration, cancel: &CancelToken) -> Step<LinesOutcome> {
        self.run(&Budget::new(budget), cancel)
    }

    pub(crate) fn run(&mut self, clock: &Budget, cancel: &CancelToken) -> Step<LinesOutcome> {
        while self.next < self.lines.len() {
            if cancel.is_cancelled() {
                return Step::Cancelled;
            }
            let i = self.next;
            self.next += 1;
            if !self.scan_line(i) {
                return Step::Done(std::mem::take(&mut self.out));
            }
            if self.next < self.lines.len() && clock.expired() {
                return Step::Yielded;
            }
        }
        Step::Done(std::mem::take(&mut self.out))
    }

    fn scan_line(&mut self, i: usize) -> bool {
        let line = &self.lines[i];
        let found = matches_in(&line.text, &self.re);
        if found.is_empty() {
            return true;
        }
        if self.out.hits.len() >= self.limit {
            self.out.more = true;
            return false;
        }
        self.out.count += found.len();
        let first = found[0];
        let cut = first.start.saturating_sub(LEAD_CHARS);
        let shown: String = line.text.chars().skip(cut).take(SHOWN_CHARS).collect();
        let shown_len = shown.chars().count();
        let ranges = found
            .iter()
            .filter_map(|r| {
                let start = r.start.checked_sub(cut)?;
                (start < shown_len).then(|| Range { start, len: r.len.min(shown_len - start) })
            })
            .collect();
        let before = self.lines[i.saturating_sub(self.context)..i].iter().map(|l| clip(&l.text)).collect();
        let after =
            self.lines[(i + 1).min(self.lines.len())..(i + 1 + self.context).min(self.lines.len())].iter().map(|l| clip(&l.text)).collect();
        self.out.hits.push(Hit {
            row: line.row + (first.start / self.width) as i64,
            col: first.start % self.width,
            len: first.len,
            text: shown,
            ranges,
            count: found.len(),
            before,
            after,
        });
        true
    }
}
