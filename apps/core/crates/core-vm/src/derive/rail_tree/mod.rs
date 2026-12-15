pub mod fold;

use serde::Serialize;

use super::rail::{needs_user, project_tone, shows_checkouts, RailCheckout, RailCluster, RailRow, RailState};
use super::rail_live::compact_elapsed;
use crate::workspace::stage_list::stage_badge;
use fold::{FoldDefault, TreeFold};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum TreeKind {
    Machine,
    Project,
    Worktree,
    Session,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TreeNode {
    pub id: String,
    pub kind: TreeKind,
    pub depth: u8,
    pub label: String,
    pub expandable: bool,
    pub folded: bool,
    pub live: bool,
    pub active: bool,
    pub sessions: usize,
    pub needs: usize,
    pub failed: usize,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub state: Option<RailState>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dot: Option<&'static str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tone: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub agent: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub model: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub age: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub branch: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub path: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pane_key: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tab_key: Option<String>,
    pub focused: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct AppPage {
    pub id: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub badge: Option<usize>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RailTree {
    pub pages: Vec<AppPage>,
    pub nodes: Vec<TreeNode>,
    pub sessions: usize,
    pub needs: usize,
}

pub struct MachineInput<'a> {
    pub id: &'a str,
    pub name: &'a str,
    pub local: bool,
    pub clusters: &'a [RailCluster],
}

pub struct RailTreeInput<'a> {
    pub machines: &'a [MachineInput<'a>],
    pub fold: &'a TreeFold,
    pub now_ms: f64,
    pub tasks: usize,
}

pub const PALETTE_PAGES: [&str; 6] = ["usage", "history", "devices", "disk", "extensions", "telegram"];

pub fn machine_id(id: &str) -> String {
    format!("m:{id}")
}

pub fn project_id(key: &str) -> String {
    format!("p:{key}")
}

pub fn worktree_id(key: &str) -> String {
    format!("w:{key}")
}

pub fn session_id(key: &str) -> String {
    format!("s:{key}")
}

fn rows_of(c: &RailCluster) -> impl Iterator<Item = &RailRow> {
    c.checkouts.iter().flat_map(|k| k.rows.iter())
}

fn count(rows: &[&RailRow], pick: impl Fn(RailState) -> bool) -> usize {
    rows.iter().filter(|r| pick(r.state)).count()
}

fn project_default_folded(c: &RailCluster, rows: &[&RailRow], d: FoldDefault) -> bool {
    match d {
        FoldDefault::Live => !c.live,
        FoldDefault::Needs => !c.live || !rows.iter().any(|r| needs_user(r.state)),
    }
}

fn session_node(r: &RailRow, depth: u8, now_ms: f64) -> TreeNode {
    let model = r.pane.launch.as_ref().and_then(|l| l.get("model")).and_then(|m| m.as_str()).filter(|m| !m.is_empty()).map(String::from);
    let age = (r.since > 0.0).then(|| compact_elapsed(now_ms - r.since)).filter(|a| !a.is_empty());
    let label = r.task.clone().filter(|t| !t.is_empty()).unwrap_or_else(|| r.ordinal.clone());
    TreeNode {
        id: session_id(&r.key),
        kind: TreeKind::Session,
        depth,
        label,
        expandable: false,
        folded: false,
        live: r.state != RailState::Ended && r.state != RailState::Parked,
        active: r.tab_active,
        sessions: 1,
        needs: usize::from(r.state == RailState::Asked),
        failed: usize::from(r.state == RailState::Failed),
        state: Some(r.state),
        dot: Some(stage_badge(r.state)),
        tone: None,
        agent: Some(r.agent.clone()).filter(|a| !a.is_empty()),
        model,
        age,
        branch: None,
        path: None,
        pane_key: Some(r.pane_key.clone()),
        tab_key: Some(r.tab_key.clone()).filter(|t| !t.is_empty()),
        focused: r.focused,
    }
}

