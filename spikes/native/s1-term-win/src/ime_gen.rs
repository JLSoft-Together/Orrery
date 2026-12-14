use crate::ime::line_edit;
use serde_json::{json, Value};
use std::path::Path;

struct Gen {
    ops: Vec<Value>,
    bytes: Vec<u8>,
    shown: Vec<char>,
    clipboard: bool,
}

impl Gen {
    fn key(&mut self, vk: u16, byte: Option<u8>) {
        self.ops.push(json!({ "op": "key", "vk": vk }));
        self.bytes.extend(byte);
    }

    fn chr(&mut self, s: &str) {
        self.ops.push(json!({ "op": "char", "text": s }));
        self.bytes.extend_from_slice(s.as_bytes());
    }

    fn literal(&mut self, text: &str) {
        for c in text.chars() {
            self.chr(&c.to_string());
        }
    }

    fn rewrite(&mut self, text: &str) {
        let new: Vec<char> = text.chars().collect();
        let common = self.shown.iter().zip(&new).take_while(|(a, b)| a == b).count();
        let removed = self.shown.len() - common;
        let added: String = new[common..].iter().collect();
        if removed == 0 && added.chars().count() == 1 {
            self.literal(&added);
        } else {
            for _ in 0..removed {
                self.key(8, Some(0x7f));
            }
            if self.clipboard && !added.is_empty() {
                self.ops.push(json!({ "op": "paste", "text": added }));
                self.bytes.extend_from_slice(added.as_bytes());
            } else {
                for c in added.chars() {
                    self.chr(&c.to_string());
                }
            }
        }
        self.shown = new;
    }

    fn step(&mut self, s: &Value) {
        let text = s.get("text").and_then(Value::as_str).unwrap_or("");
        match s.get("op").and_then(Value::as_str).unwrap_or("") {
            "setMarked" => self.rewrite(text),
            "insert" => {
                if self.shown.is_empty() {
                    self.literal(text);
                } else {
                    self.rewrite(text);
                }
                self.shown.clear();
            }
            "unmark" | "blur" => self.shown.clear(),
            "command" => {
                self.shown.clear();
                match text {
                    "insertNewline:" => self.key(13, Some(b'\r')),
                    "deleteBackward:" => self.key(8, Some(0x7f)),
                    _ => {}
                }
            }
            _ => {}
        }
    }
}

pub fn generate(src: &Path, out: &Path) -> Vec<String> {
    let mut log = Vec::new();
    let _ = std::fs::create_dir_all(out);
    let mut files: Vec<_> = std::fs::read_dir(src).into_iter().flatten().flatten().map(|e| e.path()).filter(|p| p.to_string_lossy().ends_with(".ime.json")).collect();
    files.sort();
    for path in files {
        let Ok(raw) = std::fs::read(&path) else { continue };
        let Ok(v) = serde_json::from_slice::<Value>(&raw) else { continue };
        let name = v.get("name").and_then(Value::as_str).unwrap_or("?").to_owned();
        let text = v.pointer("/expect/text").and_then(Value::as_str).unwrap_or("").to_owned();
        let steps = v.get("steps").and_then(Value::as_array).cloned().unwrap_or_default();
        for (mode, clipboard) in [("sendkeys", false), ("clipboard", true)] {
            if clipboard && name.contains("corpus") {
                continue;
            }
            let mut g = Gen { ops: Vec::new(), bytes: Vec::new(), shown: Vec::new(), clipboard };
            steps.iter().for_each(|s| g.step(s));
            let terminal = String::from_utf8_lossy(&g.bytes).into_owned();
            if line_edit(&g.bytes) != text {
                log.push(format!("{name} {mode}: line_edit khac expect.text"));
            }
            let note = format!("Unikey {mode}: dan xuat tu fixture mac {name}; BS (VK_BACK) + WM_CHAR unicode" );
            let doc = json!({
                "name": format!("win-{mode}-{name}"),
                "mode": v.get("mode").cloned().unwrap_or(Value::Null),
                "source": name,
                "note": note,
                "windows": g.ops,
                "expect": { "terminal": terminal, "text": text },
            });
            let file = out.join(format!("win-{mode}-{name}.ime.json"));
            let _ = std::fs::write(&file, serde_json::to_vec(&doc).unwrap_or_default());
            log.push(format!("ok {}", file.display()));
        }
    }
    let keys = json!({
        "name": "win-keydown-translatemessage",
        "mode": "raw",
        "source": "tay",
        "note": "WM_KEYDOWN that + TranslateMessage sinh WM_CHAR: moi phim ra dung 1 lan (khong lap key_char + WM_CHAR)",
        "windows": [
            { "op": "keytext", "vk": 65, "text": "a" },
            { "op": "keytext", "vk": 66, "text": "b" },
            { "op": "keytext", "vk": 32, "text": " " },
            { "op": "keytext", "vk": 67, "text": "c" },
            { "op": "key", "vk": 13 }
        ],
        "expect": { "terminal": "ab c\r", "text": "ab c\n" },
    });
    let file = out.join("win-keydown-translatemessage.ime.json");
    let _ = std::fs::write(&file, serde_json::to_vec(&keys).unwrap_or_default());
    log.push(format!("ok {}", file.display()));
    log
}
