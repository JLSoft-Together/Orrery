mod golden_util;

use golden_util::{load, problem_json, strings};
use serde_json::json;
use term_core::problems::{parse_terminal_problems, resolve_problem_path};

#[test]
fn scans_match_ts_output() {
    let g = load("problems.json");
    let cases = g["scans"].as_array().unwrap();
    assert!(cases.len() >= 13);
    for c in cases {
        let name = c["name"].as_str().unwrap();
        let lines = strings(&c["lines"]);
        let scan = parse_terminal_problems(&lines, c["cwd"].as_str());
        let got: Vec<_> = scan.errors.iter().map(problem_json).collect();
        assert_eq!(json!(got), c["errors"], "errors: {name}");
        assert_eq!(scan.files as u64, c["files"].as_u64().unwrap(), "files: {name}");
        assert_eq!(scan.truncated, c["truncated"].as_bool().unwrap(), "truncated: {name}");
    }
}

#[test]
fn resolves_match_ts_output() {
    let g = load("problems.json");
    for c in g["resolves"].as_array().unwrap() {
        let got = resolve_problem_path(c["raw"].as_str().unwrap(), c["cwd"].as_str());
        assert_eq!(got.as_deref(), c["expect"].as_str(), "resolve {}", c["raw"]);
    }
}
