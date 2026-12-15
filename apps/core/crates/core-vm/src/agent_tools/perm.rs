use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use super::perm_rule::{is_risky_perm_rule, is_shell, parse_perm_rule, perm_rule_covered};
use crate::collate::locale_compare;

const NO_BARE: [&str; 3] = ["Bash", "PowerShell", "WebFetch"];

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PermAsk {
    pub at: String,
    pub tool: String,
    #[serde(default)]
    pub rules: Vec<String>,
    #[serde(default)]
    pub prefix: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct PermRuleSet {
    #[serde(default)]
    pub allow: Vec<String>,
    #[serde(default)]
    pub deny: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Coverage {
    Shared,
    Local,
    Denied,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PermAdvice {
    pub key: String,
    pub tool: String,
    pub rule: Option<String>,
    pub count: u32,
    pub last_at: String,
    pub risky: bool,
    pub covered: Option<Coverage>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum EditedRule {
    Rule { rule: String },
    Error { error: String },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DeniedTool {
    pub tool: String,
    pub sessions: u32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DeniedSummary {
    pub total: f64,
    pub tools: Vec<DeniedTool>,
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DeniedSession {
    #[serde(default)]
    pub cwd: Option<String>,
    #[serde(default)]
    pub denied_count: Option<f64>,
    #[serde(default)]
    pub denied_tools: Option<Vec<String>>,
}

pub fn suggest_for(ask: &PermAsk) -> Option<String> {
    if let Some(r) = ask.rules.first().filter(|r| !r.is_empty()) {
        return Some(r.clone());
    }
    if is_shell(&ask.tool) {
        return ask.prefix.as_deref().filter(|p| !p.is_empty()).map(|p| format!("{}({p}:*)", ask.tool));
    }
    if NO_BARE.contains(&ask.tool.as_str()) || parse_perm_rule(&ask.tool).is_none() {
        return None;
    }
    Some(ask.tool.clone())
}

fn coverage(rule: &str, shared: &PermRuleSet, local: &PermRuleSet) -> Option<Coverage> {
    if shared.deny.iter().any(|d| d == rule) || local.deny.iter().any(|d| d == rule) {
        return Some(Coverage::Denied);
    }
    if perm_rule_covered(rule, &shared.allow) {
        return Some(Coverage::Shared);
    }
    if perm_rule_covered(rule, &local.allow) {
        return Some(Coverage::Local);
    }
    None
}

fn utf16_gt(a: &str, b: &str) -> bool {
    a.encode_utf16().cmp(b.encode_utf16()) == std::cmp::Ordering::Greater
}

pub fn advise_rules(asks: &[PermAsk], shared: &PermRuleSet, local: &PermRuleSet) -> Vec<PermAdvice> {
    let mut out: Vec<PermAdvice> = Vec::new();
    for a in asks {
        let rule = suggest_for(a);
        let key = rule.clone().unwrap_or_else(|| format!("tool:{}", a.tool));
        if let Some(hit) = out.iter_mut().find(|x| x.key == key) {
            hit.count += 1;
            if utf16_gt(&a.at, &hit.last_at) {
                hit.last_at = a.at.clone();
            }
            continue;
        }
        let risky = rule.as_deref().is_some_and(is_risky_perm_rule);
        let covered = rule.as_deref().and_then(|r| coverage(r, shared, local));
        out.push(PermAdvice { key, tool: a.tool.clone(), rule, count: 1, last_at: a.at.clone(), risky, covered });
    }
    out.sort_by(|x, y| y.count.cmp(&x.count).then_with(|| locale_compare(&y.last_at, &x.last_at)));
    out
}

pub fn tickable(a: &PermAdvice) -> bool {
    a.rule.as_deref().is_some_and(|r| !r.is_empty()) && !a.risky && a.covered.is_none()
}

pub fn edited_rule(text: &str) -> EditedRule {
    let Some(r) = parse_perm_rule(text) else { return EditedRule::Error { error: "invalid".into() } };
    let rule = r.text();
    if is_risky_perm_rule(&rule) {
        EditedRule::Error { error: "risky".into() }
    } else {
        EditedRule::Rule { rule }
    }
}

pub fn denied_tools(sessions: &[DeniedSession], inside: &dyn Fn(&str) -> bool) -> DeniedSummary {
    let mut total = 0.0;
    let mut order: Vec<String> = Vec::new();
    let mut tools: BTreeMap<String, u32> = BTreeMap::new();
    for s in sessions {
        let Some(cwd) = s.cwd.as_deref().filter(|c| !c.is_empty()) else { continue };
        if !inside(cwd) {
            continue;
        }
        let Some(n) = s.denied_count.filter(|n| *n != 0.0 && !n.is_nan()) else { continue };
        total += n;
        let mut seen: Vec<&String> = Vec::new();
        for t in s.denied_tools.iter().flatten() {
            if seen.contains(&t) {
                continue;
            }
            seen.push(t);
            let e = tools.entry(t.clone()).or_insert_with(|| {
                order.push(t.clone());
                0
            });
            *e += 1;
        }
    }
    let mut list: Vec<DeniedTool> = order.into_iter().map(|tool| DeniedTool { sessions: tools[&tool], tool }).collect();
    list.sort_by(|a, b| b.sessions.cmp(&a.sessions).then_with(|| locale_compare(&a.tool, &b.tool)));
    DeniedSummary { total, tools: list }
}
