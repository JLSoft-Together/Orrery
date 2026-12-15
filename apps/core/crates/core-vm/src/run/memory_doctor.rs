use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use crate::agent_tools::ctx::display_path;
use crate::js::js_num;
use crate::remote::ser_opt_num;

pub const PROMPT_MAX: usize = 6000;

const HEAD: &str = "Clean up my Claude Code memory and CLAUDE.md files per the list below. Fix broken links and index lines, add missing MEMORY.md entries and frontmatter (name, description, type), merge or rename duplicates, update or drop stale paths, and shorten oversized files. Ask before deleting anything:";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum MemLintKind {
    BrokenLink,
    IndexMissingFile,
    NotIndexed,
    Frontmatter,
    DuplicateName,
    MissingPath,
    MissingImport,
    TooLarge,
    IndexTooLong,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MemFinding {
    pub file: String,
    pub line: i64,
    pub kind: MemLintKind,
    pub text: String,
    #[serde(default, skip_serializing_if = "Option::is_none", serialize_with = "ser_opt_num")]
    pub limit: Option<f64>,
    pub openable: bool,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FindingGroup {
    pub file: String,
    pub shown: String,
    pub openable: bool,
    pub findings: Vec<MemFinding>,
}

pub fn group_findings(findings: &[MemFinding], cwd: &str, home: Option<&str>) -> Vec<FindingGroup> {
    let mut out: Vec<FindingGroup> = Vec::new();
    for f in findings {
        let i = match out.iter().position(|g| g.file == f.file) {
            Some(i) => i,
            None => {
                out.push(FindingGroup { file: f.file.clone(), shown: display_path(&f.file, cwd, home), openable: f.openable, findings: Vec::new() });
                out.len() - 1
            }
        };
        out[i].findings.push(f.clone());
    }
    out
}

fn limit_of(f: &MemFinding) -> Option<String> {
    f.limit.filter(|l| *l != 0.0 && !l.is_nan()).map(js_num)
}

fn what(f: &MemFinding) -> String {
    let t = &f.text;
    match f.kind {
        MemLintKind::BrokenLink => format!("[[{t}]] points to no memory"),
        MemLintKind::IndexMissingFile => format!("MEMORY.md links {t}, which does not exist"),
        MemLintKind::NotIndexed => "memory file not listed in MEMORY.md".into(),
        MemLintKind::Frontmatter => format!("frontmatter missing {t}"),
        MemLintKind::DuplicateName => format!("name \"{t}\" is used by more than one memory"),
        MemLintKind::MissingPath => format!("mentions {t}, which no longer exists in the project"),
        MemLintKind::MissingImport => format!("@import target {t} does not exist"),
        MemLintKind::TooLarge => format!("{t} characters{}", limit_of(f).map_or_else(String::new, |l| format!(" (over {l})"))),
        MemLintKind::IndexTooLong => format!("{t} lines{}", limit_of(f).map_or_else(String::new, |l| format!(" (only the first {l} are loaded)"))),
    }
}

fn len16(s: &str) -> usize {
    s.encode_utf16().count()
}

pub fn doctor_prompt(findings: &[MemFinding], cwd: &str, home: Option<&str>) -> Option<String> {
    if findings.is_empty() {
        return None;
    }
    let mut lines: Vec<String> = Vec::new();
    let mut size = len16(HEAD);
    for f in findings {
        let line = format!("- {}:{} - {}", display_path(&f.file, cwd, home), f.line, what(f));
        if size + len16(&line) + 1 > PROMPT_MAX {
            lines.push(format!("- … {} more", findings.len() - lines.len()));
            break;
        }
        size += len16(&line) + 1;
        lines.push(line);
    }
    Some(format!("{HEAD}\n{}", lines.join("\n")))
}
