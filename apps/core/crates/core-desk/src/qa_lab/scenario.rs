use serde_json::{json, Value};

pub const MARKER: &str = "orrery-run.json";
pub const KEEP_RUNS: usize = 5;
pub const FLOWS_MAX: usize = 20;
pub const MSG_MAX: usize = 300;
pub const LOG_MARKS_MAX: usize = 40;
pub const OUT_TAG: &str = "@@ORRERY@@";

pub const DRIVER: &str = r#"import { pathToFileURL } from 'node:url';
import path from 'node:path';
import fs from 'node:fs';
const [, script, project, flow, serial, runDir, threshold] = process.argv.slice(1);
const out = (v) => process.stdout.write('\n@@ORRERY@@' + JSON.stringify(v) + '\n');
try {
  const q = await import(pathToFileURL(script).href);
  const qaDir = path.join(project, '.jin', 'qa');
  const file = ['.yaml', '.yml', '.json'].map((e) => path.join(qaDir, flow + e)).find((f) => fs.existsSync(f));
  if (!file) {
    out({ ok: false, error: 'missing' });
  } else {
    const sc = q.loadScenario(file);
    sc.package ||= q.resolvePackage(project);
    const exec = q.defaultExec(serial);
    const st = exec(['get-state'], { timeout: 10000 });
    if (st.code !== 0 || !/device/.test(String(st.stdout))) {
      out({ ok: false, error: 'device' });
    } else {
      const r = await q.runFlow(sc, { exec, runDir, baselineDir: path.join(qaDir, 'baseline', sc.flow), threshold: Number(threshold) || 0.02 });
      out({ ok: true, result: { ...r, logGroups: undefined, ads: undefined } });
    }
  }
} catch (e) {
  out({ ok: false, error: 'runner', detail: String((e && e.message) || e).slice(0, 300) });
}
"#;

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Summary {
    pub name: Option<String>,
    pub package: Option<String>,
    pub ops: Vec<String>,
    pub error: Option<String>,
}

pub fn is_flow_name(s: &str) -> bool {
    (1..=80).contains(&s.len()) && !s.starts_with('.') && s.bytes().all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'-'))
}

pub fn scenario_files(mut names: Vec<String>) -> Vec<(String, String)> {
    names.sort();
    let mut out: Vec<(String, String)> = Vec::new();
    for n in names {
        let Some((stem, ext)) = n.rsplit_once('.') else { continue };
        if !matches!(ext, "yaml" | "yml" | "json") || !is_flow_name(stem) || stem.eq_ignore_ascii_case("checklist") {
            continue;
        }
        if out.iter().any(|(f, _)| f == stem) {
            continue;
        }
        out.push((stem.to_string(), n));
    }
    out
}

fn scalar(raw: &str) -> String {
    let t = raw.trim();
    let quoted = t.len() >= 2 && ((t.starts_with('"') && t[1..].contains('"')) || (t.starts_with('\'') && t[1..].contains('\'')));
    if quoted {
        let q = &t[..1];
        let end = t[1..].find(q).map(|i| i + 1).unwrap_or(t.len());
        return t[1..end].to_string();
    }
    t.split(" #").next().unwrap_or("").trim().to_string()
}

fn op_of(item: &str) -> Option<String> {
    let t = item.trim();
    let t = t.strip_prefix('{').map(str::trim_start).unwrap_or(t);
    let key: String = t.chars().take_while(|c| c.is_ascii_alphanumeric()).collect();
    (!key.is_empty()).then_some(key)
}

