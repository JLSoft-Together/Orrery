use serde::Serialize;
use serde_json::Value;

use crate::js::cut_utf16;

pub const HOVER_DELAY_MS: u64 = 400;
pub const HOVER_GRACE_MS: u64 = 250;
pub const WINDOW_ROWS: usize = 8;
const LINE_CHARS: usize = 160;
const SECRET_DIRS: [&str; 3] = [".ssh", ".aws", ".gnupg"];
const SECRET_EXACT: [&str; 7] = [".envrc", ".npmrc", ".netrc", ".pypirc", "key.properties", "local.properties", "google-services.json"];
const SECRET_EXT: [&str; 13] = [".pem", ".key", ".p12", ".pfx", ".jks", ".keystore", ".mobileprovision", ".secret", ".secrets", ".gpg", ".asc", ".kdbx", ".secrets"];

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct PreviewRow {
    pub n: usize,
    pub text: String,
    pub hit: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum GitPill {
    Modified,
    New,
    Clean,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Unavailable {
    Secret,
    TooLarge,
    Other,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct PreviewPlacement {
    pub left: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub top: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bottom: Option<f64>,
}

fn parts(path: &str) -> Vec<&str> {
    path.split(['\\', '/']).filter(|s| !s.is_empty()).collect()
}

fn no_end(s: &str) -> bool {
    !s.chars().any(|c| matches!(c, '\n' | '\r' | '\u{2028}' | '\u{2029}'))
}

fn secret_name(name: &str) -> bool {
    let n = name.to_lowercase();
    if n == ".env" || (n.starts_with(".env.") && no_end(&n)) {
        return true;
    }
    if SECRET_EXACT.contains(&n.as_str()) || n == "googleservice-info.plist" {
        return true;
    }
    if ["id_rsa", "id_dsa", "id_ecdsa", "id_ed25519"].iter().any(|p| n == *p || n.strip_prefix(p) == Some(".pub")) {
        return true;
    }
    for base in ["credentials", "secrets", "secret"] {
        if n == base || (n.strip_prefix(base).is_some_and(|r| r.starts_with('.')) && no_end(&n)) {
            return true;
        }
    }
    SECRET_EXT.iter().any(|e| n.ends_with(e)) && no_end(&n)
}

pub fn is_secret_path(path: &str) -> bool {
    let segs = parts(path);
    let name = segs.last().copied().unwrap_or("");
    let template = matches!(name.to_lowercase().strip_prefix(".env.").unwrap_or(""), "example" | "sample" | "template");
    if secret_name(name) && !template {
        return true;
    }
    segs.iter().take(segs.len().saturating_sub(1)).any(|s| SECRET_DIRS.contains(&s.to_lowercase().as_str()))
}

pub fn file_label(path: &str) -> String {
    parts(path).last().map_or_else(|| path.to_string(), |s| (*s).to_string())
}

pub fn window_start(total: usize, line: Option<f64>, size: usize) -> usize {
    if total <= size {
        return 1;
    }
    let Some(line) = line.filter(|l| *l != 0.0 && !l.is_nan() && *l >= 1.0) else { return 1 };
    let target = line.min(total as f64);
    let start = target - ((size as f64 - 1.0) / 2.0).floor();
    start.min((total - size + 1) as f64).max(1.0) as usize
}

pub fn line_window(text: &str, line: Option<f64>, size: usize) -> Vec<PreviewRow> {
    let mut lines: Vec<&str> = Vec::new();
    let mut rest = text;
    loop {
        match rest.find(['\r', '\n']) {
            Some(i) => {
                lines.push(&rest[..i]);
                let skip = if rest[i..].starts_with("\r\n") { 2 } else { 1 };
                rest = &rest[i + skip..];
            }
            None => {
                lines.push(rest);
                break;
            }
        }
    }
    if lines.len() > 1 && lines.last() == Some(&"") {
        lines.pop();
    }
    let start = window_start(lines.len(), line, size);
    let mut rows = Vec::new();
    let mut n = start;
    while n < start + size && n <= lines.len() {
        let raw = lines[n - 1].replace('\t', "  ");
        let cut = if raw.encode_utf16().count() > LINE_CHARS { format!("{}...", cut_utf16(&raw, LINE_CHARS)) } else { raw };
        rows.push(PreviewRow { n, text: cut, hit: line == Some(n as f64) });
        n += 1;
    }
    rows
}

pub fn git_pill(res: &Value) -> Option<GitPill> {
    if res.get("ok") != Some(&Value::Bool(true)) {
        return None;
    }
    match res.get("kind").and_then(Value::as_str) {
        None => Some(GitPill::Clean),
        Some("untracked" | "added") => Some(GitPill::New),
        Some(_) => Some(GitPill::Modified),
    }
}

pub fn unavailable_of(view: Option<&Value>) -> Option<Unavailable> {
    let Some(view) = view.filter(|v| !v.is_null()) else { return Some(Unavailable::Other) };
    match view.get("kind").and_then(Value::as_str) {
        Some("text") => None,
        Some("too-large") => Some(Unavailable::TooLarge),
        _ => Some(Unavailable::Other),
    }
}

pub fn place_popover(x: f64, y: f64, vw: f64, vh: f64, width: f64) -> PreviewPlacement {
    let left = 8f64.max(x.min(vw - width - 8.0));
    if y > vh * 0.6 {
        PreviewPlacement { left, top: None, bottom: Some(8f64.max(vh - y + 14.0)) }
    } else {
        PreviewPlacement { left, top: Some(y + 16.0), bottom: None }
    }
}
