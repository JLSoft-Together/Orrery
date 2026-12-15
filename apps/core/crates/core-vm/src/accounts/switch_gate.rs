use serde::{Deserialize, Serialize};

use super::view::AccountInfo;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum BlockReason {
    Provider,
    State,
    Login,
    Same,
    Session,
    Busy,
    Elsewhere,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SwitchInput {
    #[serde(default)]
    pub provider: Option<String>,
    pub pane_state: String,
    #[serde(default)]
    pub session_id: Option<String>,
    #[serde(default)]
    pub status: Option<String>,
    pub limit_hit: bool,
    pub elsewhere: bool,
    pub current_id: String,
    #[serde(default)]
    pub target: Option<AccountInfo>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SessionOwner {
    pub id: String,
    pub status: String,
    #[serde(default)]
    pub process_id: Option<f64>,
    #[serde(default)]
    pub claude_session_id: Option<String>,
    #[serde(default)]
    pub codex_session_id: Option<String>,
}

pub fn switch_block(i: &SwitchInput) -> Option<BlockReason> {
    if i.provider.as_deref().is_none_or(str::is_empty) {
        return Some(BlockReason::Provider);
    }
    let target = match &i.target {
        Some(t) if t.logged_in => t,
        _ => return Some(BlockReason::Login),
    };
    if target.id == i.current_id {
        return Some(BlockReason::Same);
    }
    if i.pane_state != "running" {
        return Some(BlockReason::State);
    }
    if i.session_id.as_deref().is_none_or(str::is_empty) {
        return Some(BlockReason::Session);
    }
    if !i.limit_hit {
        match i.status.as_deref() {
            Some("working") => return Some(BlockReason::Busy),
            Some("idle" | "waiting") => {}
            _ => return Some(BlockReason::Session),
        }
    }
    if i.elsewhere {
        return Some(BlockReason::Elsewhere);
    }
    None
}

pub fn open_elsewhere(session_id: &str, own_terminal_id: Option<&str>, terminals: &[SessionOwner]) -> bool {
    terminals.iter().any(|t| {
        Some(t.id.as_str()) != own_terminal_id
            && t.status != "stale"
            && t.process_id.is_some()
            && (t.claude_session_id.as_deref() == Some(session_id) || t.codex_session_id.as_deref() == Some(session_id))
    })
}
