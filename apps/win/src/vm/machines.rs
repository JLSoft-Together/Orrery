use super::state::MonitorState;
use std::collections::HashMap;

pub const LOCAL_ID: &str = "local";

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PeerRole {
    View,
    Chat,
    Full,
}

impl PeerRole {
    pub fn can_answer(self) -> bool {
        self != PeerRole::View
    }

    pub fn can_open_pane(self) -> bool {
        self == PeerRole::Full
    }

    pub fn key(self) -> &'static str {
        match self {
            PeerRole::View => "role.view",
            PeerRole::Chat => "role.chat",
            PeerRole::Full => "role.full",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum MachineLink {
    Local,
    Lan,
    Relay,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum MachineReach {
    Online,
    Stale,
    Offline,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MachineInfo {
    pub id: String,
    pub name: String,
    pub link: MachineLink,
    pub reach: MachineReach,
    pub role: Option<PeerRole>,
    pub last_seen: Option<String>,
}

impl MachineInfo {
    pub fn local() -> MachineInfo {
        MachineInfo { id: LOCAL_ID.into(), name: String::new(), link: MachineLink::Local, reach: MachineReach::Online, role: None, last_seen: None }
    }

    pub fn is_local(&self) -> bool {
        self.link == MachineLink::Local
    }

    pub fn can_answer(&self) -> bool {
        self.is_local() || (self.reach == MachineReach::Online && self.role.is_some_and(PeerRole::can_answer))
    }

    pub fn can_open_pane(&self) -> bool {
        self.is_local() || (self.reach == MachineReach::Online && self.role.is_some_and(PeerRole::can_open_pane))
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum QuestionKind {
    Permission,
    Question,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AnswerChoice {
    pub key: String,
    pub label: String,
}

impl AnswerChoice {
    pub fn new(key: &str, label: &str) -> AnswerChoice {
        AnswerChoice { key: key.into(), label: label.into() }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PendingQuestion {
    pub id: String,
    pub session_id: String,
    pub kind: QuestionKind,
    pub prompt: String,
    pub detail: Option<String>,
    pub choices: Vec<AnswerChoice>,
}

pub type Questions = HashMap<String, PendingQuestion>;

#[derive(Clone, Debug)]
pub struct PeerMachine {
    pub info: MachineInfo,
    pub state: MonitorState,
    pub questions: Questions,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct SessionRef {
    pub machine: String,
    pub id: String,
}

impl SessionRef {
    pub fn new(machine: &str, id: &str) -> SessionRef {
        SessionRef { machine: machine.into(), id: id.into() }
    }

    pub fn is_local(&self) -> bool {
        self.machine == LOCAL_ID
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn peer(reach: MachineReach, role: PeerRole) -> MachineInfo {
        MachineInfo { id: "p".into(), name: "p".into(), link: MachineLink::Lan, reach, role: Some(role), last_seen: None }
    }

    #[test]
    fn role_gates_answer_and_open() {
        assert!(MachineInfo::local().can_answer() && MachineInfo::local().can_open_pane());
        assert!(peer(MachineReach::Online, PeerRole::Full).can_open_pane());
        assert!(peer(MachineReach::Online, PeerRole::Chat).can_answer());
        assert!(!peer(MachineReach::Online, PeerRole::Chat).can_open_pane());
        assert!(!peer(MachineReach::Online, PeerRole::View).can_answer());
        assert!(!peer(MachineReach::Offline, PeerRole::Full).can_answer());
        assert!(SessionRef::new(LOCAL_ID, "a").is_local());
    }
}
