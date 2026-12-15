use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum InboxReason {
    Menu,
    Permission,
    Question,
    Clash,
    Failed,
    Loop,
    Checks,
    Stuck,
    Note,
    Done,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum InboxGroup {
    Menu,
    Permission,
    Question,
    Clash,
    Error,
    Note,
    Done,
}

pub const INBOX_REASONS: [InboxReason; 10] = [
    InboxReason::Menu,
    InboxReason::Permission,
    InboxReason::Question,
    InboxReason::Clash,
    InboxReason::Failed,
    InboxReason::Loop,
    InboxReason::Checks,
    InboxReason::Stuck,
    InboxReason::Note,
    InboxReason::Done,
];

pub const INBOX_GROUPS: [InboxGroup; 7] =
    [InboxGroup::Menu, InboxGroup::Permission, InboxGroup::Question, InboxGroup::Clash, InboxGroup::Error, InboxGroup::Note, InboxGroup::Done];

impl InboxReason {
    pub fn parse(value: &str) -> Option<InboxReason> {
        INBOX_REASONS.into_iter().find(|r| r.as_str() == value)
    }

    pub fn as_str(self) -> &'static str {
        match self {
            InboxReason::Menu => "menu",
            InboxReason::Permission => "permission",
            InboxReason::Question => "question",
            InboxReason::Clash => "clash",
            InboxReason::Failed => "failed",
            InboxReason::Loop => "loop",
            InboxReason::Checks => "checks",
            InboxReason::Stuck => "stuck",
            InboxReason::Note => "note",
            InboxReason::Done => "done",
        }
    }

    pub fn severity(self) -> f64 {
        match self {
            InboxReason::Menu => 0.0,
            InboxReason::Permission => 1.0,
            InboxReason::Question => 2.0,
            InboxReason::Clash => 3.0,
            InboxReason::Failed => 4.0,
            InboxReason::Loop => 4.1,
            InboxReason::Checks => 4.2,
            InboxReason::Stuck => 4.3,
            InboxReason::Note => 5.0,
            InboxReason::Done => 6.0,
        }
    }
}

pub fn inbox_group_of(reason: InboxReason) -> InboxGroup {
    match reason {
        InboxReason::Menu => InboxGroup::Menu,
        InboxReason::Permission => InboxGroup::Permission,
        InboxReason::Question => InboxGroup::Question,
        InboxReason::Clash => InboxGroup::Clash,
        InboxReason::Failed | InboxReason::Loop | InboxReason::Checks | InboxReason::Stuck => InboxGroup::Error,
        InboxReason::Note => InboxGroup::Note,
        InboxReason::Done => InboxGroup::Done,
    }
}

pub fn group_rank(group: InboxGroup) -> usize {
    INBOX_GROUPS.iter().position(|g| *g == group).unwrap_or(INBOX_GROUPS.len())
}

pub fn is_urgent_inbox_group(group: InboxGroup) -> bool {
    matches!(group, InboxGroup::Menu | InboxGroup::Permission | InboxGroup::Question | InboxGroup::Clash | InboxGroup::Error)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum NoteLevel {
    Info,
    Attention,
    Done,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct InboxNote {
    pub text: String,
    pub level: NoteLevel,
    pub at: String,
    pub merged: u64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InboxItem {
    pub id: String,
    pub reason: InboxReason,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub terminal_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pane_key: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub since: Option<String>,
    pub stamp: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub note: Option<InboxNote>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub question: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub file: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub peer: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InboxMenu {
    pub pane_key: String,
    #[serde(default)]
    pub terminal_id: Option<String>,
    pub question: String,
    pub since: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ClashPeer {
    pub terminal_id: String,
    pub name: String,
    pub at: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InboxClash {
    pub file_key: String,
    pub file: String,
    pub peers: Vec<ClashPeer>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InboxPane {
    pub key: String,
    #[serde(default)]
    pub terminal_id: Option<String>,
    pub failed: bool,
    pub asked: bool,
    #[serde(default)]
    pub since: Option<f64>,
}
