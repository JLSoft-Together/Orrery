use std::collections::HashMap;
use std::path::Path;

use core_store::model::{AgentRole, AgentStatus, TerminalStatus};
use core_vm::derive::groups::display_title;
use core_vm::derive::rail::{build_rail, diff_items, rail_items, repo_facts, RailCluster, RailDelta, RailItem, RailPeer, RailSession, RepoFacts, RunBadge};
use core_vm::state::MonitorState;
use core_vm::workspace::{Pane, Tab};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct RailContext {
    pub tabs: Vec<Tab>,
    pub panes: Vec<Pane>,
    pub active_key: Option<String>,
    pub labels: HashMap<String, String>,
    pub tab_titles: HashMap<String, String>,
    pub agent_labels: HashMap<String, String>,
    pub facts: HashMap<String, Option<RepoFacts>>,
    pub runs: HashMap<String, RunBadge>,
    pub peers: HashMap<String, RailPeer>,
    pub history: Vec<String>,
    pub order: Vec<String>,
    pub probe_repos: bool,
}

impl RailContext {
    pub fn parse(json: &str) -> Result<RailContext, String> {
        serde_json::from_str(json).map_err(|e| format!("rail context: {e}"))
    }
}

#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RailCheckoutHead {
    pub key: String,
    pub path: Option<String>,
    pub branch: Option<String>,
    pub worktree: bool,
    pub folder: bool,
    pub primary: bool,
    pub active: bool,
    pub items: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RailHead {
    pub key: String,
    pub name: String,
    pub root: Option<String>,
    pub live: bool,
    pub active: bool,
    pub needs: usize,
    pub failed: usize,
    pub tab_keys: Vec<String>,
    pub history: Vec<String>,
    pub checkouts: Vec<RailCheckoutHead>,
}

#[derive(Clone, Debug, PartialEq, Default)]
pub struct RailFrame {
    pub heads: Option<Vec<RailHead>>,
    pub delta: RailDelta,
}

impl RailFrame {
    pub fn is_empty(&self) -> bool {
        self.heads.is_none() && self.delta.is_empty()
    }
}

fn running_subagents(state: &MonitorState, terminal_id: &str) -> f64 {
    state.agents.values().filter(|a| a.terminal_id == terminal_id && a.role == AgentRole::Subagent && matches!(a.status, AgentStatus::Working | AgentStatus::Waiting)).count() as f64
}

pub fn session_of(state: &MonitorState, pane: &Pane) -> Option<RailSession> {
    let id = pane.terminal_id.as_deref()?;
    let s = state.terminals.get(id)?;
    if s.status == TerminalStatus::Stale {
        return None;
    }
    Some(RailSession {
        status: s.status.as_str().to_string(),
        title: display_title(s.as_ref()).to_string(),
        branch: s.git_branch.clone(),
        since: s.status_since.clone(),
        subagents: running_subagents(state, id),
    })
}

pub fn probe_facts(dir: &str) -> Option<RepoFacts> {
    let mut at = Path::new(dir);
    for _ in 0..64 {
        let git = at.join(".git");
        if git.is_dir() {
            return Some(repo_facts(&at.to_string_lossy(), true, None));
        }
        if git.is_file() {
            let text = std::fs::read_to_string(&git).ok()?;
            let gitdir = text.lines().find_map(|l| l.strip_prefix("gitdir:")).map(str::trim)?;
            let gitdir = if Path::new(gitdir).is_absolute() { Path::new(gitdir).to_path_buf() } else { at.join(gitdir) };
            let common = std::fs::read_to_string(gitdir.join("commondir"))
                .ok()
                .map(|c| {
                    let c = c.trim();
                    if Path::new(c).is_absolute() {
                        Path::new(c).to_path_buf()
                    } else {
                        gitdir.join(c)
                    }
                })
                .and_then(|p| p.canonicalize().ok());
            let common = common.map(|p| p.to_string_lossy().into_owned());
            return Some(repo_facts(&at.to_string_lossy(), true, common.as_deref()));
        }
        at = at.parent()?;
    }
    None
}

#[derive(Default)]
pub struct RailFeed {
    items: Vec<RailItem>,
    heads: Vec<RailHead>,
    probed: HashMap<String, Option<RepoFacts>>,
}

fn heads_of(clusters: &[RailCluster]) -> (Vec<RailHead>, Vec<RailItem>) {
    let mut heads = Vec::with_capacity(clusters.len());
    let mut items = Vec::new();
    for c in clusters {
        let mut checkouts = Vec::with_capacity(c.checkouts.len());
        for k in &c.checkouts {
            let list = rail_items(&k.rows, &k.groups);
            let keys = list.iter().map(|i| i.key().to_string()).collect();
            items.extend(list);
            checkouts.push(RailCheckoutHead {
                key: k.key.clone(),
                path: k.path.clone(),
                branch: k.branch.clone(),
                worktree: k.tag == Some(core_vm::derive::rail::CheckoutTag::Worktree),
                folder: k.tag == Some(core_vm::derive::rail::CheckoutTag::Folder),
                primary: k.primary,
                active: k.active,
                items: keys,
            });
        }
        heads.push(RailHead {
            key: c.key.clone(),
            name: c.name.clone(),
            root: c.root.clone(),
            live: c.live,
            active: c.active,
            needs: c.needs,
            failed: c.failed,
            tab_keys: c.tab_keys.clone(),
            history: c.history.clone(),
            checkouts,
        });
    }
    (heads, items)
}

