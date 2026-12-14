#![allow(dead_code)]

use std::path::PathBuf;

pub mod cases_a;
pub mod cases_b;

pub enum Seg {
    Bytes(Vec<u8>),
    Resize(u16, u16),
}

pub struct Case {
    pub name: &'static str,
    pub cols: u16,
    pub rows: u16,
    pub scrollback: usize,
    pub preset: Option<&'static str>,
    pub segs: Vec<Seg>,
}

impl Case {
    pub fn new(name: &'static str, cols: u16, rows: u16, segs: Vec<Seg>) -> Self {
        Case { name, cols, rows, scrollback: 3000, preset: None, segs }
    }

    pub fn preset(mut self, preset: &'static str) -> Self {
        self.preset = Some(preset);
        self
    }

    pub fn scrollback(mut self, lines: usize) -> Self {
        self.scrollback = lines;
        self
    }

    pub fn bytes(&self) -> Vec<u8> {
        self.segs.iter().filter_map(|s| if let Seg::Bytes(b) = s { Some(b.clone()) } else { None }).flatten().collect()
    }

    pub fn meta(&self) -> serde_json::Value {
        let mut off = 0;
        let steps: Vec<serde_json::Value> = self
            .segs
            .iter()
            .map(|s| match s {
                Seg::Bytes(b) => {
                    off += b.len();
                    serde_json::json!({ "op": "feed", "to": off })
                }
                Seg::Resize(c, r) => serde_json::json!({ "op": "resize", "cols": c, "rows": r }),
            })
            .collect();
        serde_json::json!({
            "cols": self.cols,
            "rows": self.rows,
            "scrollback": self.scrollback,
            "preset": self.preset,
            "steps": steps,
        })
    }
}

pub fn b(text: &str) -> Seg {
    Seg::Bytes(text.as_bytes().to_vec())
}

pub fn raw(bytes: Vec<u8>) -> Seg {
    Seg::Bytes(bytes)
}

pub fn all() -> Vec<Case> {
    let mut v = cases_a::cases();
    v.extend(cases_b::cases());
    v
}

pub fn fixtures_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures")
}
