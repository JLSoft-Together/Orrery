use std::path::{Path, PathBuf};

use serde_json::{Map, Number, Value};

use super::lock::{actual_lock, append_change, short, write_lock, Lock};
use super::runner::{args_of, run_case, Verdict};
use super::support::Env;

const TOP: [&str; 11] = ["format", "module", "fn", "case", "source", "sourceHash", "env", "input", "output", "steps", "asserted"];
const ENV: [&str; 3] = ["tz", "now", "locale"];
const COMPARE: [&str; 3] = ["float", "unordered", "known_diff"];

pub struct BlessOpts {
    pub root: PathBuf,
    pub module: String,
    pub reason: String,
    pub dry: bool,
    pub date: String,
}

#[derive(Debug, Default)]
pub struct BlessReport {
    pub changed: Vec<String>,
    pub unchanged: usize,
    pub skipped: Vec<String>,
    pub old_hash: String,
    pub new_hash: String,
}

fn ordered(v: &Map<String, Value>, order: &[&str], sub: &dyn Fn(&str, &Value) -> String) -> String {
    let mut keys: Vec<&String> = order.iter().filter_map(|k| v.keys().find(|x| x.as_str() == *k)).collect();
    keys.extend(v.keys().filter(|k| !order.contains(&k.as_str())));
    if keys.is_empty() {
        return "{}".into();
    }
    let rows: Vec<String> = keys.iter().map(|k| format!("  \"{k}\": {}", sub(k, &v[*k]).replace('\n', "\n  "))).collect();
    format!("{{\n{}\n}}", rows.join(",\n"))
}

fn plain(v: &Value) -> String {
    serde_json::to_string_pretty(v).unwrap_or_default()
}

pub fn write_case(case: &Value) -> String {
    let Some(obj) = case.as_object() else { return format!("{}\n", plain(case)) };
    let nested = |k: &str, v: &Value| match (k, v.as_object()) {
        ("env", Some(o)) => ordered(o, &ENV, &|_, x| plain(x)),
        ("compare", Some(o)) => ordered(o, &COMPARE, &|_, x| plain(x)),
        _ => plain(v),
    };
    let mut top = TOP.to_vec();
    top.push("compare");
    format!("{}\n", ordered(obj, &top, &nested))
}

pub fn normalize(v: Value) -> Value {
    match v {
        Value::Number(n) => match n.as_f64() {
            Some(f) if n.is_f64() && f.fract() == 0.0 && f.abs() < 9.0e15 => Value::Number(Number::from(f as i64)),
            _ => Value::Number(n),
        },
        Value::Array(a) => Value::Array(a.into_iter().map(normalize).collect()),
        Value::Object(o) => Value::Object(o.into_iter().map(|(k, x)| (k, normalize(x))).collect()),
        other => other,
    }
}

fn rerun(case: &mut Value) -> Result<(), String> {
    let module = case["module"].as_str().unwrap_or("").to_string();
    let f = case["fn"].as_str().unwrap_or("").to_string();
    let env = Env::from_case(case);
    let one = |step: &Value| match super::call(&module, &f, &args_of(step), &env) {
        Some(Ok(v)) => Ok(normalize(v)),
        Some(Err(e)) => Err(e),
        None => Err("no Rust dispatch".to_string()),
    };
    if let Some(steps) = case.get("steps").and_then(Value::as_array).cloned() {
        let mut next = Vec::new();
        for s in &steps {
            let mut s = s.clone();
            s["output"] = one(&s)?;
            next.push(s);
        }
        case["steps"] = Value::Array(next);
    } else {
        let out = one(&case.clone())?;
        case["output"] = out;
    }
    Ok(())
}

fn case_files(dir: &Path) -> Vec<PathBuf> {
    let mut files: Vec<PathBuf> = std::fs::read_dir(dir).map(|rd| rd.flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|x| x == "json")).collect()).unwrap_or_default();
    files.sort();
    files
}

pub fn bless(o: &BlessOpts) -> Result<BlessReport, String> {
    if !o.dry && o.reason.trim().is_empty() {
        return Err("--reason is required".into());
    }
    let dir = o.root.join(&o.module);
    let files = case_files(&dir);
    if files.is_empty() {
        return Err(format!("no cases in {}", dir.display()));
    }
    let before = actual_lock(&o.root);
    let mut rep = BlessReport { old_hash: before.get(&o.module).map(|m| m.hash.clone()).unwrap_or_default(), ..BlessReport::default() };
    for file in &files {
        let name = file.file_name().and_then(|n| n.to_str()).unwrap_or("?").to_string();
        let text = std::fs::read_to_string(file).map_err(|e| format!("{name}: {e}"))?;
        let mut case: Value = serde_json::from_str(&text).map_err(|e| format!("{name}: {e}"))?;
        match run_case(&case) {
            Verdict::Pass { .. } => rep.unchanged += 1,
            Verdict::Skip => rep.skipped.push(name),
            Verdict::Fail(_) => {
                rerun(&mut case).map_err(|e| format!("{name}: {e}"))?;
                if !o.dry {
                    std::fs::write(file, write_case(&case)).map_err(|e| format!("{name}: {e}"))?;
                }
                rep.changed.push(name);
            }
        }
    }
    let after: Lock = actual_lock(&o.root);
    rep.new_hash = after.get(&o.module).map(|m| m.hash.clone()).unwrap_or_default();
    if !o.dry && !rep.changed.is_empty() {
        let mut lock = super::lock::read_lock(&o.root).unwrap_or_default();
        if let Some(m) = after.get(&o.module) {
            lock.insert(o.module.clone(), m.clone());
        }
        write_lock(&o.root, &lock)?;
        append_change(&o.root, &o.date, &o.module, &short(&rep.old_hash), &short(&rep.new_hash), rep.changed.len(), &o.reason)?;
    }
    Ok(rep)
}
