#![allow(dead_code)]
use serde_json::{json, Value};
use term_core::problems::Problem;
use term_core::search::{Hit, PaneResult, PaneStatus, TermDump, TermRow};

pub fn load(name: &str) -> Value {
    let path = format!("{}/tests/fixtures/golden/{name}", env!("CARGO_MANIFEST_DIR"));
    serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap()
}

pub fn strings(v: &Value) -> Vec<String> {
    v.as_array().unwrap().iter().map(|s| s.as_str().unwrap().to_string()).collect()
}

pub fn problem_json(p: &Problem) -> Value {
    json!({"file": p.file, "line": p.line, "col": p.col, "message": p.message, "severity": p.severity.as_str()})
}

pub fn dump_of(v: &Value) -> TermDump {
    TermDump {
        rows: v["rows"]
            .as_array()
            .unwrap()
            .iter()
            .map(|r| TermRow { text: r["text"].as_str().unwrap().to_string(), wrapped: r["wrapped"].as_bool().unwrap() })
            .collect(),
        first_row: v["firstRow"].as_i64().unwrap(),
        cols: v["cols"].as_u64().unwrap() as usize,
    }
}

pub fn hit_json(h: &Hit) -> Value {
    json!({
        "row": h.row, "col": h.col, "len": h.len, "before": h.before, "after": h.after, "text": h.text,
        "ranges": h.ranges.iter().map(|r| json!({"start": r.start, "len": r.len})).collect::<Vec<_>>(),
        "count": h.count,
    })
}

pub fn pane_json(p: &PaneResult) -> Value {
    json!({
        "key": p.key,
        "status": if p.status == PaneStatus::Ok { "ok" } else { "unloaded" },
        "hits": p.hits.iter().map(hit_json).collect::<Vec<_>>(),
        "count": p.count,
        "more": p.more,
    })
}
