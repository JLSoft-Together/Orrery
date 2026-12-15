use super::host_view::{HostView, RailHeadView};
use super::machines::MachineInfo;
use super::state::MonitorState;
use super::status::Status;
use super::tree::{MachineNode, ProjectNode, Provider, RailTree, SessionNode, WorktreeNode, age_label, agents_of, project_name, session_title, short_model};
use serde::Deserialize;
use std::collections::HashSet;

#[derive(Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
struct ItemJson {
    row: Option<RowJson>,
}

#[derive(Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
struct RowJson {
    pane: PaneJson,
    task: Option<String>,
    agent: String,
    state: String,
    since: f64,
}

#[derive(Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
struct PaneJson {
    terminal_id: Option<String>,
    title: Option<String>,
}

pub fn rail_status(state: &str) -> Status {
    match state {
        "failed" => Status::Error,
        "asked" => Status::Waiting,
        "working" | "subagents" | "starting" => Status::Working,
        "done" | "ended" => Status::Done,
        "parked" => Status::Stale,
        _ => Status::Idle,
    }
}

fn session_of(host: &HostView, key: &str, state: &MonitorState, now_ms: i64) -> Option<(SessionNode, Option<i64>)> {
    let item: ItemJson = serde_json::from_value(host.rail_items.get(key)?.clone()).ok()?;
    let row = item.row?;
    let id = row.pane.terminal_id.clone()?;
    let term = state.terminal(&id);
    let title = term.map(session_title).filter(|t| !t.is_empty()).or(row.task.clone()).or(row.pane.title.clone()).unwrap_or_else(|| row.agent.clone());
    let provider = Provider::of(term.and_then(|t| t.provider.as_deref()).or(Some(row.agent.as_str()).filter(|a| !a.is_empty())));
    let secs = (row.since > 0.0).then(|| ((now_ms as f64 - row.since) / 1000.0).max(0.0) as i64);
    let node = SessionNode {
        id: id.clone(),
        title,
        status: rail_status(&row.state),
        provider,
        model: state.main_agent(&id).and_then(|a| a.model.clone()).map(|m| short_model(&m)),
        age: secs.map(age_label),
        agents: agents_of(state, &id),
        pinned: false,
        snoozed: false,
        note: term.and_then(|t| t.note.clone()).filter(|n| !n.is_empty()),
    };
    Some((node, secs))
}

fn project_of(head: &RailHeadView, host: &HostView, state: &MonitorState, now_ms: i64, youngest: &mut Option<i64>) -> ProjectNode {
    let path = head.root.clone().unwrap_or_else(|| head.key.clone());
    let name = if head.name.is_empty() { project_name(&path) } else { head.name.clone() };
    let mut seen = HashSet::new();
    let mut worktrees = Vec::new();
    for co in &head.checkouts {
        let mut sessions = Vec::new();
        for key in &co.items {
            let Some((node, secs)) = session_of(host, key, state, now_ms) else { continue };
            if !seen.insert(node.id.clone()) {
                continue;
            }
            if let Some(s) = secs {
                *youngest = Some(youngest.map_or(s, |y| y.min(s)));
            }
            sessions.push(node);
        }
        if !sessions.is_empty() {
            worktrees.push(WorktreeNode { branch: co.branch.clone(), sessions });
        }
    }
    ProjectNode { name, path, worktrees }
}

pub fn host_machine(host: &HostView, state: &MonitorState, info: MachineInfo, now_ms: i64) -> Option<MachineNode> {
    if host.heads.is_empty() {
        return None;
    }
    let mut m = MachineNode { info, projects: Vec::new(), session_count: 0, waiting: 0, youngest: None };
    for head in &host.heads {
        let p = project_of(head, host, state, now_ms, &mut m.youngest);
        if !p.worktrees.is_empty() {
            m.projects.push(p);
        }
    }
    Some(m)
}

fn covered(m: &MachineNode) -> HashSet<String> {
    m.projects.iter().flat_map(|p| p.worktrees.iter().flat_map(|w| w.sessions.iter().map(|s| s.id.clone()))).collect()
}

fn adopt(into: &mut MachineNode, from: &MachineNode) {
    let have = covered(into);
    for p in &from.projects {
        for w in &p.worktrees {
            let rest: Vec<SessionNode> = w.sessions.iter().filter(|s| !have.contains(&s.id)).cloned().collect();
            if rest.is_empty() {
                continue;
            }
            let pi = match into.projects.iter().position(|q| q.path == p.path) {
                Some(i) => i,
                None => {
                    into.projects.push(ProjectNode { name: p.name.clone(), path: p.path.clone(), worktrees: Vec::new() });
                    into.projects.len() - 1
                }
            };
            let proj = &mut into.projects[pi];
            match proj.worktrees.iter_mut().find(|x| x.branch == w.branch) {
                Some(x) => x.sessions.extend(rest),
                None => proj.worktrees.push(WorktreeNode { branch: w.branch.clone(), sessions: rest }),
            }
        }
    }
}

fn count(m: &mut MachineNode) {
    m.session_count = m.projects.iter().flat_map(|p| &p.worktrees).map(|w| w.sessions.len()).sum();
    m.waiting = m.projects.iter().flat_map(|p| &p.worktrees).flat_map(|w| &w.sessions).filter(|s| s.status.needs_owner()).count();
}

