mod golden_fns;

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use golden_fns::support::Env;
use serde_json::Value;

#[derive(Debug, Clone, PartialEq)]
enum Seg {
    Key(String),
    Index(usize),
    Any,
}

fn parse_path(p: &str) -> Option<Vec<Seg>> {
    if p == "$" {
        return None;
    }
    let mut out = Vec::new();
    let mut key = String::new();
    let mut chars = p.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '.' => {
                if !key.is_empty() {
                    out.push(Seg::Key(std::mem::take(&mut key)));
                }
            }
            '[' => {
                if !key.is_empty() {
                    out.push(Seg::Key(std::mem::take(&mut key)));
                }
                let mut idx = String::new();
                for d in chars.by_ref() {
                    if d == ']' {
                        break;
                    }
                    idx.push(d);
                }
                out.push(idx.parse().map(Seg::Index).unwrap_or(Seg::Any));
            }
            _ => key.push(c),
        }
    }
    if !key.is_empty() {
        out.push(Seg::Key(key));
    }
    Some(out)
}

fn show(path: &[Seg]) -> String {
    let mut s = String::new();
    for seg in path {
        match seg {
            Seg::Key(k) => {
                if !s.is_empty() {
                    s.push('.');
                }
                s.push_str(k);
            }
            Seg::Index(i) => s.push_str(&format!("[{i}]")),
            Seg::Any => s.push_str("[]"),
        }
    }
    if s.is_empty() {
        "$".into()
    } else {
        s
    }
}

fn seg_eq(a: &Seg, b: &Seg) -> bool {
    matches!((a, b), (Seg::Any, Seg::Index(_)) | (Seg::Index(_), Seg::Any) | (Seg::Any, Seg::Any)) || a == b
}

fn overlaps(diff: &[Seg], rule: &[Seg]) -> bool {
    diff.iter().zip(rule).all(|(a, b)| seg_eq(a, b))
}

fn under(diff: &[Seg], rule: &[Seg]) -> bool {
    diff.len() >= rule.len() && overlaps(diff, rule)
}

struct Rules {
    float: f64,
    unordered: Vec<Vec<Seg>>,
}

fn num_eq(x: f64, y: f64, tol: f64) -> bool {
    x == y || (x - y).abs() <= tol || (x - y).abs() <= tol * x.abs().max(y.abs())
}

fn canon(v: &Value) -> String {
    serde_json::to_string(v).unwrap_or_default()
}

fn compare(want: &Value, got: &Value, path: &mut Vec<Seg>, rules: &Rules, out: &mut Vec<(Vec<Seg>, String)>) {
    match (want, got) {
        (Value::Number(x), Value::Number(y)) => {
            let (a, b) = (x.as_f64().unwrap_or(f64::NAN), y.as_f64().unwrap_or(f64::NAN));
            if !num_eq(a, b, rules.float) {
                out.push((path.clone(), format!("{x} != {y}")));
            }
        }
        (Value::Array(x), Value::Array(y)) => {
            if x.len() != y.len() {
                out.push((path.clone(), format!("length {} != {}", x.len(), y.len())));
                return;
            }
            let sorted = rules.unordered.iter().any(|u| u.len() == path.len() && overlaps(path, u));
            let (xs, ys): (Vec<&Value>, Vec<&Value>) = if sorted {
                let mut a: Vec<&Value> = x.iter().collect();
                let mut b: Vec<&Value> = y.iter().collect();
                a.sort_by_key(|v| canon(v));
                b.sort_by_key(|v| canon(v));
                (a, b)
            } else {
                (x.iter().collect(), y.iter().collect())
            };
            for (i, (p, q)) in xs.into_iter().zip(ys).enumerate() {
                path.push(Seg::Index(i));
                compare(p, q, path, rules, out);
                path.pop();
            }
        }
        (Value::Object(x), Value::Object(y)) => {
            for (k, v) in x {
                path.push(Seg::Key(k.clone()));
                match y.get(k) {
                    Some(w) => compare(v, w, path, rules, out),
                    None if v.is_null() => {}
                    None => out.push((path.clone(), "dropped".into())),
                }
                path.pop();
            }
            for (k, v) in y.iter().filter(|(k, _)| !x.contains_key(*k)) {
                if !v.is_null() {
                    path.push(Seg::Key(k.clone()));
                    out.push((path.clone(), format!("added {v}")));
                    path.pop();
                }
            }
        }
        _ => {
            if want != got {
                out.push((path.clone(), format!("{want} != {got}")));
            }
        }
    }
}

fn golden_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests").join("golden")
}

fn walk(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(rd) = std::fs::read_dir(dir) else { return };
    for e in rd.flatten() {
        let p = e.path();
        if p.is_dir() {
            walk(&p, out);
        } else if p.extension().is_some_and(|x| x == "json") {
            out.push(p);
        }
    }
}

fn path_list(case: &Value, key: &str) -> Vec<String> {
    let Some(Value::Array(a)) = case.pointer(key) else { return Vec::new() };
    a.iter()
        .filter_map(|v| v.as_str().map(str::to_string).or_else(|| v.get("path").and_then(Value::as_str).map(str::to_string)))
        .collect()
}

#[derive(Default)]
struct Tally {
    run: usize,
    skipped: usize,
    observed: usize,
}

enum Verdict {
    Pass { observed: Vec<String> },
    Fail(Vec<String>),
    Skip,
}

