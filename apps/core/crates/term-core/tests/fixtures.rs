mod support;

use std::fs;
use std::path::Path;

use serde_json::Value;
use term_core::{MarkAt, ModelConfig, Platform, TermModel};

const SNAPSHOT_ROWS: usize = 40;

struct Out {
    screen: String,
    grid: Value,
    snapshot: String,
    anchors: Vec<MarkAt>,
}

fn model_for(meta: &Value) -> TermModel {
    let cols = meta["cols"].as_u64().unwrap() as u16;
    let rows = meta["rows"].as_u64().unwrap() as u16;
    let scrollback = meta["scrollback"].as_u64().unwrap() as usize;
    TermModel::new(ModelConfig { cols, rows, scrollback, platform: Platform::Windows })
}

fn run(meta: &Value, bytes: &[u8]) -> (TermModel, Vec<MarkAt>) {
    let mut m = model_for(meta);
    let mut marks = Vec::new();
    let mut pos = 0;
    for step in meta["steps"].as_array().unwrap() {
        match step["op"].as_str().unwrap() {
            "feed" => {
                let to = step["to"].as_u64().unwrap() as usize;
                marks.extend(m.feed(&bytes[pos..to]));
                pos = to;
            }
            "resize" => m.resize(step["cols"].as_u64().unwrap() as u16, step["rows"].as_u64().unwrap() as u16),
            other => panic!("op {other}"),
        }
    }
    (m, marks)
}

fn collect(meta: &Value, bytes: &[u8]) -> Out {
    let (m, anchors) = run(meta, bytes);
    Out { screen: m.screen_text(), grid: m.grid_json(), snapshot: m.snapshot_text(SNAPSHOT_ROWS), anchors }
}

fn anchors_json(marks: &[MarkAt]) -> Value {
    Value::Array(
        marks.iter().map(|a| serde_json::json!({ "mark": format!("{:?}", a.mark), "line": a.line, "col": a.col })).collect(),
    )
}

fn check(path: &Path, actual: &str, update: bool) {
    if update {
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, actual).unwrap();
        return;
    }
    let expected = fs::read_to_string(path).unwrap_or_else(|_| panic!("thiếu {}", path.display()));
    assert!(expected == actual, "lệch {}", path.display());
}

#[test]
fn every_fixture_matches_expected_output() {
    let update = std::env::var("UPDATE_EXPECT").is_ok();
    let root = support::fixtures_dir();
    let mut count = 0;
    for case in support::all() {
        let bytes = fs::read(root.join("bytes").join(format!("{}.bin", case.name))).unwrap();
        let meta: Value = serde_json::from_str(&fs::read_to_string(root.join("bytes").join(format!("{}.json", case.name))).unwrap()).unwrap();
        assert_eq!(bytes, case.bytes(), "bin lệch generator: {}", case.name);
        let out = collect(&meta, &bytes);
        let dir = root.join("expect").join(case.name);
        check(&dir.join("screen.txt"), &(out.screen + "\n"), update);
        check(&dir.join("grid.json"), &(serde_json::to_string(&out.grid).unwrap() + "\n"), update);
        check(&dir.join("snapshot.txt"), &(out.snapshot + "\n"), update);
        check(&dir.join("anchors.json"), &(serde_json::to_string(&anchors_json(&out.anchors)).unwrap() + "\n"), update);
        count += 1;
    }
    assert_eq!(count, 30);
}

#[test]
fn byte_by_byte_feeding_equals_one_shot() {
    let root = support::fixtures_dir();
    for case in support::all() {
        if case.segs.iter().any(|s| matches!(s, support::Seg::Resize(..))) {
            continue;
        }
        let bytes = fs::read(root.join("bytes").join(format!("{}.bin", case.name))).unwrap();
        let meta = case.meta();
        let mut whole = model_for(&meta);
        let whole_marks = whole.feed(&bytes);
        let mut split = model_for(&meta);
        let mut split_marks = Vec::new();
        let step = if bytes.len() > 20_000 { 7 } else { 1 };
        for chunk in bytes.chunks(step) {
            split_marks.extend(split.feed(chunk));
        }
        assert_eq!(whole.screen_text(), split.screen_text(), "{}", case.name);
        assert_eq!(whole.grid_json(), split.grid_json(), "{}", case.name);
        assert_eq!(whole.total_scrolled(), split.total_scrolled(), "{}", case.name);
        assert_eq!(whole_marks.len(), split_marks.len(), "{}", case.name);
    }
}

#[test]
fn marks_land_on_the_line_where_the_osc_ended() {
    let mut m = TermModel::new(ModelConfig { cols: 40, rows: 4, scrollback: 100, platform: Platform::Windows });
    let marks = m.feed(b"one\r\ntwo\r\n\x1b]633;A\x07$ \x1b]633;B\x07ls\r\n\x1b]633;C\x07a\r\nb\r\nc\r\n\x1b]633;D;0\x07");
    let lines: Vec<(i64, u16)> = marks.iter().map(|a| (a.line, a.col)).collect();
    assert_eq!(lines, vec![(2, 0), (2, 2), (3, 0), (6, 0)]);
    assert_eq!(m.line_text(2).as_deref(), Some("$ ls"));
}
