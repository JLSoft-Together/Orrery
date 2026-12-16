use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::git_view::changes::path_key;

#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
pub struct Problem {
    pub file: String,
    pub line: f64,
    pub col: f64,
    pub message: String,
    pub severity: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ProblemRun {
    pub label: String,
    pub at: f64,
    pub errors: Vec<Problem>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct FileProblems {
    pub items: Vec<Problem>,
    pub errors: usize,
    pub warnings: usize,
    pub label: String,
    pub at: f64,
}

pub fn problems_for(runs: &[ProblemRun], path: &str, is_mac: bool) -> Option<FileProblems> {
    let key = path_key(path, is_mac);
    let mut best: Option<FileProblems> = None;
    for run in runs {
        let items: Vec<&Problem> = run.errors.iter().filter(|e| path_key(&e.file, is_mac) == key).collect();
        if items.is_empty() {
            continue;
        }
        let b = best.get_or_insert_with(|| FileProblems { items: Vec::new(), errors: 0, warnings: 0, label: run.label.clone(), at: run.at });
        if b.items.is_empty() {
            b.label = run.label.clone();
        } else {
            b.label = format!("{}, {}", b.label, run.label);
        }
        b.items.extend(items.into_iter().cloned());
        b.at = b.at.min(run.at);
    }
    let mut b = best?;
    b.items.sort_by(|x, y| x.line.total_cmp(&y.line).then(x.col.total_cmp(&y.col)));
    b.errors = b.items.iter().filter(|e| e.severity == "error").count();
    b.warnings = b.items.len() - b.errors;
    Some(b)
}

pub fn problem_files(runs: &[ProblemRun], is_mac: bool) -> BTreeMap<String, String> {
    let mut out: BTreeMap<String, String> = BTreeMap::new();
    for run in runs {
        for e in &run.errors {
            let key = path_key(&e.file, is_mac);
            if out.get(&key).map(String::as_str) != Some("error") {
                out.insert(key, e.severity.clone());
            }
        }
    }
    out
}

pub fn step_problem(items: &[Problem], line: f64, dir: i32) -> i64 {
    if items.is_empty() {
        return -1;
    }
    if dir == 1 {
        return items.iter().position(|e| e.line > line).map_or(0, |i| i as i64);
    }
    for i in (0..items.len()).rev() {
        if items[i].line < line {
            return i as i64;
        }
    }
    items.len() as i64 - 1
}
