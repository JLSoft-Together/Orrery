use super::channels::{bool_of, list_of, str_of};
use serde_json::Value;
use std::collections::BTreeMap;

pub const PERM_RULES_MAX: usize = 20;
const SHELLS: [&str; 2] = ["Bash", "PowerShell"];
const NO_BARE: [&str; 3] = ["Bash", "PowerShell", "WebFetch"];
const SHELL_META: [char; 10] = [';', '&', '|', '`', '$', '<', '>', '\n', '\\', '"'];
const RISKY: [&str; 37] = [
    "rm",
    "rmdir",
    "del",
    "sudo",
    "su",
    "doas",
    "chmod",
    "chown",
    "curl",
    "wget",
    "ssh",
    "scp",
    "sh",
    "bash",
    "zsh",
    "pwsh",
    "powershell",
    "cmd",
    "eval",
    "exec",
    "xargs",
    "env",
    "node",
    "python",
    "python3",
    "npx",
    "dd",
    "mkfs",
    "format",
    "kill",
    "pkill",
    "shutdown",
    "reboot",
    "Remove-Item",
    "Invoke-Expression",
    "iex",
    "'",
];
const RISKY_GIT: [&str; 8] = ["push", "reset", "clean", "rebase", "filter-branch", "checkout --", "restore", "branch -D"];

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PermRule {
    pub tool: String,
    pub content: Option<String>,
}

pub fn parse_rule(rule: &str) -> Option<PermRule> {
    let r = rule.trim();
    let (tool, content) = match r.find('(') {
        Some(open) => {
            let inner = r[open + 1..].strip_suffix(')')?;
            if inner.is_empty() || inner.len() > 200 || inner.contains(['(', ')', '\r', '\n']) {
                return None;
            }
            (&r[..open], Some(inner.trim().to_owned()))
        }
        None => (r, None),
    };
    let mut chars = tool.chars();
    let ok = chars.next().is_some_and(|c| c.is_ascii_alphabetic()) && tool.len() <= 128 && chars.all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-');
    ok.then(|| PermRule { tool: tool.to_owned(), content })
}

pub fn is_risky(rule: &str) -> bool {
    let Some(r) = parse_rule(rule) else { return true };
    let c = r.content.as_deref();
    if c.is_some_and(|c| c.chars().all(|ch| matches!(ch, '*' | ':' | ' ' | '\t'))) {
        return true;
    }
    if !SHELLS.contains(&r.tool.as_str()) {
        return matches!(c, Some("**" | "/**" | "//**"));
    }
    let Some(c) = c else { return true };
    if c.contains(SHELL_META) || c.contains('\'') {
        return true;
    }
    let first = c.split([' ', ':']).next().unwrap_or("");
    let git = c
        .strip_prefix("git ")
        .map(str::trim_start)
        .is_some_and(|rest| RISKY_GIT.iter().any(|g| rest == *g || rest.starts_with(&format!("{g} ")) || rest.starts_with(&format!("{g}:"))));
    RISKY.contains(&first) || RISKY.iter().any(|r| r.eq_ignore_ascii_case(first)) || git
}

fn prefix_of(c: &str) -> &str {
    c.strip_suffix(":*").or_else(|| c.strip_suffix(" *")).unwrap_or(c).trim()
}

pub fn covered(rule: &str, allow: &[String]) -> bool {
    let Some(r) = parse_rule(rule) else { return false };
    allow.iter().filter_map(|a| parse_rule(a)).filter(|e| e.tool == r.tool).any(|e| match (&e.content, &r.content) {
        (None, _) => true,
        (Some(a), Some(b)) if a == b => true,
        (Some(a), Some(b)) if SHELLS.contains(&r.tool.as_str()) && (a.ends_with(":*") || a.ends_with(" *")) => {
            let (p, mine) = (prefix_of(a), prefix_of(b));
            !p.is_empty() && (mine == p || mine.starts_with(&format!("{p} ")))
        }
        _ => false,
    })
}

