use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use term_core::problems::scan_model;
use term_core::search::{compile_query, dump_model, MultiSearch, PaneSource, Priority, SearchOptions, MAX_ROWS};
use term_core::slice::{CancelToken, Step, SLICE_BUDGET};
use term_core::{ModelConfig, TermModel};

fn pane(seed: usize) -> TermModel {
    let mut m = TermModel::new(ModelConfig::new(120, 40));
    let mut data = String::new();
    for i in 0..3000 {
        match i % 5 {
            0 => data.push_str(&format!("\x1b[32m{seed}-{i:05}\x1b[0m compiling crate_{i} v0.1.{} (/work/src/mod_{i})\r\n", i % 9)),
            1 => data.push_str(&format!(
                "src/feature_{i}/file.ts({},{}): error TS2322: Type 'string' is not assignable to type 'number'.\r\n",
                i % 300,
                i % 40
            )),
            2 => data.push_str(&format!("    at run (/proj/src/server_{i}.js:{}:13) caf\u{e9} \u{4f60}\u{597d}\r\n", i % 500)),
            3 => data.push_str(&format!("warning: unused variable `x{i}` in /work/src/lib.rs:{}:9\r\n", i % 700)),
            _ => data.push_str(&"the quick brown fox jumps over the lazy dog ".repeat(4)),
        }
        data.push_str("\r\n");
    }
    m.feed(data.as_bytes());
    m
}

fn best_ms(mut f: impl FnMut()) -> f64 {
    (0..7)
        .map(|_| {
            let t = Instant::now();
            f();
            t.elapsed().as_secs_f64() * 1000.0
        })
        .fold(f64::MAX, f64::min)
}

fn sources(models: &[Arc<Mutex<TermModel>>]) -> Vec<PaneSource> {
    models
        .iter()
        .enumerate()
        .map(|(i, m)| {
            let m = m.clone();
            let priority = if i == 0 {
                Priority::Focus
            } else if i < 3 {
                Priority::Visible
            } else {
                Priority::Hidden
            };
            PaneSource { key: format!("p{i}"), priority, read: Box::new(move || Some(dump_model(&m.lock().unwrap(), MAX_ROWS))) }
        })
        .collect()
}

fn run_whole(models: &[Arc<Mutex<TermModel>>], query: &str, regex: bool) -> usize {
    let re = compile_query(query, SearchOptions { case_sensitive: false, regex }).unwrap().unwrap();
    let mut m = MultiSearch::new(sources(models), re);
    let Step::Done(r) = m.step(Duration::from_secs(60), &CancelToken::new()) else { panic!() };
    r.total
}

fn run_sliced(models: &[Arc<Mutex<TermModel>>], query: &str) -> (usize, f64, usize) {
    let re = compile_query(query, SearchOptions { case_sensitive: false, regex: false }).unwrap().unwrap();
    let mut m = MultiSearch::new(sources(models), re);
    let cancel = CancelToken::new();
    let (mut worst, mut slices) = (0f64, 0usize);
    loop {
        let t = Instant::now();
        let step = m.step(SLICE_BUDGET, &cancel);
        worst = worst.max(t.elapsed().as_secs_f64() * 1000.0);
        slices += 1;
        if let Step::Done(r) = step {
            return (r.total, worst, slices);
        }
    }
}

#[test]
#[ignore = "bench: cargo test --release -p term-core --test bench_search -- --ignored --nocapture"]
fn search_6_panes_x_3000_lines() {
    let models: Vec<_> = (0..6).map(|i| Arc::new(Mutex::new(pane(i)))).collect();
    for (label, q, rx) in [("literal 'error'", "error", false), ("regex 'TS\\d+'", "TS\\d+", true), ("rare 'zzzz'", "zzzz", false)] {
        let mut total = 0;
        let ms = best_ms(|| total = run_whole(&models, q, rx));
        println!("search all 6 panes, {label}: {ms:.2} ms, {total} hits");
        assert!(ms <= 150.0, "{label}: {ms} ms");
    }
    let (total, worst, slices) = run_sliced(&models, "error");
    println!("sliced 2 ms budget: {slices} slices, worst single step {worst:.2} ms, {total} hits");
}

#[test]
#[ignore = "bench: cargo test --release -p term-core --test bench_search -- --ignored --nocapture"]
fn problems_scan_5000_lines() {
    let m = pane(0);
    let mut n = 0;
    let ms = best_ms(|| n = scan_model(&m, Some("/proj")).errors.len());
    println!("problems scan (3000 lines + 40 rows): {ms:.2} ms, {n} problems");
    assert!(ms <= 150.0);
}