fn run_case(case: &Value) -> Verdict {
    let module = case["module"].as_str().unwrap_or("");
    let f = case["fn"].as_str().unwrap_or("");
    let env = Env::from_case(case);
    let rules = Rules {
        float: case.pointer("/compare/float").and_then(Value::as_f64).unwrap_or(1e-9),
        unordered: path_list(case, "/compare/unordered").iter().filter_map(|p| parse_path(p)).collect(),
    };
    let known: Vec<Vec<Seg>> = path_list(case, "/compare/known_diff").iter().filter_map(|p| parse_path(p)).collect();
    let asserted: Vec<Option<Vec<Seg>>> = path_list(case, "/asserted").iter().map(|p| parse_path(p)).collect();
    let steps: Vec<(Vec<Value>, Value)> = match case.get("steps").and_then(Value::as_array) {
        Some(s) => s.iter().map(|st| (args_of(st), st.get("output").cloned().unwrap_or(Value::Null))).collect(),
        None => vec![(args_of(case), case.get("output").cloned().unwrap_or(Value::Null))],
    };
    let mut fails = Vec::new();
    let mut observed = Vec::new();
    for (n, (args, want)) in steps.iter().enumerate() {
        let got = match golden_fns::call(module, f, args, &env) {
            None => return Verdict::Skip,
            Some(Err(e)) => {
                fails.push(format!("step {n}: error {e}"));
                continue;
            }
            Some(Ok(v)) => v,
        };
        let mut diffs = Vec::new();
        compare(want, &got, &mut Vec::new(), &rules, &mut diffs);
        for (p, msg) in diffs {
            if known.iter().any(|k| under(&p, k)) {
                continue;
            }
            let gate = asserted.is_empty() || asserted.iter().any(|a| match a {
                None => true,
                Some(a) => overlaps(&p, a),
            });
            let line = format!("step {n} {}: {msg}", show(&p));
            if gate {
                fails.push(line);
            } else {
                observed.push(line);
            }
        }
    }
    if fails.is_empty() {
        Verdict::Pass { observed }
    } else {
        Verdict::Fail(fails)
    }
}

fn args_of(v: &Value) -> Vec<Value> {
    match v.get("input") {
        Some(Value::Array(a)) => a.clone(),
        Some(other) => vec![other.clone()],
        None => Vec::new(),
    }
}

#[test]
fn golden_cases_match_web() {
    let mut files = Vec::new();
    walk(&golden_dir(), &mut files);
    files.sort();
    assert!(!files.is_empty(), "no golden cases");
    let only = std::env::var("GOLDEN_MODULE").ok();
    let mut tally: BTreeMap<String, Tally> = BTreeMap::new();
    let mut failures = Vec::new();
    for file in &files {
        let text = std::fs::read_to_string(file).unwrap();
        let case: Value = serde_json::from_str(&text).unwrap_or_else(|e| panic!("{}: {e}", file.display()));
        if case["format"] != "orrery-golden/1" {
            continue;
        }
        let module = case["module"].as_str().unwrap_or("?").to_string();
        if only.as_deref().is_some_and(|m| m != module) {
            continue;
        }
        let name = file.strip_prefix(golden_dir()).unwrap_or(file).display().to_string();
        let t = tally.entry(module).or_default();
        match run_case(&case) {
            Verdict::Skip => t.skipped += 1,
            Verdict::Pass { observed } => {
                t.run += 1;
                t.observed += observed.len();
                for o in observed {
                    eprintln!("observed {name}: {o}");
                }
            }
            Verdict::Fail(lines) => {
                t.run += 1;
                failures.push(format!("{name}:\n  {}", lines.join("\n  ")));
            }
        }
    }
    for (m, t) in &tally {
        eprintln!("golden {m}: run {} skipped {} observed {}", t.run, t.skipped, t.observed);
        if t.run > 0 && t.skipped > 0 {
            failures.push(format!("{m}: {} case(s) with no Rust dispatch while the module is ported", t.skipped));
        }
    }
    assert!(failures.is_empty(), "{} golden failure(s):\n{}", failures.len(), failures.join("\n"));
}

#[test]
fn asserted_paths_gate_only_their_subtree() {
    let a = parse_path("rows[0].edges[1].color").unwrap();
    assert!(overlaps(&parse_path("rows[0].edges[1].color").unwrap(), &a));
    assert!(overlaps(&parse_path("rows").unwrap(), &a));
    assert!(!overlaps(&parse_path("rows[1].lane").unwrap(), &a));
    assert!(overlaps(&parse_path("[3].id").unwrap(), &parse_path("[].id").unwrap()));
    assert!(parse_path("$").is_none());
}

#[test]
fn la_offset_follows_dst() {
    use golden_fns::support::{parse_iso_ms, tz_offset_min};
    let at = |s: &str| tz_offset_min("America/Los_Angeles", parse_iso_ms(s).unwrap());
    assert_eq!(at("2026-12-09T10:00:00.000Z"), -480);
    assert_eq!(at("2026-07-01T00:00:00.000Z"), -420);
    assert_eq!(at("2026-03-08T09:59:59.000Z"), -480);
    assert_eq!(at("2026-03-08T10:00:00.000Z"), -420);
    assert_eq!(at("2026-11-01T08:59:59.000Z"), -420);
    assert_eq!(at("2026-11-01T09:00:00.000Z"), -480);
    assert_eq!(tz_offset_min("Asia/Ho_Chi_Minh", 0), 420);
}
