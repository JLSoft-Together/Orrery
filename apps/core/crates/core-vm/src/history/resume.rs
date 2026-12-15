use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use crate::text::strip_marks;
use crate::workspace::clean::is_agent_session_id;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum ResumeReason {
    NoTerminals,
    NoId,
    NoFolder,
    Running,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum ResumeAction {
    GoToPane,
    ChooseFolder,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct ResumeInput {
    pub has_terminals: bool,
    pub session_id: Option<String>,
    pub cwd: Option<String>,
    pub running_elsewhere: bool,
    pub has_open_pane: bool,
    pub pane_key: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct ResumeState {
    pub reason: Option<ResumeReason>,
    pub action: Option<ResumeAction>,
}

const fn state(reason: Option<ResumeReason>, action: Option<ResumeAction>) -> ResumeState {
    ResumeState { reason, action }
}

pub fn resume_state(input: &ResumeInput) -> ResumeState {
    if !input.has_terminals {
        return state(Some(ResumeReason::NoTerminals), None);
    }
    if !input.session_id.as_deref().is_some_and(is_agent_session_id) {
        return state(Some(ResumeReason::NoId), None);
    }
    if input.cwd.as_deref().is_none_or(str::is_empty) {
        return state(Some(ResumeReason::NoFolder), Some(ResumeAction::ChooseFolder));
    }
    if input.running_elsewhere && !input.has_open_pane {
        let action = input.pane_key.as_deref().filter(|k| !k.is_empty()).map(|_| ResumeAction::GoToPane);
        return state(Some(ResumeReason::Running), action);
    }
    state(None, None)
}

pub trait SessionText {
    fn haystack(&self) -> String;
}

#[derive(Debug, Clone, Default, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", default)]
pub struct SessionRow {
    pub title: String,
    pub cwd: Option<String>,
    pub git_branch: Option<String>,
    pub model: Option<String>,
    #[serde(flatten)]
    pub rest: Map<String, Value>,
}

impl SessionText for SessionRow {
    fn haystack(&self) -> String {
        let part = |s: &Option<String>| s.clone().unwrap_or_default();
        format!("{} {} {} {}", self.title, part(&self.cwd), part(&self.git_branch), part(&self.model))
    }
}

fn fold(s: &str) -> String {
    strip_marks(s).to_lowercase()
}

pub fn filter_sessions<'a, T: SessionText>(rows: &'a [T], query: &str) -> Vec<&'a T> {
    let q = fold(query);
    let tokens: Vec<&str> = q.split(crate::js::js_space).filter(|t| !t.is_empty()).collect();
    if tokens.is_empty() {
        return rows.iter().collect();
    }
    rows.iter()
        .filter(|r| {
            let hay = fold(&r.haystack());
            tokens.iter().all(|t| hay.contains(t))
        })
        .collect()
}