fn totals(tree: &mut RailTree) {
    tree.session_count = tree.machines.iter().map(|m| m.session_count).sum();
    tree.waiting = tree.machines.iter().map(|m| m.waiting).sum();
    tree.youngest = tree.machines.iter().filter_map(|m| m.youngest).min();
}

pub fn apply_host(tree: &mut RailTree, host: &HostView, state: &MonitorState, now_ms: i64) {
    let Some(old) = tree.machines.first().filter(|m| m.info.is_local()).cloned() else { return };
    let Some(mut next) = host_machine(host, state, old.info.clone(), now_ms) else { return };
    adopt(&mut next, &old);
    next.youngest = match (next.youngest, old.youngest) {
        (Some(a), Some(b)) => Some(a.min(b)),
        (a, b) => a.or(b),
    };
    count(&mut next);
    tree.machines[0] = next;
    totals(tree);
    if host.header_seen {
        let peers: usize = tree.machines.iter().skip(1).map(|m| m.waiting).sum();
        tree.waiting = host.header.needs as usize + peers;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::vm::dto::{Snapshot, Terminal};
    use crate::vm::host_view::{CheckoutHeadView, HostFeed, HostHeader, RailPart};
    use serde_json::json;

    fn row(id: &str, state: &str, since: f64) -> serde_json::Value {
        json!({"kind": "row", "key": id, "row": {"pane": {"terminalId": id, "title": "t"}, "task": "task", "agent": "codex", "state": state, "since": since}})
    }

    fn host() -> HostView {
        let mut h = HostView::default();
        let head = RailHeadView {
            key: "p".into(),
            name: "orrery".into(),
            root: Some("/w/orrery".into()),
            checkouts: vec![CheckoutHeadView { key: "c".into(), path: None, branch: Some("main".into()), items: vec!["r1".into(), "r2".into(), "g".into(), "r1".into()] }],
            ..Default::default()
        };
        let part = RailPart {
            heads: Some(vec![head]),
            upserted: vec![("r1".into(), row("t1", "asked", 1_000_000.0)), ("r2".into(), row("t2", "working", 0.0)), ("g".into(), json!({"kind": "group"}))],
            order: Some(vec!["r1".into(), "r2".into(), "g".into()]),
            ..Default::default()
        };
        h.apply(HostFeed { rail: Some(part), header: Some(HostHeader { needs: 5, ..Default::default() }), ..Default::default() });
        h
    }

    fn state() -> MonitorState {
        let t = |id: &str, cwd: &str| Terminal { id: id.into(), title: id.into(), cwd: Some(cwd.into()), status: "idle".into(), ..Default::default() };
        MonitorState::from_snapshot(Snapshot { terminals: vec![t("t1", "/w/orrery"), t("t3", "/w/orrery"), t("t4", "/w/other")], ..Default::default() })
    }

    #[test]
    fn status_words_map_to_one_status_each() {
        assert_eq!(rail_status("asked"), Status::Waiting);
        assert_eq!(rail_status("failed"), Status::Error);
        assert_eq!(rail_status("subagents"), Status::Working);
        assert_eq!(rail_status("ended"), Status::Done);
        assert_eq!(rail_status("parked"), Status::Stale);
        assert_eq!(rail_status("whatever"), Status::Idle);
    }

    #[test]
    fn no_heads_means_fallback() {
        assert!(host_machine(&HostView::default(), &state(), MachineInfo::local(), 0).is_none());
        let mut tree = RailTree::default();
        apply_host(&mut tree, &HostView::default(), &state(), 0);
        assert!(tree.machines.is_empty());
    }

    #[test]
    fn host_rows_drive_projects_and_skip_non_rows_and_duplicates() {
        let m = host_machine(&host(), &state(), MachineInfo::local(), 1_060_000).expect("machine");
        assert_eq!(m.projects.len(), 1);
        assert_eq!(m.projects[0].name, "orrery");
        let w = &m.projects[0].worktrees[0];
        assert_eq!(w.branch.as_deref(), Some("main"));
        let ids: Vec<&str> = w.sessions.iter().map(|s| s.id.as_str()).collect();
        assert_eq!(ids, ["t1", "t2"]);
        assert_eq!(w.sessions[0].status, Status::Waiting);
        assert_eq!(w.sessions[0].age.as_deref(), Some("1m"));
        assert_eq!(w.sessions[1].age, None);
        assert_eq!(w.sessions[1].title, "task");
        assert_eq!(w.sessions[1].provider, Provider::Codex);
        assert_eq!(m.youngest, Some(60));
    }

    #[test]
    fn observed_only_sessions_stay_and_header_sets_waiting() {
        let st = state();
        let mut tree = crate::vm::tree::build_with(&st, &[], None, jiff::Timestamp::now());
        apply_host(&mut tree, &host(), &st, 0);
        let m = &tree.machines[0];
        let ids: Vec<&str> = m.projects.iter().flat_map(|p| &p.worktrees).flat_map(|w| &w.sessions).map(|s| s.id.as_str()).collect();
        assert_eq!(ids.len(), 4);
        assert!(ids.contains(&"t3") && ids.contains(&"t4"));
        assert_eq!(m.projects[0].worktrees[0].sessions.iter().filter(|s| s.id == "t1").count(), 1);
        assert_eq!(tree.session_count, 4);
        assert_eq!(tree.waiting, 5);
        assert_eq!(m.waiting, 1);
    }
}
