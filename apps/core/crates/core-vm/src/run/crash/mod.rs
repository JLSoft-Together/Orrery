mod files;
mod parse;
mod prompt;
pub mod redact;

use std::collections::HashMap;

use serde::{Deserialize, Serialize};

pub use files::{file_index, frame_file, FileIndex};
pub use parse::{crash_blocks, BEFORE_LINES};
pub use prompt::{crash_clock, crash_prompt, OwnFrame, PROMPT_FRAMES, PROMPT_MAX};
pub use redact::{redact_line, sanitize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LogLine {
    pub stream: String,
    pub text: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub level: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tag: Option<String>,
    pub at: i64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CrashFrame {
    pub raw: String,
    pub lang: String,
    pub symbol: String,
    pub file: String,
    pub line: i64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub col: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pkg_path: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dart_package: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CrashCause {
    pub exception: String,
    pub message: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CrashBlock {
    pub kind: String,
    pub at: i64,
    pub exception: String,
    pub message: String,
    pub causes: Vec<CrashCause>,
    pub frames: Vec<CrashFrame>,
    pub lines: Vec<String>,
    pub before: Vec<String>,
    pub key: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CrashGroup {
    pub key: String,
    pub block: CrashBlock,
    pub count: u32,
    pub first_at: i64,
}

pub fn group_crashes(blocks: &[CrashBlock]) -> Vec<CrashGroup> {
    let mut groups: Vec<CrashGroup> = Vec::new();
    let mut seen: HashMap<&str, usize> = HashMap::new();
    for b in blocks {
        match seen.get(b.key.as_str()) {
            Some(i) => {
                groups[*i].block = b.clone();
                groups[*i].count += 1;
            }
            None => {
                seen.insert(&b.key, groups.len());
                groups.push(CrashGroup { key: b.key.clone(), block: b.clone(), count: 1, first_at: b.at });
            }
        }
    }
    groups.sort_by_key(|g| std::cmp::Reverse(g.block.at));
    groups
}
