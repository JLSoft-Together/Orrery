use super::crash_sig::{group, head_line, top_lines, Crash};
use serde_json::{json, Value};

pub const SEG_S: u64 = 180;
pub const SEGS_MAX: usize = 10;
pub const SEG_BIT_RATE: u64 = 4_000_000;
pub const LOG_LINES_MAX: usize = 60_000;
pub const MARKS_MAX: usize = 100;
pub const NOTE_MAX: usize = 2000;
pub const LIVE_MAX: usize = 2;

pub fn seg_name(ts: u64, n: usize) -> String {
    format!("orrery-case-{ts}-{n}")
}

pub fn seg_remote(ts: u64, n: usize) -> String {
    format!("/sdcard/{}.mp4", seg_name(ts, n))
}

pub fn seg_args(ts: u64, n: usize) -> Vec<String> {
    vec!["screenrecord".into(), "--time-limit".into(), SEG_S.to_string(), "--bit-rate".into(), SEG_BIT_RATE.to_string(), seg_remote(ts, n)]
}

pub fn stop_args(ts: u64) -> Vec<String> {
    vec!["pkill".into(), "-INT".into(), "-f".into(), format!("orrery-case-{ts}-")]
}

pub fn clean_args(ts: u64) -> Vec<String> {
    vec!["rm".into(), "-f".into(), format!("/sdcard/orrery-case-{ts}-*.mp4")]
}

pub fn logcat_args() -> Vec<String> {
    vec!["logcat".into(), "-v".into(), "threadtime".into(), "-T".into(), "1".into()]
}

pub fn version_of(dumpsys: &str) -> (Option<String>, Option<String>) {
    let mut name = None;
    let mut code = None;
    for l in dumpsys.lines() {
        let t = l.trim();
        if name.is_none() {
            if let Some(v) = t.strip_prefix("versionName=") {
                name = Some(v.split_whitespace().next().unwrap_or("").to_string()).filter(|s| !s.is_empty());
            }
        }
        if code.is_none() {
            if let Some(v) = t.strip_prefix("versionCode=") {
                code = Some(v.split_whitespace().next().unwrap_or("").to_string()).filter(|s| !s.is_empty());
            }
        }
    }
    (name, code)
}

pub fn clean_note(raw: &str) -> String {
    let t: String = raw.chars().filter(|c| !c.is_control() || *c == '\n').take(NOTE_MAX).collect();
    t.trim().to_string()
}

pub fn crash_items(list: &[Crash], package: &str, start: i64, mask: &dyn Fn(&str) -> String) -> Vec<Value> {
    group(list)
        .into_iter()
        .map(|(c, count, first)| {
            let times: Vec<i64> = list.iter().filter(|x| x.key == c.key).map(|x| (x.at - start).max(0)).take(50).collect();
            let own = c.package.as_deref().map(|p| p == package);
            json!({"key": c.key, "kind": c.kind, "exception": mask(&c.exception), "head": mask(&head_line(&c)), "top": top_lines(&c, 3).iter().map(|l| mask(l)).collect::<Vec<_>>(), "count": count, "firstMs": (first - start).max(0), "times": times, "own": own, "lines": c.lines.iter().take(40).map(|l| mask(l)).collect::<Vec<_>>()})
        })
        .collect()
}

pub fn timeline(duration: i64, marks: &[Value], crashes: &[Value]) -> Vec<Value> {
    let mut out: Vec<Value> = Vec::new();
    for m in marks {
        if let Some(at) = m["ms"].as_i64() {
            out.push(json!({"type": "mark", "ms": at.clamp(0, duration.max(0)), "label": m["note"]}));
        }
    }
    for c in crashes {
        for t in c["times"].as_array().into_iter().flatten().filter_map(Value::as_i64) {
            out.push(json!({"type": "crash", "ms": t.clamp(0, duration.max(0)), "label": c["exception"], "key": c["key"]}));
        }
    }
    out.sort_by_key(|v| v["ms"].as_i64().unwrap_or(0));
    out
}

fn clock(ms: i64) -> String {
    let s = ms.max(0) / 1000;
    format!("{:02}:{:02}", s / 60, s % 60)
}

fn cell(s: &str) -> String {
    s.replace('|', "\\|").replace(['\n', '\r'], " ")
}

pub fn case_md(c: &Value) -> String {
    let s = |k: &str| c[k].as_str().unwrap_or("").to_string();
    let dur = c["durationMs"].as_i64().unwrap_or(0);
    let mut out = vec![format!("# QA case {}", s("stamp")), String::new()];
    out.push(format!("- App: {}", cell(&s("package"))));
    let build = match (c["build"]["versionName"].as_str(), c["build"]["versionCode"].as_str()) {
        (Some(n), Some(code)) => format!("{n} ({code})"),
        (Some(n), None) => n.to_string(),
        _ => "-".into(),
    };
    out.push(format!("- Build: {}", cell(&build)));
    let dev = &c["device"];
    let android = dev["android"].as_str().map(|a| format!(", Android {a}")).unwrap_or_default();
    out.push(format!("- Device: {}{}{}", cell(dev["label"].as_str().unwrap_or("")), dev["model"].as_str().map(|m| format!(" ({})", cell(m))).unwrap_or_default(), android));
    out.push(format!("- Duration: {}", clock(dur)));
    match &c["jank"] {
        Value::Object(j) => out.push(format!("- Jank: {} / {} frames ({}%)", j.get("janky").cloned().unwrap_or(Value::Null), j.get("total").cloned().unwrap_or(Value::Null), j.get("jankyPct").cloned().unwrap_or(Value::Null))),
        _ => out.push("- Jank: no data".into()),
    }
    let videos: Vec<&str> = c["videos"].as_array().into_iter().flatten().filter_map(Value::as_str).collect();
    out.push(format!("- Video: {}", if videos.is_empty() { "-".to_string() } else { videos.iter().map(|v| format!("`{v}`")).collect::<Vec<_>>().join(", ") }));
    out.push(format!("- Log (secrets masked): `{}`{}", s("logFile"), if c["logTruncated"].as_bool() == Some(true) { ", oldest lines dropped" } else { "" }));
    let note = s("note");
    if !note.is_empty() {
        out.push(String::new());
        out.push("## Note".into());
        out.push(String::new());
        out.push(note);
    }
    out.push(String::new());
    out.push("## Timeline".into());
    out.push(String::new());
    let tl = c["timeline"].as_array().cloned().unwrap_or_default();
    if tl.is_empty() {
        out.push("- No marks or crashes".into());
    }
    for t in &tl {
        let kind = if t["type"].as_str() == Some("crash") { "crash" } else { "mark" };
        out.push(format!("- {} {} {}", clock(t["ms"].as_i64().unwrap_or(0)), kind, cell(t["label"].as_str().unwrap_or(""))));
    }
    let crashes = c["crashes"].as_array().cloned().unwrap_or_default();
    out.push(String::new());
    out.push("## Crashes".into());
    out.push(String::new());
    if crashes.is_empty() {
        out.push("- None".into());
    }
    for x in &crashes {
        out.push(format!("### {} x{} ({})", cell(x["exception"].as_str().unwrap_or("")), x["count"], x["kind"].as_str().unwrap_or("")));
        out.push(String::new());
        out.push("```".into());
        for l in x["lines"].as_array().into_iter().flatten().filter_map(Value::as_str).take(20) {
            out.push(l.replace("```", "'''"));
        }
        out.push("```".into());
        out.push(String::new());
    }
    out.join("\n").trim_end().to_string() + "\n"
}
