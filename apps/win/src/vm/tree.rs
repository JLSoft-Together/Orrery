use super::dto::{Agent, Terminal};
use super::machines::{MachineInfo, PeerMachine};
use super::state::MonitorState;
use super::status::Status;
use super::worktrees::WorktreeTable;
use jiff::Timestamp;

pub const MAX_AGENTS_PER_SESSION: usize = 4;

#[derive(Clone, Debug, PartialEq)]
pub struct SessionNode {
    pub id: String,
    pub title: String,
    pub status: Status,
    pub provider: Provider,
    pub model: Option<String>,
    pub age: Option<String>,
    pub agents: Vec<AgentNode>,
    pub pinned: bool,
    pub snoozed: bool,
    pub note: Option<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Provider {
    Claude,
    Codex,
    Other,
}

impl Provider {
    pub fn of(raw: Option<&str>) -> Provider {
        match raw {
            None | Some("claude") => Provider::Claude,
            Some("codex") => Provider::Codex,
            Some(_) => Provider::Other,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct AgentNode {
    pub id: String,
    pub label: String,
    pub status: Status,
    pub tool: Option<String>,
    pub depth: u8,
}

#[derive(Clone, Debug, PartialEq)]
pub struct WorktreeNode {
    pub branch: Option<String>,
    pub sessions: Vec<SessionNode>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ProjectNode {
    pub name: String,
    pub path: String,
    pub worktrees: Vec<WorktreeNode>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct MachineNode {
    pub info: MachineInfo,
    pub projects: Vec<ProjectNode>,
    pub session_count: usize,
    pub waiting: usize,
    pub youngest: Option<i64>,
}

#[derive(Clone, Debug, PartialEq, Default)]
pub struct RailTree {
    pub machines: Vec<MachineNode>,
    pub session_count: usize,
    pub waiting: usize,
    pub youngest: Option<i64>,
}

impl RailTree {
    pub fn sessions(&self) -> impl Iterator<Item = (&MachineNode, &ProjectNode, &WorktreeNode, &SessionNode)> {
        self.machines.iter().flat_map(|m| m.projects.iter().flat_map(move |p| p.worktrees.iter().flat_map(move |w| w.sessions.iter().map(move |s| (m, p, w, s)))))
    }

    pub fn local(&self) -> Option<&MachineNode> {
        self.machines.iter().find(|m| m.info.is_local())
    }
}

pub fn project_name(cwd: &str) -> String {
    cwd.trim_end_matches(['/', '\\']).rsplit(['/', '\\']).next().filter(|s| !s.is_empty()).unwrap_or(cwd).to_owned()
}

pub fn age_label(secs: i64) -> String {
    let s = secs.max(0);
    match s {
        0..=59 => format!("{s}s"),
        60..=3599 => format!("{}m", s / 60),
        3600..=86_399 => format!("{}h", s / 3600),
        _ => format!("{}d", s / 86_400),
    }
}

fn secs_since(at: Option<&str>, now: Timestamp) -> Option<i64> {
    let ts: Timestamp = at?.parse().ok()?;
    Some(now.as_second() - ts.as_second())
}

pub fn session_status(t: &Terminal) -> Status {
    if t.ended_at.is_some() { Status::Done } else { Status::of_terminal(&t.status) }
}

pub fn session_title(t: &Terminal) -> String {
    t.alias.clone().filter(|a| !a.trim().is_empty()).unwrap_or_else(|| t.title.clone())
}

fn depth_of(a: &Agent, all: &[&Agent]) -> u8 {
    let mut d = 0u8;
    let mut cur = a.parent_id.as_deref();
    while let Some(pid) = cur {
        let Some(p) = all.iter().find(|x| x.id == pid) else { break };
        if p.role == "main" || d >= 4 {
            break;
        }
        d += 1;
        cur = p.parent_id.as_deref();
    }
    d
}

pub(super) fn agents_of(state: &MonitorState, terminal_id: &str) -> Vec<AgentNode> {
    let subs: Vec<&Agent> = state.agents.iter().filter(|a| a.terminal_id == terminal_id && a.role != "main").collect();
    subs.iter()
        .copied()
        .filter(|a| matches!(Status::of_agent(&a.status), Status::Working | Status::Waiting | Status::Error))
        .take(MAX_AGENTS_PER_SESSION)
        .map(|a| AgentNode {
            id: a.id.clone(),
            label: a.description.clone().or_else(|| a.name.clone()).or_else(|| a.kind.clone()).unwrap_or_else(|| a.id.clone()),
            status: Status::of_agent(&a.status),
            tool: a.current_tool.clone(),
            depth: depth_of(a, &subs),
        })
        .collect()
}

fn place(t: &Terminal, wt: Option<&WorktreeTable>) -> (String, Option<String>) {
    let live = t.git_branch.clone().filter(|b| !b.is_empty());
    match wt.and_then(|w| t.cwd.as_deref().and_then(|c| w.lookup(c))) {
        Some(e) if e.linked() => (e.main.clone(), e.branch.clone().or(live)),
        Some(e) => (e.main.clone(), live.or_else(|| e.branch.clone())),
        None => (t.cwd.clone().unwrap_or_default(), live),
    }
}

pub fn build_machine(info: MachineInfo, state: &MonitorState, wt: Option<&WorktreeTable>, now: Timestamp) -> MachineNode {
    let mut m = MachineNode { info, projects: Vec::new(), session_count: 0, waiting: 0, youngest: None };
    for t in &state.terminals {
        let (path, branch) = place(t, wt);
        let name = if path.is_empty() { "~".to_owned() } else { project_name(&path) };
        let status = session_status(t);
        let secs = secs_since(t.last_activity_at.as_deref().or(t.status_since.as_deref()).or(t.started_at.as_deref()), now);
        if let Some(s) = secs {
            m.youngest = Some(m.youngest.map_or(s, |y: i64| y.min(s)));
        }
        let node = SessionNode {
            id: t.id.clone(),
            title: session_title(t),
            status,
            provider: Provider::of(t.provider.as_deref()),
            model: state.main_agent(&t.id).and_then(|a| a.model.clone()).map(|m| short_model(&m)),
            age: secs.map(age_label),
            agents: agents_of(state, &t.id),
            pinned: false,
            snoozed: false,
            note: t.note.clone().filter(|n| !n.is_empty()),
        };
        m.session_count += 1;
        if status.needs_owner() {
            m.waiting += 1;
        }
        let proj = match m.projects.iter_mut().position(|p| p.path == path) {
            Some(i) => &mut m.projects[i],
            None => {
                m.projects.push(ProjectNode { name, path: path.clone(), worktrees: Vec::new() });
                m.projects.last_mut().expect("pushed")
            }
        };
        match proj.worktrees.iter_mut().find(|w| w.branch == branch) {
            Some(w) => w.sessions.push(node),
            None => proj.worktrees.push(WorktreeNode { branch, sessions: vec![node] }),
        }
    }
    m
}

pub fn build_all(state: &MonitorState, peers: &[PeerMachine], now: Timestamp) -> RailTree {
    build_with(state, peers, None, now)
}

pub fn build_with(state: &MonitorState, peers: &[PeerMachine], wt: Option<&WorktreeTable>, now: Timestamp) -> RailTree {
    let mut tree = RailTree::default();
    let local = build_machine(MachineInfo::local(), state, wt, now);
    let machines = std::iter::once(local).chain(peers.iter().map(|p| build_machine(p.info.clone(), &p.state, None, now)));
    for m in machines {
        tree.session_count += m.session_count;
        tree.waiting += m.waiting;
        tree.youngest = match (tree.youngest, m.youngest) {
            (Some(a), Some(b)) => Some(a.min(b)),
            (a, b) => a.or(b),
        };
        tree.machines.push(m);
    }
    tree
}

pub fn apply_pins(tree: &mut RailTree, order: &[String]) {
    if order.is_empty() {
        return;
    }
    for m in &mut tree.machines {
        let machine = m.info.id.clone();
        let rank = |id: &str| {
            let key = super::marks::pin_key(&machine, id);
            order.iter().position(|p| *p == key)
        };
        for w in m.projects.iter_mut().flat_map(|p| p.worktrees.iter_mut()) {
            for s in &mut w.sessions {
                s.pinned = rank(&s.id).is_some();
            }
            w.sessions.sort_by_key(|s| rank(&s.id).unwrap_or(usize::MAX));
        }
    }
}

pub fn build(state: &MonitorState, now: Timestamp) -> RailTree {
    build_all(state, &[], now)
}

pub fn short_model(m: &str) -> String {
    let m = m.strip_prefix("claude-").unwrap_or(m);
    let mut parts = m.split(['-', '[']);
    let base = parts.next().unwrap_or(m);
    match (base, parts.next()) {
        ("", _) => m.to_owned(),
        ("gpt", Some(v)) if !v.is_empty() => format!("gpt-{v}"),
        _ => base.to_owned(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::vm::dto::Snapshot;

    fn term(id: &str, cwd: &str, branch: Option<&str>, status: &str) -> Terminal {
        Terminal {
            id: id.into(),
            title: id.into(),
            cwd: Some(cwd.into()),
            git_branch: branch.map(Into::into),
            status: status.into(),
            last_activity_at: Some("2026-12-15T10:00:00Z".into()),
            ..Default::default()
        }
    }

    #[test]
    fn groups_by_project_and_branch() {
        let snap = Snapshot {
            terminals: vec![
                term("a", "/w/orrery", Some("main"), "working"),
                term("b", "/w/orrery", Some("feat"), "waiting"),
                term("c", "/w/orrery/", Some("main"), "idle"),
                term("d", "C:\\w\\app", None, "error"),
            ],
            agents: vec![
                Agent { id: "m".into(), terminal_id: "a".into(), role: "main".into(), model: Some("claude-opus-4-7".into()), status: "working".into(), ..Default::default() },
                Agent {
                    id: "s1".into(),
                    parent_id: Some("m".into()),
                    terminal_id: "a".into(),
                    role: "subagent".into(),
                    description: Some("Explore".into()),
                    status: "completed".into(),
                    ..Default::default()
                },
                Agent {
                    id: "s2".into(),
                    parent_id: Some("s1".into()),
                    terminal_id: "a".into(),
                    role: "subagent".into(),
                    name: Some("deep".into()),
                    status: "working".into(),
                    current_tool: Some("Read".into()),
                    ..Default::default()
                },
            ],
            ..Default::default()
        };
        let state = MonitorState::from_snapshot(snap);
        let now: Timestamp = "2026-12-15T10:02:00Z".parse().expect("ts");
        let tree = build(&state, now);
        assert_eq!(tree.session_count, 4);
        assert_eq!(tree.waiting, 1);
        let projects = &tree.machines[0].projects;
        assert_eq!(projects.len(), 3);
        assert_eq!(tree.youngest, Some(120));
        let orrery = &projects[0];
        assert_eq!(orrery.name, "orrery");
        assert_eq!(orrery.worktrees.len(), 2);
        assert_eq!(orrery.worktrees[0].sessions.len(), 1);
        let a = &orrery.worktrees[0].sessions[0];
        assert_eq!(a.model.as_deref(), Some("opus"));
        assert_eq!(a.age.as_deref(), Some("2m"));
        assert_eq!(a.agents.len(), 1);
        assert_eq!(a.agents[0].label, "deep");
        assert_eq!(a.agents[0].depth, 1);
        assert_eq!(projects[2].name, "app");
        assert_eq!(projects[2].worktrees[0].branch, None);
        assert_eq!(tree.sessions().count(), 4);
    }

    #[test]
    fn peers_become_machines() {
        let now = Timestamp::now();
        let local = MonitorState::from_snapshot(crate::vm::fixture::snapshot(now));
        let tree = build_all(&local, &crate::vm::fixture_peers::peers(now), now);
        let names: Vec<&str> = tree.machines.iter().map(|m| m.info.id.as_str()).collect();
        assert_eq!(names, ["local", "mac-mini", "win-pc"]);
        assert_eq!(tree.session_count, 8);
        assert_eq!(tree.waiting, 2);
        assert_eq!(tree.youngest, Some(12));
        assert!(tree.local().is_some_and(|m| m.info.is_local()));
    }

    #[test]
    fn linked_worktrees_join_their_main_project() {
        let snap = Snapshot {
            terminals: vec![term("a", "/w/app", Some("main"), "working"), term("b", "/w/app-wt/feat/src", Some("feat"), "idle"), term("c", "/w/other", None, "idle")],
            ..Default::default()
        };
        let state = MonitorState::from_snapshot(snap);
        let mut wt = WorktreeTable::default();
        let list = [
            crate::vm::git::GitWorktree { path: "/w/app".into(), branch: Some("main".into()), ..Default::default() },
            crate::vm::git::GitWorktree { path: "/w/app-wt/feat".into(), branch: Some("feat/x".into()), ..Default::default() },
        ];
        wt.merge(WorktreeTable::entries_from(&list));
        let tree = build_with(&state, &[], Some(&wt), Timestamp::now());
        let p = &tree.machines[0].projects;
        assert_eq!(p.len(), 2);
        assert_eq!(p[0].path, "/w/app");
        let branches: Vec<_> = p[0].worktrees.iter().map(|w| w.branch.as_deref()).collect();
        assert_eq!(branches, [Some("main"), Some("feat/x")]);
    }

    #[test]
    fn pins_float_to_top_of_their_worktree() {
        let now = Timestamp::now();
        let mut tree = build(&MonitorState::from_snapshot(crate::vm::fixture::snapshot(now)), now);
        apply_pins(&mut tree, &["t-review".to_owned()]);
        let w = &tree.machines[0].projects[0].worktrees[0];
        assert_eq!(w.sessions[0].id, "t-review");
        assert!(w.sessions[0].pinned && !w.sessions[1].pinned);
        let mut both = build(&MonitorState::from_snapshot(crate::vm::fixture::snapshot(now)), now);
        apply_pins(&mut both, &["t-rail".to_owned(), "t-review".to_owned()]);
        let ids: Vec<&str> = both.machines[0].projects[0].worktrees[0].sessions.iter().map(|s| s.id.as_str()).collect();
        assert_eq!(&ids[..2], ["t-rail", "t-review"]);
    }

    #[test]
    fn labels() {
        assert_eq!(age_label(5), "5s");
        assert_eq!(age_label(7200), "2h");
        assert_eq!(age_label(-3), "0s");
        assert_eq!(short_model("gpt-5-codex"), "gpt-5");
        assert_eq!(short_model("sonnet"), "sonnet");
        assert_eq!(project_name("/"), "/");
    }
}