pub fn summary(text: &str, json_file: bool) -> Summary {
    if json_file || text.trim_start().starts_with('{') {
        let Ok(v) = serde_json::from_str::<Value>(text) else { return Summary { error: Some("parse".into()), ..Summary::default() } };
        let Some(steps) = v["steps"].as_array() else { return Summary { error: Some("steps".into()), ..Summary::default() } };
        let ops = steps
            .iter()
            .filter_map(|s| match s {
                Value::String(o) => Some(o.clone()),
                Value::Object(m) if m.len() == 1 => m.keys().next().cloned(),
                _ => None,
            })
            .collect();
        return Summary { name: v["name"].as_str().map(str::to_string), package: v["package"].as_str().map(str::to_string), ops, error: None };
    }
    let mut s = Summary::default();
    let mut in_steps = false;
    let mut seen_steps = false;
    for line in text.lines() {
        let body = line.trim_end();
        if body.trim().is_empty() || body.trim_start().starts_with('#') {
            continue;
        }
        let top = !body.starts_with([' ', '\t', '-']);
        if top {
            in_steps = false;
            if let Some(v) = body.strip_prefix("name:") {
                s.name = Some(scalar(v)).filter(|x| !x.is_empty());
            } else if let Some(v) = body.strip_prefix("package:") {
                s.package = Some(scalar(v)).filter(|x| !x.is_empty());
            } else if body.starts_with("steps:") {
                in_steps = true;
                seen_steps = true;
            }
            continue;
        }
        if in_steps {
            let t = body.trim_start();
            let indent = body.len() - t.len();
            if let Some(item) = t.strip_prefix("- ").or_else(|| (t == "-").then_some("")) {
                if indent <= 4 {
                    if let Some(op) = op_of(item) {
                        s.ops.push(op);
                    }
                }
            }
        }
    }
    if !seen_steps {
        s.error = Some("steps".into());
    }
    s
}

pub fn clip(s: &str, max: usize) -> String {
    let t: String = s.chars().take(max).collect();
    if s.chars().count() > max {
        format!("{t}...")
    } else {
        t
    }
}

pub fn parse_driver(stdout: &str) -> Option<Value> {
    stdout.lines().rev().find_map(|l| l.strip_prefix(OUT_TAG)).and_then(|j| serde_json::from_str::<Value>(j).ok())
}

fn masked_str(v: &Value, mask: &dyn Fn(&str) -> String, max: usize) -> Value {
    match v.as_str() {
        Some(s) => json!(clip(&mask(s), max)),
        None => Value::Null,
    }
}

fn path_str(v: &Value) -> Value {
    v.as_str().filter(|s| s.len() <= 4096).map(|s| json!(s)).unwrap_or(Value::Null)
}

pub fn clean_result(r: &Value, mask: &dyn Fn(&str) -> String) -> Value {
    let steps: Vec<Value> = r["steps"]
        .as_array()
        .map(|a| {
            a.iter()
                .take(500)
                .map(|s| {
                    let arg = match &s["arg"] {
                        Value::Null | Value::Bool(true) => String::new(),
                        Value::String(x) => x.clone(),
                        other => other.to_string(),
                    };
                    json!({"i": s["i"].as_u64().unwrap_or(0), "op": clip(s["op"].as_str().unwrap_or(""), 24), "arg": clip(&mask(&arg), 120), "ok": s["ok"].as_bool() == Some(true), "msg": masked_str(&s["msg"], mask, MSG_MAX), "ms": s["ms"].as_u64()})
                })
                .collect()
        })
        .unwrap_or_default();
    let shots: Vec<Value> = r["shots"]
        .as_array()
        .map(|a| {
            a.iter()
                .take(100)
                .map(|s| json!({"name": clip(s["name"].as_str().unwrap_or(""), 80), "file": path_str(&s["file"]), "baseline": path_str(&s["baseline"]), "diff": path_str(&s["diff"]), "status": clip(s["status"].as_str().unwrap_or(""), 16), "ratio": s["ratio"].as_f64()}))
                .collect()
        })
        .unwrap_or_default();
    let crashes: Vec<Value> = r["crashes"].as_array().map(|a| a.iter().take(20).map(|c| json!({"kind": clip(c["kind"].as_str().unwrap_or(""), 32), "text": masked_str(&c["text"], mask, MSG_MAX)})).collect()).unwrap_or_default();
    let failures: Vec<Value> = r["failures"].as_array().map(|a| a.iter().take(20).map(|f| masked_str(f, mask, MSG_MAX)).collect()).unwrap_or_default();
    json!({"flow": clip(r["flow"].as_str().unwrap_or(""), 80), "name": masked_str(&r["name"], mask, 120), "ok": r["ok"].as_bool() == Some(true), "steps": steps, "shots": shots, "crashes": crashes, "failures": failures, "failShot": path_str(&r["failShot"]), "logFile": path_str(&r["logFile"])})
}

