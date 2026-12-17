use super::exec::{exec_git, ExecOpts};
use crate::claude::mask::named_secrets;
use core_transcript::mask::find_tokens;
use regex::Regex;
use serde_json::{json, Value};
use std::path::Path;
use std::sync::OnceLock;
use std::time::Duration;

mod blobs;
mod run;
mod walk;

pub use run::{scan_push, scan_push_strict, scan_staged, scan_staged_strict};
pub use walk::scan_diff;

const MAX_DIFF: usize = 16 * 1024 * 1024;
const MAX_HITS: usize = 200;
const MAX_COMMITS: usize = 200;
const MAX_ALLOW: u64 = 64 * 1024;
const SCAN_BUDGET: Duration = Duration::from_secs(20);
pub const ALLOW_FILE: &str = ".orrery-secret-allow";
const INLINE_ALLOW: &str = "orrery-secret-allow";
const MASK: &str = "••••";
const PLACEHOLDERS: [&str; 14] = ["example", "xxx", "changeme", "change_me", "placeholder", "your_", "your-", "yourkey", "dummy", "redacted", "sample", "****", "...", "fake"];
const CONFIG_EXT: [&str; 10] = [".properties", ".ini", ".cfg", ".conf", ".toml", ".yaml", ".yml", ".json", ".xml", ".plist"];
const CONFIG_NAMES: [&str; 4] = [".npmrc", ".pypirc", ".netrc", ".git-credentials"];
const TEMPLATE_SUFFIX: [&str; 5] = [".example", ".sample", ".template", ".dist", ".defaults"];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Finding {
    pub kind: &'static str,
    pub masked: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Hit {
    pub path: String,
    pub line: u32,
    pub kind: &'static str,
    pub masked: String,
    pub commit: Option<String>,
}

#[derive(Debug, Default, PartialEq, Eq)]
pub struct Scan {
    pub hits: Vec<Hit>,
    pub skipped: Vec<String>,
    pub truncated: bool,
    pub commits: usize,
    pub binary: Vec<walk::Blob>,
    pub reread: usize,
}

#[derive(Debug, Default)]
pub struct Allow {
    texts: Vec<String>,
    paths: Vec<String>,
}

impl Allow {
    pub fn parse(text: &str) -> Self {
        let mut a = Allow::default();
        for raw in text.lines() {
            let line = raw.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            match line.strip_prefix("path:") {
                Some(p) => a.paths.push(p.trim().replace('\\', "/")),
                None => a.texts.push(line.to_owned()),
            }
        }
        a
    }

    pub fn load(root: &str) -> Self {
        let file = Path::new(root).join(ALLOW_FILE);
        match std::fs::metadata(&file) {
            Ok(m) if m.is_file() && m.len() <= MAX_ALLOW => Allow::parse(&std::fs::read_to_string(&file).unwrap_or_default()),
            _ => Allow::default(),
        }
    }

    pub fn load_at(root: &str, rev: &str) -> Self {
        let res = exec_git(Path::new(root), &["cat-file", "blob", &format!("{rev}:{ALLOW_FILE}")], &ExecOpts::timeout(10_000).with_max(MAX_ALLOW as usize));
        if res.ok() && !res.truncated {
            Allow::parse(&res.stdout)
        } else {
            Allow::default()
        }
    }

    fn path_allowed(&self, path: &str) -> bool {
        self.paths.iter().any(|p| match p.strip_prefix('*') {
            Some(suffix) => path.ends_with(suffix),
            None if p.ends_with('/') => path.starts_with(p.as_str()),
            None => path == p,
        })
    }

    fn line_allowed(&self, line: &str, strict: bool) -> bool {
        (!strict && line.contains(INLINE_ALLOW)) || self.texts.iter().any(|t| line.contains(t.as_str()))
    }
}

fn base_name(path: &str) -> &str {
    path.rsplit('/').next().unwrap_or(path)
}

fn is_template(path: &str) -> bool {
    let b = base_name(path).to_ascii_lowercase();
    TEMPLATE_SUFFIX.iter().any(|s| b.ends_with(s))
}

fn is_env(path: &str) -> bool {
    let b = base_name(path).to_ascii_lowercase();
    b == ".env" || b.starts_with(".env.") || b.ends_with(".env")
}

fn is_config(path: &str) -> bool {
    let b = base_name(path).to_ascii_lowercase();
    CONFIG_NAMES.contains(&b.as_str()) || CONFIG_EXT.iter().any(|e| b.ends_with(e))
}

fn is_placeholder(value: &str) -> bool {
    let lower = value.to_ascii_lowercase();
    if PLACEHOLDERS.iter().any(|p| lower.contains(p)) || lower.starts_with('<') {
        return true;
    }
    let mut seen: Vec<char> = value.chars().collect();
    seen.sort_unstable();
    seen.dedup();
    seen.len() < 5
}

fn unquote(v: &str) -> (&str, bool) {
    let quoted = v.len() >= 2 && ((v.starts_with('"') && v.ends_with('"')) || (v.starts_with('\'') && v.ends_with('\'')));
    if quoted {
        (&v[1..v.len() - 1], true)
    } else {
        (v, false)
    }
}

fn is_reference(v: &str) -> bool {
    let lower = v.to_ascii_lowercase();
    v.starts_with(['$', '%', '{', '[', '/', '.', '@', '&', '*'])
        || v.contains('(')
        || lower.starts_with("http")
        || lower.contains("process.env")
        || lower.contains("os.environ")
        || lower.contains("getenv")
        || matches!(lower.as_str(), "true" | "false" | "null" | "none" | "nil" | "undefined")
}

fn strong(v: &str) -> bool {
    let digit = v.chars().any(|c| c.is_ascii_digit());
    let upper = v.chars().any(|c| c.is_ascii_uppercase());
    let lower = v.chars().any(|c| c.is_ascii_lowercase());
    digit && (upper || lower) && ((upper && lower) || v.chars().count() >= 20)
}

fn named_kind(path: &str, value: &str) -> Option<&'static str> {
    let (v, quoted) = unquote(value.trim());
    let n = v.chars().count();
    if v.is_empty() || v.chars().any(char::is_whitespace) || is_reference(v) || is_placeholder(v) {
        return None;
    }
    if is_env(path) {
        return (n >= 8 && !v.chars().all(|c| c.is_ascii_digit())).then_some("env");
    }
    if is_config(path) || quoted {
        return (n >= 12 && strong(v)).then_some("assignment");
    }
    None
}

