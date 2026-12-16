#![allow(dead_code)]

use serde_json::Value;
use std::path::PathBuf;
use term_core::{ModelConfig, Platform, TermModel};

pub fn fixtures() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../core/crates/term-core/tests/fixtures")
}

pub fn names() -> Vec<String> {
    let mut v: Vec<String> = std::fs::read_dir(fixtures().join("bytes"))
        .expect("fixtures dir")
        .filter_map(|e| {
            let p = e.ok()?.path();
            if p.extension()? != "bin" {
                return None;
            }
            Some(p.file_stem()?.to_string_lossy().into_owned())
        })
        .collect();
    v.sort();
    v
}

pub fn replay(name: &str) -> TermModel {
    let dir = fixtures().join("bytes");
    let bytes = std::fs::read(dir.join(format!("{name}.bin"))).expect("bin");
    let meta: Value = serde_json::from_str(&std::fs::read_to_string(dir.join(format!("{name}.json"))).expect("json")).expect("meta");
    let num = |v: &Value, k: &str| v[k].as_u64().unwrap_or(0);
    let mut m = TermModel::new(ModelConfig { cols: num(&meta, "cols") as u16, rows: num(&meta, "rows") as u16, scrollback: num(&meta, "scrollback") as usize, platform: Platform::Windows });
    let mut pos = 0usize;
    for s in meta["steps"].as_array().into_iter().flatten() {
        if s["op"] == "feed" {
            let to = num(s, "to") as usize;
            m.feed(&bytes[pos..to]);
            pos = to;
        } else {
            m.resize(num(s, "cols") as u16, num(s, "rows") as u16);
        }
    }
    m
}
