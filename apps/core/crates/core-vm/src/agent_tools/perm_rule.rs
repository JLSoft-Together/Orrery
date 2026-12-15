use std::sync::OnceLock;

use crate::js::{js_space, js_trim};
use crate::js_re::Re;

const SHELL_TOOLS: [&str; 2] = ["Bash", "PowerShell"];
const RISKY_COMMANDS: [&str; 36] = [
    "rm", "rmdir", "del", "sudo", "su", "doas", "chmod", "chown", "curl", "wget", "ssh", "scp", "sh", "bash", "zsh", "pwsh", "powershell", "cmd", "eval", "exec", "xargs", "env", "node", "python",
    "python3", "npx", "dd", "mkfs", "format", "kill", "pkill", "shutdown", "reboot", "Remove-Item", "Invoke-Expression", "iex",
];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PermRule {
    pub tool: String,
    pub content: Option<String>,
}

impl PermRule {
    pub fn text(&self) -> String {
        match &self.content {
            None => self.tool.clone(),
            Some(c) => format!("{}({c})", self.tool),
        }
    }
}

pub fn is_shell(tool: &str) -> bool {
    SHELL_TOOLS.contains(&tool)
}

fn risky_git() -> &'static Re {
    static R: OnceLock<Re> = OnceLock::new();
    R.get_or_init(|| Re::new(r"^git\s+(?:push|reset|clean|rebase|filter-branch|checkout\s+--|restore|branch\s+-D)\b", ""))
}

fn word(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_' || c == '-'
}

pub fn parse_perm_rule(rule: &str) -> Option<PermRule> {
    let s = js_trim(rule);
    let first = s.chars().next()?;
    if !first.is_ascii_alphabetic() {
        return None;
    }
    let end = s.find(|c: char| !word(c)).unwrap_or(s.len());
    if end > 128 {
        return None;
    }
    let tool = &s[..end];
    let rest = &s[end..];
    if rest.is_empty() {
        return Some(PermRule { tool: tool.to_string(), content: None });
    }
    let inner = rest.strip_prefix('(')?.strip_suffix(')')?;
    let units = inner.encode_utf16().count();
    if !(1..=200).contains(&units) || inner.contains(['(', ')', '\r', '\n']) {
        return None;
    }
    Some(PermRule { tool: tool.to_string(), content: Some(js_trim(inner).to_string()) })
}

pub fn is_risky_perm_rule(rule: &str) -> bool {
    let Some(r) = parse_perm_rule(rule) else { return true };
    let c = r.content.as_deref();
    if c.is_some_and(|c| c.chars().all(|ch| ch == '*' || ch == ':' || js_space(ch))) {
        return true;
    }
    if !is_shell(&r.tool) {
        return matches!(c, Some("**" | "/**" | "//**"));
    }
    let Some(c) = c else { return true };
    if c.contains([';', '&', '|', '`', '$', '<', '>', '\n', '\\', '"', '\'']) {
        return true;
    }
    let first = c.split(|ch: char| js_space(ch) || ch == ':').next().unwrap_or("");
    let lower = first.to_lowercase();
    RISKY_COMMANDS.contains(&first) || RISKY_COMMANDS.contains(&lower.as_str()) || risky_git().is_match(c)
}

fn star_tail(c: &str) -> Option<usize> {
    if let Some(head) = c.strip_suffix(":*") {
        return Some(head.len());
    }
    let head = c.strip_suffix('*')?;
    let trimmed = head.trim_end_matches(js_space);
    (trimmed.len() < head.len()).then_some(trimmed.len())
}

fn prefix_of(c: &str) -> String {
    let cut = star_tail(c).map_or(c, |n| &c[..n]);
    js_trim(cut).to_string()
}

pub fn perm_rule_covered(rule: &str, allow: &[String]) -> bool {
    let Some(r) = parse_perm_rule(rule) else { return false };
    for a in allow {
        let Some(e) = parse_perm_rule(a) else { continue };
        if e.tool != r.tool {
            continue;
        }
        if e.content.is_none() || e.content == r.content {
            return true;
        }
        let (Some(ec), Some(rc)) = (e.content.as_deref(), r.content.as_deref()) else { continue };
        if is_shell(&r.tool) && !rc.is_empty() && star_tail(ec).is_some() {
            let p = prefix_of(ec);
            let mine = prefix_of(rc);
            if !p.is_empty() && (mine == p || mine.starts_with(&format!("{p} "))) {
                return true;
            }
        }
    }
    false
}
