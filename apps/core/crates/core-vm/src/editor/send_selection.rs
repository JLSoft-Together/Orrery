use serde::Serialize;

use crate::entities::dir_key;
use crate::js_re::Re;
use crate::run::ui::file_mention;
use crate::text::mask_text::{mask_token, MASK};
use crate::workspace::model::{Pane, PaneState};

macro_rules! re {
    ($src:expr, $flags:expr) => {{
        static R: std::sync::OnceLock<Re> = std::sync::OnceLock::new();
        R.get_or_init(|| Re::new($src, $flags))
    }};
}

pub const SEND_MAX_LINES: usize = 200;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct SelectionSend {
    pub text: String,
    pub full: bool,
}

fn replace_all(re: &Re, text: &str, f: impl Fn(&[Option<String>]) -> String) -> String {
    let chars: Vec<char> = text.chars().collect();
    let mut out = String::new();
    let mut last = 0;
    for (at, caps) in re.find_all(text) {
        let len = caps[0].as_deref().map_or(0, |s| s.chars().count());
        out.extend(&chars[last..at]);
        out.push_str(&f(&caps));
        last = at + len;
    }
    out.extend(&chars[last..]);
    out
}

fn mask_assign(caps: &[Option<String>]) -> String {
    let head = caps[1].as_deref().unwrap_or("");
    let value = caps[2].as_deref().unwrap_or("");
    match value.chars().next() {
        Some(q @ ('"' | '\'')) => format!("{head}{q}{MASK}{q}"),
        _ if value.chars().any(|c| c.is_ascii_digit()) => format!("{head}{MASK}"),
        _ => format!("{head}{value}"),
    }
}

pub fn mask_secrets(code: &str) -> String {
    let s = mask_token(code);
    let s = replace_all(re!(r"-----BEGIN [A-Z ]*PRIVATE KEY-----[\s\S]*?(?:-----END [A-Z ]*PRIVATE KEY-----|$)", ""), &s, |_| MASK.to_string());
    let s = replace_all(re!(r"\b(?:AKIA[0-9A-Z]{16}|sk-[A-Za-z0-9_-]{20,}|xox[abprs]-[A-Za-z0-9-]{10,}|AIza[0-9A-Za-z_-]{35})\b", ""), &s, |_| MASK.to_string());
    let s = replace_all(re!(r"\b(Bearer|Basic)\s+[A-Za-z0-9._~+/=-]{8,}", "i"), &s, |c| format!("{} {MASK}", c[1].as_deref().unwrap_or("")));
    replace_all(
        re!(r#"((?:api[_-]?key|secret|token|passw(?:or)?d|passwd|private[_-]?key|access[_-]?key|credential)\w*["']?\s*[:=]\s*)("[^"\n]{4,}"|'[^'\n]{4,}'|[A-Za-z0-9+/_.~-]{12,}(?=$|[\s,;]))"#, "im"),
        &s,
        mask_assign,
    )
}

pub fn line_range(from: usize, to: usize) -> String {
    if from == to {
        from.to_string()
    } else {
        format!("{from}-{to}")
    }
}

fn fence_for(code: &str) -> String {
    let mut longest = 0;
    let mut run = 0;
    for c in code.chars() {
        if c == '`' {
            run += 1;
            longest = longest.max(run);
        } else {
            run = 0;
        }
    }
    "`".repeat(3.max(longest + 1))
}

pub struct SelectionInput<'a> {
    pub path: &'a str,
    pub cwd: Option<&'a str>,
    pub win: bool,
    pub from: usize,
    pub to: usize,
    pub code: &'a str,
    pub lang: Option<&'a str>,
}

pub fn format_selection(input: &SelectionInput) -> SelectionSend {
    let from = input.from.min(input.to);
    let to = input.from.max(input.to);
    let mention = format!("{}:{}", file_mention(input.path, input.cwd, input.win), line_range(from, to));
    if to - from + 1 > SEND_MAX_LINES {
        return SelectionSend { text: format!("{mention} "), full: false };
    }
    let normal = input.code.replace("\r\n", "\n").replace('\r', "\n");
    let code = mask_secrets(normal.trim_end_matches('\n'));
    let fence = fence_for(&code);
    SelectionSend { text: format!("{mention}\n{fence}{}\n{code}\n{fence}\n", input.lang.unwrap_or("")), full: true }
}

fn within(dir: &str, root: &str) -> bool {
    let d = dir_key(dir);
    let r = dir_key(root);
    d == r || d.starts_with(&format!("{r}\\"))
}

pub fn send_targets<'a>(panes: &'a [Pane], file_path: &str, project: Option<&str>) -> Vec<&'a Pane> {
    let mut out: Vec<&Pane> = panes
        .iter()
        .filter(|p| {
            let cwd = p.cwd.as_deref().filter(|c| !c.is_empty());
            p.is_term()
                && matches!(p.preset_now(), "claude" | "codex" | "deepseek")
                && p.state == PaneState::Running
                && cwd.is_some_and(|c| within(file_path, c) || project.is_some_and(|pr| !pr.is_empty() && within(c, pr)))
        })
        .collect();
    out.sort_by(|a, b| b.focused_at.unwrap_or(0.0).total_cmp(&a.focused_at.unwrap_or(0.0)));
    out
}
