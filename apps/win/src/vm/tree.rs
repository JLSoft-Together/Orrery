use super::dto::{Agent, Terminal};
use super::state::MonitorState;
use super::status::Status;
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

#[derive(Clone, Debug, PartialEq, Default)]
pub struct RailTree {
    pub projects: Vec<ProjectNode>,
    pub session_count: usize,
    pub waiting: usize,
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

fn agents_of(state: &MonitorState, terminal_id: &str) -> Vec<AgentNode> {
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

pub fn build(state: &MonitorState, now: Timestamp) -> RailTree {
    let mut tree = RailTree::default();
    for t in &state.terminals {
        let path = t.cwd.clone().unwrap_or_default();
        let name = if path.is_empty() { "~".to_owned() } else { project_name(&path) };
        let status = session_status(t);
        let node = SessionNode {
            id: t.id.clone(),
            title: session_title(t),
            status,
            provider: Provider::of(t.provider.as_deref()),
            model: state.main_agent(&t.id).and_then(|a| a.model.clone()).map(|m| short_model(&m)),
            age: secs_since(t.last_activity_at.as_deref().or(t.status_since.as_deref()).or(t.started_at.as_deref()), now).map(age_label),
            agents: agents_of(state, &t.id),
        };
        tree.session_count += 1;
        if status.needs_owner() {
            tree.waiting += 1;
        }
        let proj = match tree.projects.iter_mut().position(|p| p.path == path) {
            Some(i) => &mut tree.projects[i],
            None => {
                tree.projects.push(ProjectNode { name, path: path.clone(), worktrees: Vec::new() });
                tree.projects.last_mut().expect("pushed")
            }
        };
        let branch = t.git_branch.clone().filter(|b| !b.is_empty());
        match proj.worktrees.iter_mut().find(|w| w.branch == branch) {
            Some(w) => w.sessions.push(node),
            None => proj.worktrees.push(WorktreeNode { branch, sessions: vec![node] }),
        }
    }
    tree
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
        assert_eq!(tree.projects.len(), 3);
        let orrery = &tree.projects[0];
        assert_eq!(orrery.name, "orrery");
        assert_eq!(orrery.worktrees.len(), 2);
        assert_eq!(orrery.worktrees[0].sessions.len(), 1);
        let a = &orrery.worktrees[0].sessions[0];
        assert_eq!(a.model.as_deref(), Some("opus"));
        assert_eq!(a.age.as_deref(), Some("2m"));
        assert_eq!(a.agents.len(), 1);
        assert_eq!(a.agents[0].label, "deep");
        assert_eq!(a.agents[0].depth, 1);
        assert_eq!(tree.projects[2].name, "app");
        assert_eq!(tree.projects[2].worktrees[0].branch, None);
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
