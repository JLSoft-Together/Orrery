use serde::{Deserialize, Serialize};

use super::clean::is_agent_session_id;
use crate::entities::dir_key;

pub const LAUNCH_AGENTS: [&str; 4] = ["claude", "codex", "deepseek", "shell"];

pub fn launch_agents(deepseek: bool) -> Vec<&'static str> {
    LAUNCH_AGENTS.into_iter().filter(|p| *p != "deepseek" || deepseek).collect()
}

pub fn step_index(at: i64, step: i64, len: i64) -> i64 {
    if len <= 0 { -1 } else { (at + step).rem_euclid(len) }
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct LaunchTerm {
    pub id: String,
    pub cwd: Option<String>,
    pub alias: Option<String>,
    pub provider: Option<String>,
    pub ended_at: Option<String>,
    pub claude_session_id: Option<String>,
    pub codex_session_id: Option<String>,
    pub deepseek_session_id: Option<String>,
}

impl LaunchTerm {
    fn provider(&self) -> &str {
        self.provider.as_deref().unwrap_or("claude")
    }

    fn session_id(&self) -> Option<&str> {
        match self.provider.as_deref() {
            Some("deepseek") => self.deepseek_session_id.as_deref(),
            Some("codex") => self.codex_session_id.as_deref(),
            _ => self.claude_session_id.as_deref(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ResumeItem {
    pub id: String,
    pub terminal_id: String,
    pub name: String,
    pub cwd: String,
    pub ended_at: String,
}

fn within(cwd: &str, dir: &str) -> bool {
    let c = dir_key(cwd);
    let d = dir_key(dir);
    c == d || c.starts_with(&format!("{d}\\"))
}

fn base_of(path: &str) -> String {
    path.split(['\\', '/']).rfind(|p| !p.is_empty()).unwrap_or(path).to_string()
}

pub fn launch_resumables(list: &[LaunchTerm], dir: Option<&str>, preset: &str, open_ids: &[String], max: usize) -> Vec<ResumeItem> {
    let Some(dir) = dir.filter(|d| !d.is_empty()) else { return Vec::new() };
    if preset == "shell" {
        return Vec::new();
    }
    let mut ok: Vec<&LaunchTerm> = list
        .iter()
        .filter(|t| {
            t.ended_at.as_deref().is_some_and(|e| !e.is_empty())
                && t.cwd.as_deref().is_some_and(|c| !c.is_empty())
                && t.provider() == preset
                && !open_ids.contains(&t.id)
                && t.session_id().is_some_and(is_agent_session_id)
                && within(t.cwd.as_deref().unwrap_or(""), dir)
        })
        .collect();
    ok.sort_by(|a, b| crate::collate::locale_compare(b.ended_at.as_deref().unwrap_or(""), a.ended_at.as_deref().unwrap_or("")));
    let mut seen: Vec<&str> = Vec::new();
    let mut out = Vec::new();
    for t in ok {
        let id = t.session_id().unwrap_or("");
        if seen.contains(&id) {
            continue;
        }
        seen.push(id);
        if out.len() < max {
            let cwd = t.cwd.clone().unwrap_or_default();
            out.push(ResumeItem { id: id.to_string(), terminal_id: t.id.clone(), name: t.alias.clone().filter(|a| !a.is_empty()).unwrap_or_else(|| base_of(&cwd)), cwd, ended_at: t.ended_at.clone().unwrap_or_default() });
        }
    }
    out
}
