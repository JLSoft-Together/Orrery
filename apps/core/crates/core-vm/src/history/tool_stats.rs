use std::collections::BTreeSet;

use core_store::extra::{ToolStatEntry, ToolStats};
use serde::{Deserialize, Serialize};

use crate::collate::locale_compare;

pub const TOP_ROWS: usize = 8;
pub const STAT_GROUPS: [&str; 4] = ["tools", "skills", "agents", "mcp"];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum UnusedKind {
    Mcp,
    Skill,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum UnusedScope {
    User,
    Project,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct UnusedItem {
    pub kind: UnusedKind,
    pub name: String,
    pub scope: UnusedScope,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct ExtConfigured {
    pub name: String,
    pub scopes: Vec<String>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct ExtSkills {
    pub user: Vec<String>,
    pub project: Vec<String>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct ExtInventory {
    pub configured: Vec<ExtConfigured>,
    pub skills: ExtSkills,
}

pub fn mcp_tool_name(server: &str) -> String {
    let mut out = String::with_capacity(server.len());
    for c in server.chars() {
        if c.is_ascii_alphanumeric() || c == '_' || c == '-' {
            out.push(c.to_ascii_lowercase());
        } else {
            out.extend(std::iter::repeat_n('_', c.len_utf16()));
        }
    }
    if server.starts_with("claude.ai ") {
        let mut collapsed = String::with_capacity(out.len());
        for c in out.chars() {
            if c != '_' || !collapsed.ends_with('_') {
                collapsed.push(c);
            }
        }
        return collapsed.trim_matches('_').to_owned();
    }
    out
}

pub fn unused_items(status: Option<&ExtInventory>, stats: Option<&ToolStats>) -> Vec<UnusedItem> {
    let (Some(status), Some(stats)) = (status, stats) else { return Vec::new() };
    let skills: BTreeSet<String> = stats.used30.skills.iter().map(|s| s.to_lowercase()).collect();
    let mcp: BTreeSet<String> = stats.used30.mcp.iter().map(|s| mcp_tool_name(s)).collect();
    let mut out: Vec<UnusedItem> = Vec::new();
    let mut seen: BTreeSet<String> = BTreeSet::new();
    let mut add_skill = |name: &str, scope: UnusedScope, out: &mut Vec<UnusedItem>| {
        let key = name.to_lowercase();
        if skills.contains(&key) || !seen.insert(key) {
            return;
        }
        out.push(UnusedItem { kind: UnusedKind::Skill, name: name.to_string(), scope });
    };
    for s in &status.skills.project {
        add_skill(s, UnusedScope::Project, &mut out);
    }
    for s in &status.skills.user {
        add_skill(s, UnusedScope::User, &mut out);
    }
    for c in &status.configured {
        if mcp.contains(&mcp_tool_name(&c.name)) {
            continue;
        }
        let scope = if c.scopes.iter().any(|s| s == "user") { UnusedScope::User } else { UnusedScope::Project };
        out.push(UnusedItem { kind: UnusedKind::Mcp, name: c.name.clone(), scope });
    }
    out.sort_by(|a, b| {
        if a.kind == b.kind {
            locale_compare(&a.name, &b.name)
        } else if a.kind == UnusedKind::Mcp {
            std::cmp::Ordering::Less
        } else {
            std::cmp::Ordering::Greater
        }
    });
    out
}

pub fn error_rate(e: &ToolStatEntry) -> Option<f64> {
    match e.errors {
        Some(errors) if e.n > 0 => Some(errors as f64 / e.n as f64),
        _ => None,
    }
}

pub fn bar_scale(n: f64, max: f64) -> f64 {
    if max > 0.0 { (n / max).max(0.02) } else { 0.0 }
}

pub fn total_calls(list: &[ToolStatEntry]) -> u64 {
    list.iter().map(|e| e.n).sum()
}
