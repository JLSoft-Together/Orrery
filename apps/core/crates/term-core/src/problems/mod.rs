mod path;
mod rules;

use std::collections::HashSet;
use std::time::Duration;

use regex::Captures;

use crate::model::TermModel;
use crate::rows::{logical_lines, tail_rows};
use crate::slice::{Budget, CancelToken, Step};
use rules::*;

pub use path::{join_path, path_key, resolve_problem_path};

pub const SCAN_MAX_LINES: usize = 5000;
pub const SCAN_MAX_PROBLEMS: usize = 1000;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Severity {
    Error,
    Warning,
}

impl Severity {
    pub fn as_str(self) -> &'static str {
        match self {
            Severity::Error => "error",
            Severity::Warning => "warning",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Problem {
    pub file: String,
    pub line: u64,
    pub col: u64,
    pub message: String,
    pub severity: Severity,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TerminalScan {
    pub errors: Vec<Problem>,
    pub files: usize,
    pub truncated: bool,
}

fn sev(s: &str) -> Severity {
    if s.to_ascii_lowercase().contains("warn") {
        Severity::Warning
    } else {
        Severity::Error
    }
}

fn num(c: &Captures, i: usize) -> u64 {
    c[i].parse().unwrap_or(0)
}

fn cut(s: &str, max: usize) -> String {
    s.chars().take(max).collect()
}

pub struct ProblemScanner {
    cwd: Option<String>,
    lines: Vec<String>,
    next: usize,
    errors: Vec<Problem>,
    seen: HashSet<String>,
    truncated: bool,
    eslint_file: Option<String>,
    last_error: Option<String>,
    in_stack: bool,
}

impl ProblemScanner {
    pub fn new(input: &[String], cwd: Option<&str>) -> Self {
        let skip = input.len().saturating_sub(SCAN_MAX_LINES);
        ProblemScanner {
            cwd: cwd.map(str::to_string),
            lines: input[skip..].to_vec(),
            next: 0,
            errors: Vec::new(),
            seen: HashSet::new(),
            truncated: false,
            eslint_file: None,
            last_error: None,
            in_stack: false,
        }
    }

    pub fn step(&mut self, budget: Duration, cancel: &CancelToken) -> Step<TerminalScan> {
        let clock = Budget::new(budget);
        while self.next < self.lines.len() {
            if cancel.is_cancelled() {
                return Step::Cancelled;
            }
            let raw = std::mem::take(&mut self.lines[self.next]);
            self.next += 1;
            self.process(&raw);
            if self.next < self.lines.len() && clock.expired() {
                return Step::Yielded;
            }
        }
        Step::Done(self.finish())
    }

    fn finish(&mut self) -> TerminalScan {
        let errors = std::mem::take(&mut self.errors);
        let files = errors.iter().map(|e| path_key(&e.file)).collect::<HashSet<_>>().len();
        TerminalScan { errors, files, truncated: self.truncated }
    }

    fn push(&mut self, file: &str, line: u64, col: u64, message: &str, severity: Severity) -> bool {
        if BAD_FILE.is_match(file) {
            return false;
        }
        let Some(abs) = resolve_problem_path(file, self.cwd.as_deref()) else {
            return false;
        };
        if line == 0 {
            return false;
        }
        let msg = cut(message.trim(), 500);
        let key = format!("{abs}:{line}:{col}:{msg}");
        if self.seen.contains(&key) {
            return true;
        }
        if self.errors.len() >= SCAN_MAX_PROBLEMS {
            self.truncated = true;
            return true;
        }
        self.seen.insert(key);
        self.errors.push(Problem { file: abs, line, col: if col > 0 { col } else { 1 }, message: msg, severity });
        true
    }

    fn process(&mut self, raw: &str) {
        let stripped = ANSI.replace_all(raw, "");
        let line = stripped.trim_end();
        if PROMPT.is_match(line) {
            return;
        }
        if let Some(f) = FRAME.captures(line) {
            let file = &f[2];
            if !self.in_stack && !NODE_MODULES.is_match(file) {
                let msg = self.last_error.clone().unwrap_or_else(|| f.get(1).map_or("Error".to_string(), |m| format!("at {}", m.as_str())));
                if self.push(file, num(&f, 3), num(&f, 4), &msg, Severity::Error) {
                    self.in_stack = true;
                }
            }
            return;
        }
        self.in_stack = false;
        if let Some(m) = TSC_PAREN.captures(line).or_else(|| TSC_PRETTY.captures(line)) {
            self.push(&m[1], num(&m, 2), num(&m, 3), &m[5], sev(&m[4]));
            return;
        }
        if let Some(m) = DART_DASH.captures(line) {
            if &m[1] != "info" {
                let msg = m.get(6).map_or(m[5].to_string(), |c| format!("{} ({})", &m[5], c.as_str()));
                self.push(&m[2], num(&m, 3), num(&m, 4), &msg, sev(&m[1]));
            }
            return;
        }
        if let Some(m) = DART_BULLET.captures(line) {
            if &m[1] != "info" {
                self.push(&m[3], num(&m, 4), num(&m, 5), &format!("{} ({})", &m[2], &m[6]), sev(&m[1]));
            }
            return;
        }
        if let Some(m) = KOTLIN_URL.captures(line).or_else(|| KOTLIN_PAREN.captures(line)) {
            let s = if &m[1] == "e" { Severity::Error } else { Severity::Warning };
            self.push(&m[2], num(&m, 3), num(&m, 4), &m[5], s);
            return;
        }
        if let Some(m) = GCC.captures(line) {
            self.push(&m[1], num(&m, 2), num(&m, 3), &m[5], sev(&m[4]));
            return;
        }
        if let Some(m) = PYTEST.captures(line) {
            self.push(&m[1], num(&m, 2), 1, &m[3], Severity::Error);
            return;
        }
        if let Some(m) = VITEST.captures(line) {
            let msg = self.last_error.clone().unwrap_or_else(|| "Test failed".to_string());
            self.push(&m[1], num(&m, 2), num(&m, 3), &msg, Severity::Error);
            return;
        }
        if !line.starts_with(' ') && ESLINT_FILE.is_match(line) {
            self.eslint_file = Some(line.to_string());
            return;
        }
        if let (Some(m), Some(file)) = (ESLINT_ROW.captures(line), self.eslint_file.clone()) {
            self.push(&file, num(&m, 1), num(&m, 2), &m[4], sev(&m[3]));
            return;
        }
        if line.trim().is_empty() {
            self.eslint_file = None;
        }
        if let Some(e) = ERROR_LINE.captures(line) {
            self.last_error = Some(cut(&e[1], 300));
        }
    }
}

pub fn parse_terminal_problems(input: &[String], cwd: Option<&str>) -> TerminalScan {
    let mut scanner = ProblemScanner::new(input, cwd);
    loop {
        if let Step::Done(scan) = scanner.step(Duration::from_secs(3600), &CancelToken::new()) {
            return scan;
        }
    }
}

pub fn model_lines(model: &TermModel, max: usize) -> Vec<String> {
    logical_lines(&tail_rows(model, max * 4), max)
}

pub fn scan_model(model: &TermModel, cwd: Option<&str>) -> TerminalScan {
    parse_terminal_problems(&model_lines(model, SCAN_MAX_LINES), cwd)
}
