use std::time::Duration;

use regex::Regex;

use super::job::SearchJob;
use super::{join_rows, prepare, unloaded, PaneResult, PaneStatus, TermDump, CONTEXT_LINES, MAX_RESULTS};
use crate::slice::{Budget, CancelToken, Step};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Priority {
    Focus,
    Visible,
    Hidden,
}

pub struct PaneSource {
    pub key: String,
    pub priority: Priority,
    pub read: Box<dyn FnOnce() -> Option<TermDump> + Send>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RunResult {
    pub panes: Vec<PaneResult>,
    pub total: usize,
    pub truncated: bool,
}

struct Slot {
    index: usize,
    key: String,
    read: Option<Box<dyn FnOnce() -> Option<TermDump> + Send>>,
}

struct Running {
    index: usize,
    key: String,
    job: SearchJob,
}

pub struct MultiSearch {
    queue: std::collections::VecDeque<Slot>,
    re: Regex,
    max: usize,
    total: usize,
    truncated: bool,
    current: Option<Running>,
    finished: Vec<(usize, PaneResult)>,
    count: usize,
}

impl MultiSearch {
    pub fn new(sources: Vec<PaneSource>, re: Regex) -> Self {
        Self::with_max(sources, re, MAX_RESULTS)
    }

    pub fn with_max(sources: Vec<PaneSource>, re: Regex, max: usize) -> Self {
        let count = sources.len();
        let mut slots: Vec<(Priority, Slot)> =
            sources.into_iter().enumerate().map(|(index, s)| (s.priority, Slot { index, key: s.key, read: Some(s.read) })).collect();
        slots.sort_by_key(|(p, s)| (*p, s.index));
        MultiSearch {
            queue: slots.into_iter().map(|(_, s)| s).collect(),
            re,
            max,
            total: 0,
            truncated: false,
            current: None,
            finished: Vec::new(),
            count,
        }
    }

    pub fn finished(&self) -> impl Iterator<Item = &PaneResult> {
        self.finished.iter().map(|(_, r)| r)
    }

    pub fn total(&self) -> usize {
        self.total
    }

    pub fn step(&mut self, budget: Duration, cancel: &CancelToken) -> Step<RunResult> {
        let clock = Budget::new(budget);
        loop {
            if cancel.is_cancelled() {
                return Step::Cancelled;
            }
            if let Some(mut running) = self.current.take() {
                match running.job.run(&clock, cancel) {
                    Step::Cancelled => return Step::Cancelled,
                    Step::Yielded => {
                        self.current = Some(running);
                        return Step::Yielded;
                    }
                    Step::Done(o) => {
                        if o.more {
                            self.truncated = true;
                        }
                        self.total += o.hits.len();
                        self.finished.push((
                            running.index,
                            PaneResult { key: running.key, status: PaneStatus::Ok, hits: o.hits, count: o.count, more: o.more },
                        ));
                    }
                }
                if clock.expired() && !self.queue.is_empty() {
                    return Step::Yielded;
                }
                continue;
            }
            let Some(mut slot) = self.queue.pop_front() else {
                return Step::Done(self.result());
            };
            let dump = slot.read.take().and_then(|read| read()).and_then(prepare);
            match dump {
                None => self.finished.push((slot.index, unloaded(&slot.key))),
                Some(d) => {
                    let limit = self.max.saturating_sub(self.total);
                    let job = SearchJob::new(join_rows(&d), self.re.clone(), d.cols, limit, CONTEXT_LINES);
                    self.current = Some(Running { index: slot.index, key: slot.key, job });
                }
            }
            if clock.expired() {
                return Step::Yielded;
            }
        }
    }

    fn result(&mut self) -> RunResult {
        let mut done = std::mem::take(&mut self.finished);
        done.sort_by_key(|(i, _)| *i);
        debug_assert_eq!(done.len(), self.count);
        RunResult { panes: done.into_iter().map(|(_, r)| r).collect(), total: self.total, truncated: self.truncated }
    }
}