pub fn is_marked_line(line: &str) -> bool {
    if line.contains("[QA]") {
        return true;
    }
    let p: Vec<&str> = line.split_whitespace().take(5).collect();
    let lvl = |i: usize| p.get(i).is_some_and(|x| matches!(*x, "E" | "F"));
    (p.len() >= 5 && p[0].contains('-') && lvl(4)) || (p.len() >= 4 && p[0].contains('.') && !p[0].contains('-') && lvl(3))
}

pub fn log_marks(text: &str, mask: &dyn Fn(&str) -> String) -> Vec<String> {
    let hits: Vec<&str> = text.lines().filter(|l| is_marked_line(l)).collect();
    hits[hits.len().saturating_sub(LOG_MARKS_MAX)..].iter().map(|l| clip(&mask(l.trim()), 240)).collect()
}

pub fn prune(mut marked: Vec<String>, keep: usize) -> Vec<String> {
    marked.sort();
    marked.reverse();
    marked.into_iter().skip(keep).collect()
}

fn cell(s: &str) -> String {
    s.replace('|', "\\|").replace(['\n', '\r'], " ")
}

pub fn qa_md(stamp: &str, device: &str, flows: &[Value]) -> String {
    let pass = flows.iter().filter(|f| f["ok"].as_bool() == Some(true)).count();
    let mut out = vec![format!("# QA {stamp}"), String::new(), format!("- Device: {}", cell(device)), format!("- Result: {pass}/{} pass", flows.len()), String::new(), "| Flow | Result | Failures |".into(), "|---|---|---|".into()];
    for f in flows {
        let fails: Vec<&str> = f["failures"].as_array().map(|a| a.iter().filter_map(Value::as_str).collect()).unwrap_or_default();
        let fails = if fails.is_empty() { "-".to_string() } else { cell(&fails.join("; ")) };
        out.push(format!("| {} | {} | {} |", cell(f["flow"].as_str().unwrap_or("")), if f["ok"].as_bool() == Some(true) { "PASS" } else { "FAIL" }, fails));
    }
    for f in flows {
        out.push(String::new());
        out.push(format!("## {}", cell(f["flow"].as_str().unwrap_or(""))));
        out.push(String::new());
        out.push("| # | Step | OK | Note |".into());
        out.push("|---|---|---|---|".into());
        for s in f["steps"].as_array().into_iter().flatten() {
            let arg = s["arg"].as_str().filter(|a| !a.is_empty()).map(|a| format!(" `{}`", cell(a))).unwrap_or_default();
            out.push(format!("| {} | {}{} | {} | {} |", s["i"], cell(s["op"].as_str().unwrap_or("")), arg, if s["ok"].as_bool() == Some(true) { "ok" } else { "**fail**" }, cell(s["msg"].as_str().unwrap_or(""))));
        }
        let shots: Vec<&Value> = f["shots"].as_array().into_iter().flatten().collect();
        if !shots.is_empty() {
            out.push(String::new());
            for s in shots {
                let ratio = s["ratio"].as_f64().map(|r| format!(" {:.2}%", r * 100.0)).unwrap_or_default();
                let diff = s["diff"].as_str().map(|d| format!(", diff `{d}`")).unwrap_or_default();
                out.push(format!("- shot `{}`: {}{}{}", cell(s["name"].as_str().unwrap_or("")), cell(s["status"].as_str().unwrap_or("")), ratio, diff));
            }
        }
        if let Some(f) = f["failShot"].as_str() {
            out.push(format!("- fail shot `{f}`"));
        }
        for c in f["crashes"].as_array().into_iter().flatten() {
            out.push(format!("- crash [{}] {}", cell(c["kind"].as_str().unwrap_or("")), cell(c["text"].as_str().unwrap_or(""))));
        }
    }
    out.join("\n") + "\n"
}

pub fn is_day(s: &str) -> bool {
    crate::errseen::day_ok(s)
}
