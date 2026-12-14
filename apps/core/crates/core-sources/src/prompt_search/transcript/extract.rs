use std::collections::HashSet;

use core_transcript::chat::{claude, codex};
use core_transcript::codex::classify::{head_types, HEAD_BYTES};
use memchr::memmem;
use serde_json::Value;

use super::snippet::{one_line, snippet_lines, window_of};
use super::{Kind, TsAgent, TS_LINE_MAX, TS_PER_SESSION};
use crate::prompt_search::nfc::fold_text;
use crate::prompt_search::scan::parse_plain;
use crate::prompt_search::text::matches_all;

const FILE_TOOLS: [&str; 5] = ["Read", "Edit", "Write", "MultiEdit", "NotebookEdit"];
const STOP_PREFIX: &str = "[Request interrupted by user";
const CODEX_WRAPPERS: [&str; 1] = ["exec"];
const PATCH_HEADS: [&str; 3] = ["Add File: ", "Update File: ", "Delete File: "];

#[derive(Debug, Clone, PartialEq)]
pub struct Hit {
    pub turn: Option<u64>,
    pub kind: Kind,
    pub lines: Vec<String>,
}

pub struct Scanner<'a> {
    agent: TsAgent,
    terms: &'a [String],
    ascii: Vec<&'a [u8]>,
    mask: &'a dyn Fn(&str) -> String,
    buf: Vec<u8>,
    seen: HashSet<(Kind, String)>,
    pub turn: Option<u64>,
    pub cwd: Option<String>,
    pub session_id: Option<String>,
    pub title: Option<String>,
    pub hits: Vec<Hit>,
}

fn has(line: &[u8], needle: &[u8]) -> bool {
    memmem::find(line, needle).is_some()
}

fn s(v: &Value) -> Option<&str> {
    v.as_str()
}

fn parse(line: &[u8]) -> Option<Value> {
    serde_json::from_slice::<Value>(line).ok().or_else(|| parse_plain(&String::from_utf8_lossy(line)))
}

fn prefilter_term(t: &str) -> bool {
    t.bytes().all(|b| b.is_ascii() && b >= 0x20 && b != b'"' && b != b'\\')
}

fn patch_paths(input: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for line in input.split('\n') {
        let Some(rest) = line.strip_suffix('\r').unwrap_or(line).strip_prefix("*** ") else { continue };
        if let Some(f) = PATCH_HEADS.iter().find_map(|p| rest.strip_prefix(p)).map(str::trim).filter(|f| !f.is_empty()) {
            if !out.iter().any(|o| o == f) {
                out.push(f.to_owned());
            }
        }
    }
    out
}

fn codex_text(content: &Value) -> String {
    content
        .as_array()
        .into_iter()
        .flatten()
        .filter(|b| matches!(s(&b["type"]), Some("output_text" | "text")))
        .filter_map(|b| s(&b["text"]))
        .collect::<Vec<_>>()
        .join("\n")
}

impl<'a> Scanner<'a> {
    pub fn new(agent: TsAgent, terms: &'a [String], mask: &'a dyn Fn(&str) -> String) -> Self {
        let ascii = terms.iter().filter(|t| prefilter_term(t)).map(|t| t.as_bytes()).collect();
        Scanner { agent, terms, ascii, mask, buf: Vec::new(), seen: HashSet::new(), turn: None, cwd: None, session_id: None, title: None, hits: Vec::new() }
    }

    pub fn full(&self) -> bool {
        self.hits.len() >= TS_PER_SESSION
    }

    pub fn feed(&mut self, off: u64, line: &[u8]) -> bool {
        match self.agent {
            TsAgent::Claude => self.feed_claude(off, line),
            TsAgent::Codex => self.feed_codex(off, line),
        }
        !self.full()
    }

    fn prefilter(&mut self, line: &[u8]) -> bool {
        if self.ascii.is_empty() {
            return true;
        }
        self.buf.clear();
        self.buf.extend(line.iter().map(u8::to_ascii_lowercase));
        self.ascii.iter().all(|t| memmem::find(&self.buf, t).is_some())
    }

    fn consider(&mut self, kind: Kind, text: &str, tool: Option<&str>) {
        if self.full() || text.trim().is_empty() || !matches_all(&fold_text(text), self.terms) {
            return;
        }
        let masked = (self.mask)(window_of(text, self.terms));
        if !matches_all(&fold_text(&masked), self.terms) {
            return;
        }
        let lines = match kind {
            Kind::Text => match snippet_lines(&masked, self.terms, TS_LINE_MAX) {
                Some(l) => l,
                None => return,
            },
            Kind::Tool => vec![one_line(&masked, self.terms, TS_LINE_MAX)],
            Kind::File => {
                let mut l = vec![one_line(&masked, self.terms, TS_LINE_MAX)];
                if let Some(t) = tool {
                    l.push(one_line(t, self.terms, TS_LINE_MAX));
                }
                l
            }
        };
        if lines.is_empty() || !self.seen.insert((kind, lines[0].clone())) {
            return;
        }
        self.hits.push(Hit { turn: self.turn, kind, lines });
    }

    fn take_cwd(&mut self, rec: &Value) {
        if self.cwd.is_none() {
            if let Some(c) = s(&rec["cwd"]).filter(|c| !c.is_empty()) {
                self.cwd = Some(c.to_owned());
            }
        }
    }