impl RailFeed {
    pub fn reset(&mut self) {
        self.items.clear();
        self.heads.clear();
    }

    pub fn clusters(&mut self, state: &MonitorState, ctx: &RailContext) -> Vec<RailCluster> {
        for dir in ctx.panes.iter().filter_map(|p| p.work_cwd()).chain(ctx.history.iter().map(String::as_str)) {
            if ctx.probe_repos && !dir.is_empty() && !ctx.facts.contains_key(dir) && !self.probed.contains_key(dir) {
                self.probed.insert(dir.to_string(), probe_facts(dir));
            }
        }
        let probed = &self.probed;
        let session = |p: &Pane| session_of(state, p);
        let facts = |d: &str, _history: bool| ctx.facts.get(d).cloned().flatten().or_else(|| probed.get(d).cloned().flatten());
        let label = |p: &Pane| ctx.labels.get(&p.key).cloned().unwrap_or_else(|| p.title.clone().unwrap_or_else(|| p.preset.clone()));
        let tab_title = |t: &Tab| ctx.tab_titles.get(&t.key).cloned().unwrap_or_else(|| t.name.clone().unwrap_or_default());
        let agent_label = |p: &str| ctx.agent_labels.get(p).cloned().unwrap_or_else(|| p.to_string());
        let run = |p: &Pane| ctx.runs.get(&p.key).copied();
        let peer = |p: &Pane| ctx.peers.get(&p.key).cloned();
        let has_titles = !ctx.tab_titles.is_empty();
        let input = core_vm::derive::rail::RailInput {
            tabs: &ctx.tabs,
            panes: &ctx.panes,
            active_key: ctx.active_key.as_deref(),
            session_of: &session,
            facts_of: &facts,
            label_of: &label,
            tab_title_of: if has_titles { Some(&tab_title) } else { None },
            agent_label: &agent_label,
            run_of: Some(&run),
            peer_of: Some(&peer),
            history: &ctx.history,
            order: &ctx.order,
        };
        build_rail(&input)
    }

    pub fn update(&mut self, state: &MonitorState, ctx: Option<&RailContext>) -> RailFrame {
        let clusters = ctx.map(|c| self.clusters(state, c)).unwrap_or_default();
        self.update_clusters(&clusters)
    }

    pub fn update_clusters(&mut self, clusters: &[RailCluster]) -> RailFrame {
        let (heads, items) = heads_of(clusters);
        let delta = diff_items(&self.items, &items);
        let heads_out = (heads != self.heads).then(|| heads.clone());
        self.items = items;
        self.heads = heads;
        RailFrame { heads: heads_out, delta }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use core_vm::state::MonitorState;
    use serde_json::json;

    fn ctx() -> RailContext {
        let v = json!({
            "tabs": [{ "key": "t1", "root": { "pane": "p1" }, "focus": "p1" }],
            "panes": [{ "key": "p1", "preset": "claude", "cwd": "/w/app", "terminalId": "term-1", "state": "running" }],
            "activeKey": "p1",
            "labels": { "p1": "Claude" },
            "facts": { "/w/app": { "key": "repo:/w/app", "top": "/w/app", "main": "/w/app", "repo": true } }
        });
        serde_json::from_value(v).unwrap()
    }

    #[test]
    fn a_layout_becomes_heads_and_a_row_delta_then_nothing_when_unchanged() {
        let state = MonitorState::default();
        let mut feed = RailFeed::default();
        let c = ctx();
        let first = feed.update(&state, Some(&c));
        let heads = first.heads.clone().unwrap();
        assert_eq!(heads.len(), 1);
        assert_eq!(heads[0].key, "repo:/w/app");
        assert_eq!(first.delta.upserted.len(), 1);
        assert_eq!(heads[0].checkouts[0].items, vec![first.delta.upserted[0].key().to_string()]);
        let again = feed.update(&state, Some(&c));
        assert!(again.is_empty());
        let gone = feed.update(&state, None);
        assert_eq!(gone.delta.removed.len(), 1);
        assert_eq!(gone.heads, Some(Vec::new()));
    }

    #[test]
    fn a_live_terminal_fills_the_row_session() {
        let pane: Pane = serde_json::from_value(json!({ "key": "p1", "preset": "claude", "terminalId": "t", "state": "running" })).unwrap();
        let state = MonitorState::default();
        assert!(session_of(&state, &pane).is_none());
    }

    #[test]
    fn probing_finds_a_plain_repo_and_a_worktree() {
        let dir = crate::config::test_temp_dir().join(format!("rail-probe-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let main = dir.join("main");
        std::fs::create_dir_all(main.join(".git").join("worktrees").join("wt")).unwrap();
        std::fs::create_dir_all(main.join("src")).unwrap();
        let wt = dir.join("wt");
        std::fs::create_dir_all(&wt).unwrap();
        let gitdir = main.join(".git").join("worktrees").join("wt");
        std::fs::write(wt.join(".git"), format!("gitdir: {}\n", gitdir.display())).unwrap();
        std::fs::write(gitdir.join("commondir"), "../..\n").unwrap();
        let f = probe_facts(&main.join("src").to_string_lossy()).unwrap();
        assert!(f.repo && f.top.ends_with("main"));
        let w = probe_facts(&wt.to_string_lossy()).unwrap();
        assert!(w.repo && w.top.ends_with("wt"));
        assert!(w.main.as_deref().is_some_and(|m| m.ends_with("main")), "{w:?}");
        let _ = std::fs::remove_dir_all(dir);
    }
}
