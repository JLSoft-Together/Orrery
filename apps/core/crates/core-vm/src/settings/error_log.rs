use serde::Serialize;

use super::bug_report::is_noise;
use crate::js::cut_utf16;

pub const MAX_ENTRIES: usize = 300;
pub const MAX_MESSAGE: usize = 2000;
pub const MAX_STACK_LINES: usize = 15;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ErrorEntry {
    pub at: String,
    pub kind: String,
    pub message: String,
    pub stack: Vec<String>,
}

fn utf16_len(s: &str) -> usize {
    s.chars().map(char::len_utf16).sum()
}

fn clip(text: &str, max: usize) -> String {
    if utf16_len(text) > max {
        format!("{}…", cut_utf16(text, max))
    } else {
        text.to_string()
    }
}

pub fn stack_lines(raw: &str, message: &str) -> Vec<String> {
    let lines: Vec<&str> = raw.split('\n').map(crate::js::js_trim).filter(|l| !l.is_empty()).collect();
    let first = message.split('\n').next().unwrap_or("");
    let head = cut_utf16(first, 40);
    let body = match lines.first() {
        Some(l0) if !first.is_empty() && l0.contains(head) => &lines[1..],
        _ => &lines[..],
    };
    body.iter().take(MAX_STACK_LINES).map(|l| clip(l, 300)).collect()
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ErrorLog {
    entries: Vec<ErrorEntry>,
}

impl ErrorLog {
    pub fn record(&mut self, at: &str, kind: &str, message: &str, stack: &[String]) {
        if is_noise(message, &stack.join("\n")) {
            return;
        }
        self.entries.push(ErrorEntry { at: at.to_string(), kind: kind.to_string(), message: clip(message, MAX_MESSAGE), stack: stack.iter().take(MAX_STACK_LINES).cloned().collect() });
        if self.entries.len() > MAX_ENTRIES {
            let cut = self.entries.len() - MAX_ENTRIES;
            self.entries.drain(..cut);
        }
    }

    pub fn clear(&mut self) {
        self.entries.clear();
    }

    pub fn count(&self) -> usize {
        self.entries.len()
    }

    pub fn entries(&self) -> &[ErrorEntry] {
        &self.entries
    }

    pub fn text(&self) -> String {
        self.entries
            .iter()
            .map(|e| std::iter::once(format!("{} [{}] {}", e.at, e.kind, e.message)).chain(e.stack.iter().map(|l| format!("    {l}"))).collect::<Vec<_>>().join("\n"))
            .collect::<Vec<_>>()
            .join("\n")
    }
}
