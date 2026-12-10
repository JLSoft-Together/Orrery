use crate::ime::line_edit;
use crate::pane::Pane;
use crate::util::lock;
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};

static REC: OnceLock<(PathBuf, Mutex<Vec<Value>>)> = OnceLock::new();

pub fn enable(path: &Path) {
    let _ = REC.set((path.to_path_buf(), Mutex::new(Vec::new())));
}

pub fn enabled() -> bool {
    REC.get().is_some()
}

pub fn push(pane: &Pane, op: Value) {
    let Some((path, ops)) = REC.get() else { return };
    let mut ops = lock(ops);
    ops.push(op);
    let tap = lock(&pane.tap).clone().unwrap_or_default();
    let name = path.file_name().map(|n| n.to_string_lossy().replace(".ime.json", "")).unwrap_or_default();
    let doc = json!({
        "name": name,
        "mode": "recorded",
        "note": "ghi tu s1-term-win --ime-record; expect = byte da gui vao PTY luc ghi",
        "windows": *ops,
        "expect": { "terminal": String::from_utf8_lossy(&tap), "text": line_edit(&tap) },
    });
    let _ = std::fs::write(path, serde_json::to_vec_pretty(&doc).unwrap_or_default());
}

pub fn key(pane: &Pane, name: &str) {
    let vk = match name {
        "backspace" => 8,
        "tab" => 9,
        "enter" => 13,
        "escape" => 27,
        "left" => 37,
        "up" => 38,
        "right" => 39,
        "down" => 40,
        "delete" => 46,
        _ => return,
    };
    push(pane, json!({ "op": "key", "vk": vk }));
}