    fn feed_claude(&mut self, off: u64, line: &[u8]) {
        if has(line, b"\"type\":\"assistant\"") {
            if self.prefilter(line) {
                if let Some(rec) = parse(line) {
                    self.claude_assistant(&rec);
                }
            }
            return;
        }
        if has(line, b"\"type\":\"custom-title\"") || has(line, b"\"type\":\"ai-title\"") {
            let Some(rec) = parse(line) else { return };
            let t = s(&rec["customTitle"]).filter(|_| s(&rec["type"]) == Some("custom-title")).or_else(|| s(&rec["aiTitle"]).filter(|_| s(&rec["type"]) == Some("ai-title")));
            if let Some(t) = t {
                if s(&rec["type"]) == Some("custom-title") || self.title.is_none() {
                    self.title = Some(t.to_owned());
                }
            }
            return;
        }
        if !has(line, b"\"type\":\"user\"") || has(line, b"\"tool_result\"") || has(line, b"\"isMeta\":true") {
            return;
        }
        let Some(rec) = parse(line) else { return };
        if s(&rec["type"]) != Some("user") || rec["isSidechain"] == Value::Bool(true) {
            return;
        }
        self.take_cwd(&rec);
        if rec["isCompactSummary"] == Value::Bool(true) || rec["isVisibleInTranscriptOnly"] == Value::Bool(true) {
            return;
        }
        if claude::prompt_text(&rec["message"]["content"]).is_some_and(|t| !t.starts_with(STOP_PREFIX)) {
            self.turn = Some(off);
        }
    }

    fn claude_assistant(&mut self, rec: &Value) {
        if s(&rec["type"]) != Some("assistant") || rec["isSidechain"] == Value::Bool(true) {
            return;
        }
        self.take_cwd(rec);
        let msg = &rec["message"];
        if rec["isApiErrorMessage"] == Value::Bool(true) || s(&msg["model"]) == Some("<synthetic>") {
            return;
        }
        for block in msg["content"].as_array().into_iter().flatten() {
            match s(&block["type"]) {
                Some("text") => {
                    if let Some(t) = s(&block["text"]) {
                        self.consider(Kind::Text, t, None);
                    }
                }
                Some("tool_use") => {
                    let Some(name) = s(&block["name"]) else { continue };
                    self.consider(Kind::Tool, name, None);
                    if FILE_TOOLS.contains(&name) {
                        let input = &block["input"];
                        if let Some(p) = s(&input["file_path"]).or_else(|| s(&input["notebook_path"])) {
                            self.consider(Kind::File, p, Some(name));
                        }
                    }
                }
                _ => {}
            }
        }
    }

    fn feed_codex(&mut self, off: u64, line: &[u8]) {
        let head = &line[..line.len().min(HEAD_BYTES)];
        let Some((top, sub)) = head_types(head) else { return };
        match (top, sub) {
            (b"session_meta", _) => {
                let Some(rec) = parse(line) else { return };
                let p = &rec["payload"];
                if self.session_id.is_none() {
                    self.session_id = s(&p["id"]).map(str::to_owned);
                }
                self.take_cwd(p);
            }
            (b"response_item", Some(b"message")) => {
                if has(line, b"\"role\":\"user\"") {
                    let Some(rec) = parse(line) else { return };
                    let p = &rec["payload"];
                    if s(&p["role"]) == Some("user") && codex::prompt_text(&p["content"]).is_some() {
                        self.turn = Some(off);
                    }
                } else if has(line, b"\"role\":\"assistant\"") && self.prefilter(line) {
                    let Some(rec) = parse(line) else { return };
                    let p = &rec["payload"];
                    if s(&p["role"]) == Some("assistant") {
                        let text = codex_text(&p["content"]);
                        self.consider(Kind::Text, &text, None);
                    }
                }
            }
            (b"response_item", Some(kind @ (b"function_call" | b"custom_tool_call"))) => {
                if !self.prefilter(line) {
                    return;
                }
                let Some(rec) = parse(line) else { return };
                let p = &rec["payload"];
                let Some(name) = s(&p["name"]) else { return };
                if kind == b"custom_tool_call" && CODEX_WRAPPERS.contains(&name) {
                    return;
                }
                self.consider(Kind::Tool, name, None);
                if name == "apply_patch" {
                    let input = s(&p["input"]).map(str::to_owned).or_else(|| serde_json::from_str::<Value>(s(&p["arguments"])?).ok().and_then(|a| s(&a["input"]).map(str::to_owned)));
                    for path in patch_paths(&input.unwrap_or_default()) {
                        self.consider(Kind::File, &path, Some(name));
                    }
                }
            }
            (b"event_msg", Some(b"item_completed")) => {
                if !has(line, b"\"FileChange\"") || !self.prefilter(line) {
                    return;
                }
                let Some(rec) = parse(line) else { return };
                let item = &rec["payload"]["item"];
                if s(&item["type"]) != Some("FileChange") {
                    return;
                }
                let paths: Vec<String> = item["changes"].as_object().map(|c| c.keys().cloned().collect()).unwrap_or_default();
                for path in paths {
                    self.consider(Kind::File, &path, Some("apply_patch"));
                }
            }
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn patch_paths_reads_heads_once() {
        let p = "*** Begin Patch\n*** Update File: src/a.rs\n@@\n-x\n+y\n*** Add File: b.ts\r\n+z\n*** Update File: src/a.rs\n*** End Patch";
        assert_eq!(patch_paths(p), vec!["src/a.rs".to_owned(), "b.ts".to_owned()]);
    }

    #[test]
    fn prefilter_terms_skip_quotes_and_non_ascii() {
        assert!(prefilter_term("paywall"));
        assert!(!prefilter_term("a\"b"));
        assert!(!prefilter_term("thanh-toán"));
    }
}
