use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::model::{parse_chat_page, ChatBody, ChatItem};
use crate::js::js_trim;

pub const TURN_AT_PAGES: usize = 8;
pub const TURN_PAGE_LIMIT: usize = 60;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChatTarget {
    pub key: String,
    pub agent: String,
    pub session: String,
    pub cwd: String,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct PaneChatSource {
    pub key: String,
    pub preset: String,
    pub terminal_id: Option<String>,
    pub agent_session_id: Option<String>,
    pub cwd: Option<String>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct TermChatSource {
    pub id: String,
    pub cwd: Option<String>,
    pub claude_session_id: Option<String>,
    pub codex_session_id: Option<String>,
}

pub fn same_target(a: Option<&ChatTarget>, b: Option<&ChatTarget>) -> bool {
    matches!((a, b), (Some(a), Some(b)) if a == b)
}

pub fn pane_chat_target(pane: Option<&PaneChatSource>, term: Option<&TermChatSource>) -> Option<ChatTarget> {
    let pane = pane.filter(|p| p.preset == "claude" || p.preset == "codex")?;
    let agent = pane.preset.as_str();
    let own = if agent == "claude" {
        term.and_then(|t| t.claude_session_id.as_deref())
    } else {
        term.and_then(|t| t.codex_session_id.as_deref()).or_else(|| term.and_then(|t| t.id.strip_prefix("codex:")))
    };
    let session = own.or(pane.agent_session_id.as_deref()).unwrap_or("");
    if session.is_empty() {
        return None;
    }
    let cwd = term.and_then(|t| t.cwd.as_deref()).or(pane.cwd.as_deref()).unwrap_or("");
    Some(ChatTarget { key: pane.key.clone(), agent: agent.to_string(), session: session.to_string(), cwd: cwd.to_string() })
}

pub fn pick_turn(items: &[ChatItem], at_ms: f64) -> Option<u64> {
    let mut best: Option<&ChatItem> = None;
    for item in items {
        let ChatBody::Me { .. } = item.body else { continue };
        let Some(at) = item.at.map(|a| a as f64).filter(|a| *a <= at_ms) else { continue };
        let better = best.is_none_or(|b| {
            let bat = b.at.unwrap_or(0) as f64;
            at > bat || (at == bat && item.seq > b.seq)
        });
        if better {
            best = Some(item);
        }
    }
    best.map(|b| b.seq)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TurnStep {
    Found(u64),
    Older(u64),
    Stop,
}

#[derive(Debug, Clone)]
pub struct TurnSearch {
    at_ms: f64,
    pages_left: usize,
    before: Option<u64>,
}

impl TurnSearch {
    pub fn new(at_ms: f64, max_pages: usize) -> TurnSearch {
        TurnSearch { at_ms, pages_left: max_pages, before: None }
    }

    pub fn before(&self) -> Option<u64> {
        self.before
    }

    pub fn step(&mut self, reply: &Value) -> TurnStep {
        if self.pages_left == 0 {
            return TurnStep::Stop;
        }
        self.pages_left -= 1;
        let Some(page) = parse_chat_page(reply) else { return TurnStep::Stop };
        if let Some(hit) = pick_turn(&page.items, self.at_ms) {
            return TurnStep::Found(hit);
        }
        match page.older {
            Some(o) if Some(o) != self.before && self.pages_left > 0 => {
                self.before = Some(o);
                TurnStep::Older(o)
            }
            _ => TurnStep::Stop,
        }
    }
}

pub fn can_search_turn(target: &ChatTarget, at_ms: f64) -> bool {
    !target.session.is_empty() && at_ms.is_finite()
}

pub fn last_reply(items: &[ChatItem]) -> Option<String> {
    let mut best: Option<(u64, &str)> = None;
    for it in items {
        let ChatBody::Ai { text, .. } = &it.body else { continue };
        if js_trim(text).is_empty() {
            continue;
        }
        if best.is_none_or(|(seq, _)| it.seq >= seq) {
            best = Some((it.seq, text));
        }
    }
    best.map(|(_, t)| t.to_string())
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ExportedChat {
    pub text: String,
    pub name: String,
    pub cut: bool,
}

pub fn parse_export_reply(reply: &Value) -> Option<ExportedChat> {
    let o = reply.as_object()?;
    if o.get("ok") != Some(&Value::Bool(true)) {
        return None;
    }
    let text = o.get("text")?.as_str()?.to_string();
    let name = o.get("name").and_then(Value::as_str).unwrap_or("session.md").to_string();
    Some(ExportedChat { text, name, cut: o.get("cut") == Some(&Value::Bool(true)) })
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExportHow {
    Copy,
    Save,
    Telegram,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum ExportOutcome {
    Copied,
    Saved,
    Sent,
    Cancelled,
    Failed,
}

pub fn export_outcome(how: ExportHow, reply: Option<&Value>) -> ExportOutcome {
    let Some(r) = reply.and_then(Value::as_object).filter(|o| o.get("ok") == Some(&Value::Bool(true))) else { return ExportOutcome::Failed };
    match how {
        ExportHow::Copy => ExportOutcome::Copied,
        ExportHow::Save if r.get("saved") == Some(&Value::Bool(true)) => ExportOutcome::Saved,
        ExportHow::Save => ExportOutcome::Cancelled,
        ExportHow::Telegram if r.get("sent") == Some(&Value::Bool(true)) => ExportOutcome::Sent,
        ExportHow::Telegram => ExportOutcome::Failed,
    }
}
