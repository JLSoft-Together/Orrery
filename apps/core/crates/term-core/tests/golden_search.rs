mod golden_util;

use golden_util::{dump_of, load, pane_json};
use serde_json::{json, Value};
use term_core::search::{compile_query, search_dump, MultiSearch, PaneSource, Priority, SearchOptions};
use term_core::slice::{CancelToken, Step};
use std::time::Duration;

fn regex_of(query: &str, regex: bool, case_sensitive: bool) -> regex::Regex {
    compile_query(query, SearchOptions { case_sensitive, regex }).unwrap().unwrap()
}

#[test]
fn compile_matches_ts() {
    let g = load("search.json");
    for c in g["compiles"].as_array().unwrap() {
        let opts = SearchOptions { case_sensitive: c["caseSensitive"].as_bool().unwrap(), regex: c["regex"].as_bool().unwrap() };
        let got = compile_query(c["query"].as_str().unwrap(), opts);
        let kind = match &got {
            None => "none",
            Some(Ok(_)) => "ok",
            Some(Err(_)) => "error",
        };
        assert_eq!(kind, c["kind"].as_str().unwrap(), "{}", c["query"]);
        if let Some(Ok(re)) = got {
            let texts = c["texts"].as_array().unwrap();
            let matched: Vec<bool> = texts.iter().map(|t| re.is_match(t.as_str().unwrap())).collect();
            let want: Vec<bool> = c["matched"].as_array().unwrap().iter().map(|b| b.as_bool().unwrap()).collect();
            assert_eq!(matched, want, "{}", c["query"]);
        }
    }
}

#[test]
fn search_dump_matches_ts() {
    let g = load("search.json");
    for c in g["searches"].as_array().unwrap() {
        let name = c["name"].as_str().unwrap();
        let query = c["query"].as_str().unwrap();
        let re = regex_of(if query.is_empty() { "x" } else { query }, c["regex"].as_bool().unwrap(), c["caseSensitive"].as_bool().unwrap());
        let dump = (!c["dump"].is_null()).then(|| dump_of(&c["dump"]));
        let got = search_dump("k", dump, &re, c["limit"].as_u64().unwrap() as usize);
        assert_eq!(pane_json(&got), c["expect"], "{name}");
    }
}

fn run_to_end(mut m: MultiSearch) -> term_core::search::RunResult {
    loop {
        if let Step::Done(r) = m.step(Duration::from_secs(60), &CancelToken::new()) {
            return r;
        }
    }
}

#[test]
fn multi_search_matches_ts_run() {
    let g = load("search.json");
    for c in g["runs"].as_array().unwrap() {
        let name = c["name"].as_str().unwrap();
        let sources: Vec<PaneSource> = c["panes"]
            .as_array()
            .unwrap()
            .iter()
            .map(|p| {
                let dump = (!p["dump"].is_null()).then(|| dump_of(&p["dump"]));
                PaneSource { key: p["key"].as_str().unwrap().to_string(), priority: Priority::Visible, read: Box::new(move || dump) }
            })
            .collect();
        let re = regex_of(c["query"].as_str().unwrap(), false, false);
        let m = MultiSearch::with_max(sources, re, c["max"].as_u64().unwrap() as usize);
        let r = run_to_end(m);
        let want = &c["expect"];
        let panes: Vec<Value> = r.panes.iter().map(pane_json).collect();
        assert_eq!(json!(panes), want["panes"], "{name}");
        assert_eq!(r.total as u64, want["total"].as_u64().unwrap(), "{name}");
        assert_eq!(r.truncated, want["truncated"].as_bool().unwrap(), "{name}");
    }
}
