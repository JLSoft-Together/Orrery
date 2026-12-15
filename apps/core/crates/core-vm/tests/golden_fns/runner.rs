use std::path::{Path, PathBuf};

use super::support::Env;
use serde_json::Value;

#[derive(Debug, Clone, PartialEq)]
pub enum Seg {
    Key(String),
    Index(usize),
    Any,
}

pub fn parse_path(p: &str) -> Option<Vec<Seg>> {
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

pub fn show(path: &[Seg]) -> String {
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

pub fn seg_eq(a: &Seg, b: &Seg) -> bool {
    matches!((a, b), (Seg::Any, Seg::Index(_)) | (Seg::Index(_), Seg::Any) | (Seg::Any, Seg::Any)) || a == b
}

pub fn overlaps(diff: &[Seg], rule: &[Seg]) -> bool {
    diff.iter().zip(rule).all(|(a, b)| seg_eq(a, b))
}

pub fn under(diff: &[Seg], rule: &[Seg]) -> bool {
    diff.len() >= rule.len() && overlaps(diff, rule)
}

pub struct Rules {
    pub float: f64,
    pub unordered: Vec<Vec<Seg>>,
}

pub fn num_eq(x: f64, y: f64, tol: f64) -> bool {
    x == y || (x - y).abs() <= tol || (x - y).abs() <= tol * x.abs().max(y.abs())
}

pub fn canon(v: &Value) -> String {
    serde_json::to_string(v).unwrap_or_default()
}

pub fn compare(want: &Value, got: &Value, path: &mut Vec<Seg>, rules: &Rules, out: &mut Vec<(Vec<Seg>, String)>) {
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

pub fn walk(dir: &Path, out: &mut Vec<PathBuf>) {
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

pub fn path_list(case: &Value, key: &str) -> Vec<String> {
    let Some(Value::Array(a)) = case.pointer(key) else { return Vec::new() };
    a.iter()
        .filter_map(|v| v.as_str().map(str::to_string).or_else(|| v.get("path").and_then(Value::as_str).map(str::to_string)))
        .collect()
}

#[derive(Default)]
pub struct Tally {
    pub run: usize,
    pub skipped: usize,
    pub observed: usize,
}

pub enum Verdict {
    Pass { observed: Vec<String> },
    Fail(Vec<String>),
    Skip,
}

pub fn run_case(case: &Value) -> Verdict {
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
        let got = match super::call(module, f, args, &env) {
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

pub fn args_of(v: &Value) -> Vec<Value> {
    match v.get("input") {
        Some(Value::Array(a)) => a.clone(),
        Some(other) => vec![other.clone()],
        None => Vec::new(),
    }
}