fn cloudflare(line: &str) -> Vec<Finding> {
    let mut out = Vec::new();
    let mut rest = line;
    while let Some(at) = rest.find("cfut_") {
        let before_ok = rest[..at].chars().last().is_none_or(|c| !(c.is_ascii_alphanumeric() || c == '_'));
        let tail = &rest[at + 5..];
        let body: String = tail.chars().take_while(|c| c.is_ascii_alphanumeric() || *c == '_' || *c == '-').collect();
        if before_ok && body.len() >= 16 && !is_placeholder(&body) {
            out.push(Finding { kind: "cloudflare", masked: format!("cfut_{MASK}") });
        }
        rest = &tail[body.len()..];
    }
    out
}

fn maybe_secret(line: &str) -> bool {
    static HINT: OnceLock<Regex> = OnceLock::new();
    let words = "token|secret|passw|pwd|api_?key|access_?key|private[_ ]?key|auth|credential|cookie|session";
    HINT.get_or_init(|| Regex::new(&format!(r"(?i){words}|(?-iu:\b(?:sk-|gh[pousr]_|github_pat_|AKIA|xox[bp]-|cfut_))")).expect("regex")).is_match(line)
}

pub fn scan_line(path: &str, line: &str) -> Vec<Finding> {
    let mut out: Vec<Finding> = Vec::new();
    if !maybe_secret(line) {
        return out;
    }
    if line.contains("-----BEGIN") && line.contains("PRIVATE KEY-----") {
        out.push(Finding { kind: "private-key", masked: format!("-----BEGIN PRIVATE KEY----- {MASK}") });
    }
    for t in find_tokens(line) {
        let body = &t.value[t.prefix.len()..];
        if !is_placeholder(body) {
            out.push(Finding { kind: t.kind, masked: format!("{}{MASK}", t.prefix) });
        }
    }
    out.extend(cloudflare(line));
    if out.is_empty() {
        for (name, value) in named_secrets(line) {
            if let Some(kind) = named_kind(path, &value) {
                out.push(Finding { kind, masked: format!("{name}={MASK}") });
            }
        }
    }
    out
}

pub fn report(s: &Scan, truncated: bool) -> Value {
    let hits: Vec<Value> = s
        .hits
        .iter()
        .map(|h| {
            let mut v = json!({"path": h.path, "line": h.line, "kind": h.kind, "masked": h.masked});
            if let Some(c) = &h.commit {
                v["commit"] = json!(c);
            }
            v
        })
        .collect();
    let mut out = json!({"ok": true, "hits": hits, "skipped": s.skipped, "truncated": truncated || s.truncated});
    if s.commits > 0 {
        out["scanned"] = json!(s.commits);
    }
    out
}

pub fn blocked(scan: &Value) -> Option<Value> {
    if scan["ok"] != json!(true) {
        return Some(json!({"ok": false, "error": "secrets", "hits": [], "scanError": scan["error"].clone()}));
    }
    let hits = scan["hits"].as_array().filter(|h| !h.is_empty());
    if hits.is_none() && scan["truncated"] != json!(true) {
        return None;
    }
    let mut out = json!({"ok": false, "error": "secrets", "hits": hits.cloned().unwrap_or_default(), "skipped": scan["skipped"].clone(), "truncated": scan["truncated"].clone()});
    if hits.is_none() {
        out["scanError"] = json!("partial");
    }
    if let Some(n) = scan.get("scanned") {
        out["scanned"] = n.clone();
    }
    Some(out)
}

#[cfg(test)]
#[path = "secrets_tests.rs"]
mod tests;

pub fn hide(text: &str) -> String {
    let named = named_secrets(text).into_iter().map(|(_, v)| v).filter(|v| v.chars().count() >= 8);
    let mut out = text.to_owned();
    for v in find_tokens(text).into_iter().map(|t| t.value).chain(named) {
        out = out.replace(&v, MASK);
    }
    out
}

#[cfg(test)]
#[path = "secrets_miss_tests.rs"]
mod miss_tests;
