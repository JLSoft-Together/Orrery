use crate::vm::launch::{LaunchAgent, LaunchRequest};
use crate::vm::machines::{MachineInfo, MachineReach};
use crate::vm::tree::RailTree;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LaunchProject {
    pub path: String,
    pub name: String,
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
}

impl LaunchBlock {
    pub fn key(self) -> &'static str {
        match self {
            LaunchBlock::Offline => "launch.block.offline",
            LaunchBlock::Role => "launch.block.role",
            LaunchBlock::Remote => "launch.block.remote",
        }
    }
}

pub fn machines_from(tree: &RailTree) -> Vec<LaunchMachine> {
    tree.machines
        .iter()
        .map(|m| LaunchMachine {
            info: m.info.clone(),
            session_count: m.session_count,
            projects: m.projects.iter().filter(|p| !p.path.is_empty()).map(|p| LaunchProject { path: p.path.clone(), name: p.name.clone() }).collect(),
        })
        .collect()
}

#[derive(Clone, Debug, PartialEq)]
pub struct NewSession {
    pub machines: Vec<LaunchMachine>,
    pub machine_id: String,
    pub project: Option<String>,
    pub agent: LaunchAgent,
}

impl NewSession {
    pub fn new(machines: Vec<LaunchMachine>, preferred_project: Option<&str>, agent: LaunchAgent) -> NewSession {
        let first = machines.iter().find(|m| m.info.is_local()).or_else(|| machines.iter().find(|m| m.selectable())).or(machines.first());
        let machine_id = first.map_or_else(|| crate::vm::machines::LOCAL_ID.to_owned(), |m| m.info.id.clone());
        let projects = first.map(|m| m.projects.as_slice()).unwrap_or_default();
        let project = projects.iter().find(|p| Some(p.path.as_str()) == preferred_project).or(projects.first()).map(|p| p.path.clone());
        NewSession { machines, machine_id, project, agent }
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
        true
    }

    pub fn select_project(&mut self, path: &str) {
        if self.projects().iter().any(|p| p.path == path) {
            self.project = Some(path.to_owned());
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
        self.machine().and_then(NewSession::block_for)
    }

    pub fn request(&self) -> Option<LaunchRequest> {
        (self.machine().is_some() && self.block().is_none()).then(|| LaunchRequest { machine: self.machine_id.clone(), cwd: self.project.clone(), agent: self.agent })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::vm::fixture::snapshot;
    use crate::vm::fixture_peers::peers;
    use crate::vm::state::MonitorState;
    use crate::vm::tree::build_all;

    fn model() -> NewSession {
        let now = jiff::Timestamp::now();
        let tree = build_all(&MonitorState::from_snapshot(snapshot(now)), &peers(now), now);
        NewSession::new(machines_from(&tree), None, LaunchAgent::Claude)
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