#[derive(Clone, Debug, PartialEq)]
pub struct PermAsk {
    pub at: String,
    pub tool: String,
    pub rules: Vec<String>,
    pub prefix: Option<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Coverage {
    Shared,
    Local,
    Denied,
}

#[derive(Clone, Debug, PartialEq)]
pub struct PermAdvice {
    pub key: String,
    pub tool: String,
    pub rule: Option<String>,
    pub count: usize,
    pub last_at: String,
    pub risky: bool,
    pub covered: Option<Coverage>,
}

impl PermAdvice {
    pub fn tickable(&self) -> bool {
        self.rule.is_some() && !self.risky && self.covered.is_none()
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct PermData {
    pub root: String,
    pub asks: Vec<PermAsk>,
    pub shared: (Vec<String>, Vec<String>),
    pub local: (Vec<String>, Vec<String>),
    pub error: Option<String>,
}

fn strings(v: &Value, key: &str) -> Vec<String> {
    list_of(v, key).iter().filter_map(Value::as_str).map(str::to_owned).collect()
}

pub fn parse_read(v: &Value) -> PermData {
    if !bool_of(v, "ok") {
        return PermData { error: Some(str_of(v, "error").unwrap_or("failed").to_owned()), ..Default::default() };
    }
    let asks = list_of(v, "asks")
        .iter()
        .map(|a| PermAsk {
            at: str_of(a, "at").unwrap_or("").to_owned(),
            tool: str_of(a, "tool").unwrap_or("").to_owned(),
            rules: strings(a, "rules"),
            prefix: str_of(a, "prefix").map(str::to_owned),
        })
        .filter(|a| !a.tool.is_empty())
        .collect();
    let set = |k: &str| (strings(&v[k], "allow"), strings(&v[k], "deny"));
    PermData { root: str_of(v, "root").unwrap_or("").to_owned(), asks, shared: set("shared"), local: set("local"), error: None }
}

pub fn suggest_for(a: &PermAsk) -> Option<String> {
    if let Some(r) = a.rules.first() {
        return Some(r.clone());
    }
    if SHELLS.contains(&a.tool.as_str()) {
        return a.prefix.as_ref().map(|p| format!("{}({p}:*)", a.tool));
    }
    (!NO_BARE.contains(&a.tool.as_str()) && parse_rule(&a.tool).is_some()).then(|| a.tool.clone())
}

fn coverage(rule: &str, d: &PermData) -> Option<Coverage> {
    if d.shared.1.iter().chain(&d.local.1).any(|r| r == rule) {
        Some(Coverage::Denied)
    } else if covered(rule, &d.shared.0) {
        Some(Coverage::Shared)
    } else if covered(rule, &d.local.0) {
        Some(Coverage::Local)
    } else {
        None
    }
}

pub fn advise(d: &PermData) -> Vec<PermAdvice> {
    let mut map: BTreeMap<String, PermAdvice> = BTreeMap::new();
    for a in &d.asks {
        let rule = suggest_for(a);
        let key = rule.clone().unwrap_or_else(|| format!("tool:{}", a.tool));
        if let Some(hit) = map.get_mut(&key) {
            hit.count += 1;
            if a.at > hit.last_at {
                hit.last_at.clone_from(&a.at);
            }
            continue;
        }
        let risky = rule.as_deref().is_some_and(is_risky);
        let cov = rule.as_deref().and_then(|r| coverage(r, d));
        map.insert(key.clone(), PermAdvice { key, tool: a.tool.clone(), rule, count: 1, last_at: a.at.clone(), risky, covered: cov });
    }
    let mut v: Vec<PermAdvice> = map.into_values().collect();
    v.sort_by(|x, y| y.count.cmp(&x.count).then_with(|| y.last_at.cmp(&x.last_at)));
    v
}

pub fn edited_rule(text: &str) -> Result<String, &'static str> {
    let r = parse_rule(text).ok_or("invalid")?;
    let rule = match r.content {
        Some(c) => format!("{}({c})", r.tool),
        None => r.tool,
    };
    if is_risky(&rule) { Err("risky") } else { Ok(rule) }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn risky_rules_match_shared_rules() {
        assert!(is_risky("Bash"));
        assert!(is_risky("Bash(rm -rf:*)"));
        assert!(is_risky("Bash(git push:*)"));
        assert!(is_risky("Bash(ls; rm x)"));
        assert!(is_risky("Read(**)"));
        assert!(is_risky("Edit(*)"));
        assert!(!is_risky("Bash(npm test:*)"));
        assert!(!is_risky("Bash(git status:*)"));
        assert!(!is_risky("Read"));
        assert!(is_risky("not a rule!"));
    }

    #[test]
    fn coverage_accepts_bare_tool_and_shorter_prefix() {
        let allow = vec!["Bash(npm:*)".to_owned(), "Read".to_owned()];
        assert!(covered("Bash(npm test:*)", &allow));
        assert!(covered("Read(src/**)", &allow));
        assert!(!covered("Bash(cargo test:*)", &allow));
    }

    #[test]
    fn advice_groups_sorts_and_marks_tickable() {
        let v = json!({ "ok": true, "root": "/r", "asks": [
            { "at": "1", "tool": "Bash", "rules": [], "prefix": "npm test" },
            { "at": "2", "tool": "Bash", "rules": [], "prefix": "npm test" },
            { "at": "3", "tool": "Bash", "rules": [], "prefix": "rm" },
            { "at": "4", "tool": "WebFetch", "rules": [] },
            { "at": "5", "tool": "Read", "rules": [] }
        ], "shared": { "allow": ["Read"], "deny": [] }, "local": { "allow": [], "deny": [] } });
        let adv = advise(&parse_read(&v));
        assert_eq!(adv[0].rule.as_deref(), Some("Bash(npm test:*)"));
        assert_eq!(adv[0].count, 2);
        assert!(adv[0].tickable());
        let rm = adv.iter().find(|a| a.rule.as_deref() == Some("Bash(rm:*)")).unwrap();
        assert!(rm.risky && !rm.tickable());
        let web = adv.iter().find(|a| a.tool == "WebFetch").unwrap();
        assert!(web.rule.is_none());
        let read = adv.iter().find(|a| a.tool == "Read").unwrap();
        assert_eq!(read.covered, Some(Coverage::Shared));
        assert_eq!(parse_read(&json!({ "ok": false, "error": "denied" })).error.as_deref(), Some("denied"));
    }

    #[test]
    fn edited_rule_validates() {
        assert_eq!(edited_rule(" Bash(cargo test:*) "), Ok("Bash(cargo test:*)".to_owned()));
        assert_eq!(edited_rule("Bash(rm:*)"), Err("risky"));
        assert_eq!(edited_rule("(x)"), Err("invalid"));
    }
}