fn worktree_node(k: &RailCheckout, depth: u8, folded: bool) -> TreeNode {
    let rows: Vec<&RailRow> = k.rows.iter().collect();
    let label = k.branch.clone().filter(|b| !b.is_empty()).or_else(|| k.path.as_deref().map(crate::workspace::folder_name)).unwrap_or_else(|| k.key.clone());
    TreeNode {
        id: worktree_id(&k.key),
        kind: TreeKind::Worktree,
        depth,
        label,
        expandable: !rows.is_empty(),
        folded,
        live: !rows.is_empty(),
        active: k.active,
        sessions: rows.len(),
        needs: count(&rows, |s| s == RailState::Asked),
        failed: count(&rows, |s| s == RailState::Failed),
        state: None,
        dot: None,
        tone: None,
        agent: None,
        model: None,
        age: None,
        branch: k.branch.clone(),
        path: k.path.clone(),
        pane_key: None,
        tab_key: None,
        focused: false,
    }
}

fn project_node(c: &RailCluster, depth: u8, folded: bool) -> TreeNode {
    let rows: Vec<&RailRow> = rows_of(c).collect();
    TreeNode {
        id: project_id(&c.key),
        kind: TreeKind::Project,
        depth,
        label: c.name.clone(),
        expandable: !rows.is_empty(),
        folded,
        live: c.live,
        active: c.active,
        sessions: rows.len(),
        needs: count(&rows, |s| s == RailState::Asked),
        failed: count(&rows, |s| s == RailState::Failed),
        state: None,
        dot: None,
        tone: Some(project_tone(&c.key)),
        agent: None,
        model: None,
        age: None,
        branch: None,
        path: c.root.clone(),
        pane_key: None,
        tab_key: None,
        focused: false,
    }
}

pub fn app_pages(needs: usize, tasks: usize) -> Vec<AppPage> {
    vec![AppPage { id: "search", badge: None }, AppPage { id: "inbox", badge: Some(needs).filter(|n| *n > 0) }, AppPage { id: "tasks", badge: Some(tasks).filter(|n| *n > 0) }]
}

pub fn build_rail_tree(input: &RailTreeInput<'_>) -> RailTree {
    let mut nodes: Vec<TreeNode> = Vec::new();
    let (mut sessions, mut needs) = (0, 0);
    for m in input.machines {
        let mid = machine_id(m.id);
        let rows: Vec<&RailRow> = m.clusters.iter().flat_map(rows_of).collect();
        sessions += rows.len();
        needs += count(&rows, |s| s == RailState::Asked);
        let folded = input.fold.is_folded(&mid, false);
        nodes.push(TreeNode {
            id: mid,
            kind: TreeKind::Machine,
            depth: 0,
            label: m.name.to_string(),
            expandable: !m.clusters.is_empty(),
            folded,
            live: m.local || !rows.is_empty(),
            active: m.local,
            sessions: rows.len(),
            needs: count(&rows, |s| s == RailState::Asked),
            failed: count(&rows, |s| s == RailState::Failed),
            state: None,
            dot: None,
            tone: None,
            agent: None,
            model: None,
            age: None,
            branch: None,
            path: None,
            pane_key: None,
            tab_key: None,
            focused: false,
        });
        if folded {
            continue;
        }
        for c in m.clusters {
            let all: Vec<&RailRow> = rows_of(c).collect();
            let pid = project_id(&c.key);
            let p_folded = input.fold.is_folded(&pid, project_default_folded(c, &all, input.fold.default));
            nodes.push(project_node(c, 1, p_folded));
            if p_folded {
                continue;
            }
            if shows_checkouts(&c.checkouts) {
                for k in &c.checkouts {
                    let w_folded = input.fold.is_folded(&worktree_id(&k.key), false);
                    nodes.push(worktree_node(k, 2, w_folded));
                    if !w_folded {
                        nodes.extend(k.rows.iter().map(|r| session_node(r, 3, input.now_ms)));
                    }
                }
            } else {
                nodes.extend(all.iter().map(|r| session_node(r, 2, input.now_ms)));
            }
        }
    }
    RailTree { pages: app_pages(needs, input.tasks), nodes, sessions, needs }
}

pub fn all_ids(input: &RailTreeInput<'_>) -> Vec<String> {
    let mut out = Vec::new();
    for m in input.machines {
        out.push(machine_id(m.id));
        for c in m.clusters {
            out.push(project_id(&c.key));
            for k in &c.checkouts {
                out.push(worktree_id(&k.key));
                out.extend(k.rows.iter().map(|r| session_id(&r.key)));
            }
        }
    }
    out
}
