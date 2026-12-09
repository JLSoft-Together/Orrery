use std::time::Duration;

use regex::Regex;
use term_core::problems::{ProblemScanner, SCAN_MAX_LINES};
use term_core::search::{LogicalLine, MultiSearch, PaneSource, PaneStatus, Priority, SearchJob, TermDump, TermRow};
use term_core::slice::{CancelToken, Step, SLICE_BUDGET};

fn lines(n: usize) -> Vec<LogicalLine> {
    (0..n).map(|i| LogicalLine { text: format!("line {i} needle"), row: i as i64 }).collect()
}

fn dump(n: usize) -> TermDump {
    TermDump { rows: (0..n).map(|i| TermRow { text: format!("row {i} needle"), wrapped: false }).collect(), first_row: 0, cols: 80 }
}

fn source(key: &str, priority: Priority, n: usize) -> PaneSource {
    PaneSource { key: key.to_string(), priority, read: Box::new(move || Some(dump(n))) }
}

#[test]
fn zero_budget_slices_every_line_and_keeps_result() {
    let re = Regex::new("needle").unwrap();
    let whole = SearchJob::new(lines(300), re.clone(), 80, 1000, 1).run_all();
    let mut job = SearchJob::new(lines(300), re, 80, 1000, 1);
    let cancel = CancelToken::new();
    let mut yields = 0;
    let sliced = loop {
        match job.step(Duration::ZERO, &cancel) {
            Step::Yielded => yields += 1,
            Step::Done(o) => break o,
            Step::Cancelled => panic!("cancelled"),
        }
    };
    assert_eq!(yields, 299);
    assert_eq!(sliced, whole);
    assert_eq!(sliced.hits.len(), 300);
}

#[test]
fn budget_2ms_splits_large_job_into_many_slices() {
    let re = Regex::new("needle").unwrap();
    let mut job = SearchJob::new(lines(400_000), re, 80, 1_000_000, 1);
    let cancel = CancelToken::new();
    let mut slices = 0;
    loop {
        slices += 1;
        if let Step::Done(o) = job.step(SLICE_BUDGET, &cancel) {
            assert_eq!(o.hits.len(), 400_000);
            break;
        }
    }
    assert!(slices > 1, "slices {slices}");
}

#[test]
fn cancel_stops_job_between_slices() {
    let re = Regex::new("needle").unwrap();
    let mut job = SearchJob::new(lines(1000), re, 80, 1000, 1);
    let cancel = CancelToken::new();
    assert_eq!(job.step(Duration::ZERO, &cancel), Step::Yielded);
    cancel.cancel();
    assert_eq!(job.step(Duration::ZERO, &cancel), Step::Cancelled);
    assert_eq!(job.step(Duration::from_secs(1), &cancel), Step::Cancelled);
}

#[test]
fn cancel_before_start_returns_cancelled_without_reading_pane() {
    let re = Regex::new("needle").unwrap();
    let read = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
    let flag = read.clone();
    let src = PaneSource {
        key: "a".into(),
        priority: Priority::Focus,
        read: Box::new(move || {
            flag.store(true, std::sync::atomic::Ordering::Relaxed);
            Some(dump(10))
        }),
    };
    let mut m = MultiSearch::new(vec![src], re);
    let cancel = CancelToken::new();
    cancel.cancel();
    assert_eq!(m.step(Duration::from_secs(1), &cancel), Step::Cancelled);
    assert!(!read.load(std::sync::atomic::Ordering::Relaxed));
}

#[test]
fn multi_search_cancel_mid_run() {
    let re = Regex::new("needle").unwrap();
    let mut m = MultiSearch::new(vec![source("a", Priority::Visible, 500), source("b", Priority::Visible, 500)], re);
    let cancel = CancelToken::new();
    assert_eq!(m.step(Duration::ZERO, &cancel), Step::Yielded);
    cancel.cancel();
    assert_eq!(m.step(Duration::ZERO, &cancel), Step::Cancelled);
}

#[test]
fn multi_search_sliced_equals_whole() {
    let re = Regex::new("needle").unwrap();
    let make = || vec![source("a", Priority::Hidden, 200), source("b", Priority::Focus, 300), source("c", Priority::Visible, 100)];
    let mut whole = MultiSearch::new(make(), re.clone());
    let Step::Done(want) = whole.step(Duration::from_secs(60), &CancelToken::new()) else { panic!() };
    let mut sliced = MultiSearch::new(make(), re);
    let cancel = CancelToken::new();
    let mut yields = 0;
    let got = loop {
        match sliced.step(Duration::ZERO, &cancel) {
            Step::Yielded => yields += 1,
            Step::Done(r) => break r,
            Step::Cancelled => panic!(),
        }
    };
    assert!(yields > 10);
    assert_eq!(got, want);
    assert_eq!(got.panes.iter().map(|p| p.key.as_str()).collect::<Vec<_>>(), ["a", "b", "c"]);
}

#[test]
fn focus_pane_is_searched_first_and_gets_the_budget() {
    let re = Regex::new("needle").unwrap();
    let mut m = MultiSearch::with_max(vec![source("hidden", Priority::Hidden, 50), source("focus", Priority::Focus, 50)], re, 30);
    let Step::Done(r) = m.step(Duration::from_secs(60), &CancelToken::new()) else { panic!() };
    assert_eq!(r.panes[0].key, "hidden");
    assert_eq!(r.panes[0].hits.len(), 0);
    assert_eq!(r.panes[1].hits.len(), 30);
    assert!(r.truncated);
    assert_eq!(r.total, 30);
}

#[test]
fn finished_panes_are_visible_while_running() {
    let re = Regex::new("needle").unwrap();
    let mut m = MultiSearch::new(vec![source("a", Priority::Focus, 20), source("b", Priority::Visible, 20)], re);
    let cancel = CancelToken::new();
    let mut seen = 0;
    while let Step::Yielded = m.step(Duration::ZERO, &cancel) {
        seen = seen.max(m.finished().count());
    }
    assert!(seen >= 1);
    assert!(m.finished().all(|p| p.status == PaneStatus::Ok));
}

#[test]
fn problem_scanner_slices_and_cancels() {
    let input: Vec<String> = (0..200).map(|i| format!("src/f{i}.ts(1,1): error TS1: x")).collect();
    let mut s = ProblemScanner::new(&input, Some("/proj"));
    let cancel = CancelToken::new();
    let mut yields = 0;
    let scan = loop {
        match s.step(Duration::ZERO, &cancel) {
            Step::Yielded => yields += 1,
            Step::Done(r) => break r,
            Step::Cancelled => panic!(),
        }
    };
    assert_eq!(yields, 199);
    assert_eq!(scan.errors.len(), 200);

    let mut s = ProblemScanner::new(&input, Some("/proj"));
    assert_eq!(s.step(Duration::ZERO, &cancel), Step::Yielded);
    cancel.cancel();
    assert_eq!(s.step(Duration::ZERO, &cancel), Step::Cancelled);
}

#[test]
fn problem_scanner_reads_only_last_lines() {
    let mut input = vec!["old.ts(1,1): error TS1: x".to_string()];
    input.extend((0..SCAN_MAX_LINES).map(|_| "noise".to_string()));
    let mut s = ProblemScanner::new(&input, Some("/proj"));
    let Step::Done(scan) = s.step(Duration::from_secs(60), &CancelToken::new()) else { panic!() };
    assert!(scan.errors.is_empty());
}
