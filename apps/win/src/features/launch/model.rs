use crate::vm::git::{is_valid_ref_name, worktree_path};
use crate::vm::launch::{LaunchAgent, LaunchRequest, WorktreeChoice};
use crate::vm::machines::{MachineInfo, MachineReach};
use crate::vm::tree::RailTree;
use crate::vm::worktrees::WorktreeTable;
use std::collections::BTreeMap;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LaunchWorktree {
    pub path: String,
    pub branch: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LaunchProject {
    pub path: String,
    pub name: String,
    pub worktrees: Vec<LaunchWorktree>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WorktreeMode {
    New,
    Existing,
    Root,
}

impl WorktreeMode {
    pub const ALL: [WorktreeMode; 3] = [WorktreeMode::New, WorktreeMode::Existing, WorktreeMode::Root];

    pub fn key(self) -> &'static str {
        match self {
            WorktreeMode::New => "launch.wt.new",
            WorktreeMode::Existing => "launch.wt.existing",
            WorktreeMode::Root => "launch.wt.root",
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct LaunchMachine {
    pub info: MachineInfo,
    pub session_count: usize,
    pub projects: Vec<LaunchProject>,
}

impl LaunchMachine {
    pub fn selectable(&self) -> bool {
        self.info.can_open_pane()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LaunchBlock {
    Offline,
    Role,
    Remote,
    NoProject,
    NoWorktree,
    Branch,
}

impl LaunchBlock {
    pub fn key(self) -> &'static str {
        match self {
            LaunchBlock::Offline => "launch.block.offline",
            LaunchBlock::Role => "launch.block.role",
            LaunchBlock::Remote => "launch.block.remote",
            LaunchBlock::NoProject => "launch.block.noProject",
            LaunchBlock::NoWorktree => "launch.block.noWorktree",
            LaunchBlock::Branch => "launch.block.branch",
        }
    }
}

fn worktrees_of(path: &str, local: bool, table: &WorktreeTable) -> Vec<LaunchWorktree> {
    if !local {
        return Vec::new();
    }
    table.of_main(path).into_iter().filter(|e| e.linked()).map(|e| LaunchWorktree { path: e.path.clone(), branch: e.branch.clone() }).collect()
}

pub fn machines_from(tree: &RailTree, table: &WorktreeTable) -> Vec<LaunchMachine> {
    tree.machines
        .iter()
        .map(|m| LaunchMachine {
            info: m.info.clone(),
            session_count: m.session_count,
            projects: m
                .projects
                .iter()
                .filter(|p| !p.path.is_empty())
                .map(|p| LaunchProject { path: p.path.clone(), name: p.name.clone(), worktrees: worktrees_of(&p.path, m.info.is_local(), table) })
                .collect(),
        })
        .collect()
}

#[derive(Clone, Debug, PartialEq)]
pub struct NewSession {
    pub machines: Vec<LaunchMachine>,
    pub machine_id: String,
    pub project: Option<String>,
    pub agent: LaunchAgent,
    pub model: Option<String>,
    pub mode: WorktreeMode,
    pub existing: Option<String>,
    pub branch: String,
    saved: BTreeMap<String, String>,
}

fn saved_model(agent: LaunchAgent, saved: &BTreeMap<String, String>) -> Option<String> {
    let list = agent.models();
    let want = saved.get(agent.id()).map(String::as_str);
    list.iter().find(|m| Some(**m) == want).or(list.first()).map(|m| (*m).to_owned())
}

impl NewSession {
    pub fn new(machines: Vec<LaunchMachine>, preferred_project: Option<&str>, agent: LaunchAgent, saved: BTreeMap<String, String>) -> NewSession {
        let first = machines.iter().find(|m| m.info.is_local()).or_else(|| machines.iter().find(|m| m.selectable())).or(machines.first());
        let machine_id = first.map_or_else(|| crate::vm::machines::LOCAL_ID.to_owned(), |m| m.info.id.clone());
        let projects = first.map(|m| m.projects.as_slice()).unwrap_or_default();
        let project = projects.iter().find(|p| Some(p.path.as_str()) == preferred_project).or(projects.first()).map(|p| p.path.clone());
        let model = saved_model(agent, &saved);
        let mut s = NewSession { machines, machine_id, project, agent, model, mode: WorktreeMode::Root, existing: None, branch: String::new(), saved };
        s.reset_existing();
        s
    }

    pub fn set_agent(&mut self, agent: LaunchAgent) {
        self.agent = agent;
        self.model = saved_model(agent, &self.saved);
    }

    pub fn set_model(&mut self, model: &str) {
        if self.agent.models().contains(&model) {
            self.model = Some(model.to_owned());
            self.saved.insert(self.agent.id().to_owned(), model.to_owned());
        }
    }

    pub fn cycle_model(&mut self) {
        let list = self.agent.models();
        if list.is_empty() {
            return;
        }
        let i = self.model.as_deref().and_then(|m| list.iter().position(|x| *x == m)).map_or(0, |i| (i + 1) % list.len());
        self.set_model(list[i]);
    }

    pub fn saved_models(&self) -> &BTreeMap<String, String> {
        &self.saved
    }

    pub fn project_info(&self) -> Option<&LaunchProject> {
        self.projects().iter().find(|p| Some(p.path.as_str()) == self.project.as_deref())
    }

    pub fn worktrees(&self) -> &[LaunchWorktree] {
        self.project_info().map(|p| p.worktrees.as_slice()).unwrap_or_default()
    }

    fn reset_existing(&mut self) {
        self.existing = self.worktrees().first().map(|w| w.path.clone());
    }

    pub fn set_mode(&mut self, mode: WorktreeMode) {
        self.mode = mode;
    }

    pub fn select_existing(&mut self, path: &str) {
        if self.worktrees().iter().any(|w| w.path == path) {
            self.existing = Some(path.to_owned());
        }
    }

    pub fn set_branch(&mut self, branch: &str) {
        branch.trim().clone_into(&mut self.branch);
    }

    pub fn choice(&self) -> WorktreeChoice {
        match self.mode {
            WorktreeMode::Root => WorktreeChoice::Root,
            WorktreeMode::New => WorktreeChoice::New(self.branch.clone()),
            WorktreeMode::Existing => self.existing.clone().map_or(WorktreeChoice::Root, WorktreeChoice::Existing),
        }
    }

    pub fn machine(&self) -> Option<&LaunchMachine> {
        self.machines.iter().find(|m| m.info.id == self.machine_id)
    }

    pub fn projects(&self) -> &[LaunchProject] {
        self.machine().map(|m| m.projects.as_slice()).unwrap_or_default()
    }

    pub fn select_machine(&mut self, id: &str) -> bool {
        if id == self.machine_id {
            return false;
        }
        let Some(m) = self.machines.iter().find(|m| m.info.id == id).filter(|m| m.selectable()) else { return false };
        self.project = m.projects.first().map(|p| p.path.clone());
        self.machine_id = id.to_owned();
        self.reset_existing();
        true
    }

    pub fn select_project(&mut self, path: &str) {
        if self.projects().iter().any(|p| p.path == path) {
            self.project = Some(path.to_owned());
            self.reset_existing();
        }
    }

    pub fn block_for(m: &LaunchMachine) -> Option<LaunchBlock> {
        if m.info.is_local() {
            None
        } else if m.info.reach != MachineReach::Online {
            Some(LaunchBlock::Offline)
        } else if !m.info.can_open_pane() {
            Some(LaunchBlock::Role)
        } else {
            Some(LaunchBlock::Remote)
        }
    }

    pub fn block(&self) -> Option<LaunchBlock> {
        if let Some(b) = self.machine().and_then(NewSession::block_for) {
            return Some(b);
        }
        match self.mode {
            WorktreeMode::New if self.project.is_none() => Some(LaunchBlock::NoProject),
            WorktreeMode::New if !self.branch.is_empty() && !is_valid_ref_name(&self.branch) => Some(LaunchBlock::Branch),
            WorktreeMode::Existing if self.existing.is_none() => Some(LaunchBlock::NoWorktree),
            _ => None,
        }
    }

    pub fn new_worktree_path(&self) -> Option<String> {
        let local = self.machine().is_some_and(|m| m.info.is_local());
        (self.mode == WorktreeMode::New && local && is_valid_ref_name(&self.branch)).then(|| self.project.as_deref().map(|p| worktree_path(p, &self.branch))).flatten()
    }

    pub fn request(&self) -> Option<LaunchRequest> {
        let ready = self.mode != WorktreeMode::New || self.new_worktree_path().is_some();
        (ready && self.machine().is_some() && self.block().is_none()).then(|| LaunchRequest {
            machine: self.machine_id.clone(),
            cwd: self.project.clone(),
            agent: self.agent,
            model: self.model.clone(),
            worktree: self.choice(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::vm::fixture::snapshot;
    use crate::vm::fixture_peers::peers;
    use crate::vm::git::GitWorktree;
    use crate::vm::state::MonitorState;
    use crate::vm::tree::build_all;

    fn model() -> NewSession {
        let now = jiff::Timestamp::now();
        let tree = build_all(&MonitorState::from_snapshot(snapshot(now)), &peers(now), now);
        let mut table = WorktreeTable::default();
        let wt = |p: &str, b: &str| GitWorktree { path: p.into(), branch: Some(b.into()), ..Default::default() };
        table.merge(WorktreeTable::entries_from(&[wt("/Users/dev/work/orrery", "master"), wt("/Users/dev/work/orrery-wt/fix", "fix/x")]));
        let mut saved = BTreeMap::new();
        saved.insert("codex".to_owned(), "gpt-5".to_owned());
        NewSession::new(machines_from(&tree, &table), None, LaunchAgent::Claude, saved)
    }

    #[test]
    fn worktree_and_model_choices() {
        let mut m = model();
        assert_eq!(m.mode, WorktreeMode::Root);
        assert_eq!(m.model.as_deref(), Some(crate::vm::launch::DEFAULT_MODEL));
        m.cycle_model();
        assert_eq!(m.model.as_deref(), Some("opus"));
        m.set_agent(LaunchAgent::Codex);
        assert_eq!(m.model.as_deref(), Some("gpt-5"));
        m.set_mode(WorktreeMode::New);
        assert_eq!(m.block(), None);
        assert_eq!(m.request(), None);
        m.set_agent(LaunchAgent::Claude);
        assert_eq!(m.model.as_deref(), Some("opus"));
        m.set_branch("bad..name");
        assert_eq!(m.block(), Some(LaunchBlock::Branch));
        m.set_branch(" feat/y ");
        assert_eq!(m.new_worktree_path().as_deref(), Some("/Users/dev/work/orrery-wt/feat-y"));
        let r = m.request().expect("new worktree");
        assert_eq!(r.worktree, WorktreeChoice::New("feat/y".into()));
        assert_eq!(r.command().as_deref(), Some("claude --model opus"));
        m.set_mode(WorktreeMode::Existing);
        assert_eq!(m.existing.as_deref(), Some("/Users/dev/work/orrery-wt/fix"));
        let r = m.request().expect("existing");
        assert_eq!(r.cwd().as_deref(), Some("/Users/dev/work/orrery-wt/fix"));
        assert!(m.select_machine("mac-mini"));
        assert!(m.worktrees().is_empty());
    }

    #[test]
    fn local_first_and_creates() {
        let m = model();
        assert_eq!(m.machine_id, "local");
        assert_eq!(m.project.as_deref(), Some("/Users/dev/work/orrery"));
        let r = m.request().expect("local can create");
        assert_eq!(r.agent, LaunchAgent::Claude);
    }

    #[test]
    fn remote_and_offline_rules() {
        let mut m = model();
        assert!(!m.select_machine("win-pc"));
        assert_eq!(NewSession::block_for(&m.machines[2]), Some(LaunchBlock::Offline));
        assert!(m.select_machine("mac-mini"));
        assert_eq!(m.projects().len(), 3);
        assert_eq!(m.block(), Some(LaunchBlock::Remote));
        assert_eq!(m.request(), None);
        m.select_project("/Users/mini/work/landing");
        assert_eq!(m.project.as_deref(), Some("/Users/mini/work/landing"));
        m.select_project("/nope");
        assert_eq!(m.project.as_deref(), Some("/Users/mini/work/landing"));
    }
}
