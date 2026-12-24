use crate::vm::git::{is_valid_ref_name, worktree_path};
use crate::vm::launch::{LaunchAgent, LaunchRequest, WorktreeChoice};
use crate::vm::machines::{MachineInfo, MachineReach};
use crate::vm::tree::RailTree;
use crate::vm::worktrees::WorktreeTable;
use core_vm::entities::dir_key;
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
    pub extras: super::extras::Extras,
    pub template: Option<String>,
    pub account: Option<String>,
    pub remember: bool,
    pub(super) resume_cache: Vec<super::resume::ResumeItem>,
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
        let mut s = NewSession { machines, machine_id, project, agent, model, mode: WorktreeMode::Root, existing: None, branch: String::new(), extras: Default::default(), template: None, account: None, remember: true, resume_cache: Vec::new(), saved };
        s.reset_existing();
        s.refresh_resumes();
        s
    }

    pub fn with_folder(mut self, path: &str) -> NewSession {
        let Some(at) = self.machines.iter().position(|m| m.info.is_local()) else { return self };
        self.machine_id = self.machines[at].info.id.clone();
        let want = dir_key(path);
        let projects = &mut self.machines[at].projects;
        let known = projects.iter().find(|p| dir_key(&p.path) == want).map(|p| (p.path.clone(), None));
        let linked = || projects.iter().find_map(|p| p.worktrees.iter().find(|w| dir_key(&w.path) == want).map(|w| (p.path.clone(), Some(w.path.clone()))));
        let (project, tree) = known.or_else(linked).unwrap_or_else(|| (path.to_owned(), None));
        if !projects.iter().any(|p| p.path == project) {
            projects.insert(0, LaunchProject { path: project.clone(), name: crate::vm::tree::project_name(path), worktrees: Vec::new() });
        }
        self.select_project(&project);
        if tree.is_some() {
            self.mode = WorktreeMode::Existing;
            self.existing = tree;
        }
        self
    }

    pub fn set_agent(&mut self, agent: LaunchAgent) {
        self.agent = agent;
        self.model = saved_model(agent, &self.saved);
        self.drop_mismatched();
        self.refresh_resumes();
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
        self.apply_default();
        self.refresh_resumes();
        true
    }

    pub fn select_project(&mut self, path: &str) {
        if self.projects().iter().any(|p| p.path == path) {
            self.project = Some(path.to_owned());
            self.reset_existing();
            self.apply_default();
            self.refresh_resumes();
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
        let (options, prefill) = self.launch_extras();
        (ready && self.machine().is_some() && self.block().is_none()).then(|| LaunchRequest {
            machine: self.machine_id.clone(),
            cwd: self.project.clone(),
            agent: self.agent,
            model: self.model.clone(),
            worktree: self.choice(),
            options,
            prefill,
            account: self.account_change(),
            project: self.project.clone(),
            resume: None,
        })
    }
}

#[cfg(test)]
mod tests;
