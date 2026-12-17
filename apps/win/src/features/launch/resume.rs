use super::model::NewSession;
use super::quick::{QuickCtx, is_repo};
use crate::vm::dto::Terminal;
use crate::vm::launch::{LaunchRequest, WorktreeChoice, resume_command};
use crate::vm::state::MonitorState;
use core_vm::workspace::launch::{LaunchTerm, launch_resumables};
use core_vm::workspace::templates::LaunchOptions;
use jiff::Timestamp;
use std::collections::{BTreeSet, HashSet};

pub use core_vm::workspace::launch::ResumeItem;

pub const RESUME_SHOWN: usize = 8;
pub const RESUME_KEEP: usize = 400;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SessionTerm {
    pub id: String,
    pub cwd: String,
    pub alias: Option<String>,
    pub provider: String,
    pub ended_at: String,
    pub session_id: String,
}

pub fn safe_cwd(cwd: &str) -> bool {
    !cwd.is_empty() && cwd.len() <= 1024 && !cwd.chars().any(char::is_control)
}

fn session_of(t: &Terminal) -> Option<&str> {
    let id = match t.provider.as_deref().unwrap_or("claude") {
        "claude" => t.claude_session_id.as_deref(),
        "codex" => t.codex_session_id.as_deref(),
        _ => None,
    };
    id.filter(|s| !s.is_empty())
}

pub fn is_live(state: &MonitorState, session_id: &str) -> bool {
    state.terminals.iter().any(|t| t.ended_at.is_none() && session_of(t) == Some(session_id))
}

pub fn collect(state: &MonitorState, open: &HashSet<String>) -> (Vec<SessionTerm>, BTreeSet<String>) {
    let live: BTreeSet<String> = state.terminals.iter().filter(|t| t.ended_at.is_none()).filter_map(|t| session_of(t).map(str::to_owned)).collect();
    let mut terms: Vec<SessionTerm> = state
        .terminals
        .iter()
        .filter(|t| !open.contains(&t.id))
        .filter_map(|t| {
            let ended_at = t.ended_at.clone().filter(|e| !e.is_empty())?;
            let cwd = t.cwd.as_deref().filter(|c| safe_cwd(c))?;
            let session_id = session_of(t)?;
            Some(SessionTerm { id: t.id.clone(), cwd: cwd.to_owned(), alias: t.alias.clone(), provider: t.provider.clone().unwrap_or_else(|| "claude".to_owned()), ended_at, session_id: session_id.to_owned() })
        })
        .collect();
    terms.sort_by(|a, b| b.ended_at.cmp(&a.ended_at).then_with(|| a.id.cmp(&b.id)));
    terms.truncate(RESUME_KEEP);
    (terms, live)
}

fn to_launch(t: &SessionTerm) -> LaunchTerm {
    let mut l = LaunchTerm { id: t.id.clone(), cwd: Some(t.cwd.clone()), alias: t.alias.clone(), provider: Some(t.provider.clone()), ended_at: Some(t.ended_at.clone()), ..Default::default() };
    match t.provider.as_str() {
        "codex" => l.codex_session_id = Some(t.session_id.clone()),
        _ => l.claude_session_id = Some(t.session_id.clone()),
    }
    l
}

pub fn resumables(terms: &[SessionTerm], live: &BTreeSet<String>, dir: &str, agent: &str) -> Vec<ResumeItem> {
    let list: Vec<LaunchTerm> = terms.iter().map(to_launch).collect();
    launch_resumables(&list, Some(dir), agent, &[], usize::MAX).into_iter().filter(|r| !live.contains(&r.id) && safe_cwd(&r.cwd)).collect()
}

pub fn visible(list: &[ResumeItem], all: bool) -> &[ResumeItem] {
    if all { list } else { &list[..list.len().min(RESUME_SHOWN)] }
}

pub fn hidden(total: usize, all: bool) -> usize {
    if all { 0 } else { total.saturating_sub(RESUME_SHOWN) }
}

pub fn when(ended_at: &str) -> String {
    ended_at.parse::<Timestamp>().map(|t| t.to_zoned(jiff::tz::TimeZone::system()).strftime("%d/%m %H:%M").to_string()).unwrap_or_default()
}

impl NewSession {
    fn local_machine(&self) -> bool {
        self.machine().is_some_and(|m| m.info.is_local())
    }

    pub fn show_resume(&self) -> bool {
        self.local_machine() && self.agent.program().is_some() && self.project.is_some()
    }

    pub fn refresh_resumes(&mut self) {
        self.resume_cache = match self.project.as_deref().filter(|_| self.show_resume()) {
            Some(dir) => resumables(&self.extras.resumes, &self.extras.live_sessions, dir, self.agent.id()),
            None => Vec::new(),
        };
    }

    pub fn resumes_here(&self) -> &[ResumeItem] {
        &self.resume_cache
    }

    pub fn resume_request(&self, id: &str) -> Option<LaunchRequest> {
        if self.machine().and_then(NewSession::block_for).is_some() {
            return None;
        }
        let item = self.resume_cache.iter().find(|r| r.id == id)?.clone();
        resume_command(self.agent, &item.id)?;
        Some(LaunchRequest {
            machine: self.machine_id.clone(),
            cwd: Some(item.cwd),
            agent: self.agent,
            model: None,
            worktree: WorktreeChoice::Root,
            options: LaunchOptions::default(),
            prefill: None,
            account: None,
            project: self.project.clone(),
            resume: Some(item.id),
        })
    }

    pub fn quick_ctx(&self, browsing: bool) -> QuickCtx {
        let repo = self.project.as_deref().is_some_and(|p| is_repo(&self.extras.repos, p));
        QuickCtx { local: self.local_machine(), has_project: self.project.is_some(), repo, browsing }
    }

    pub fn quick_project(&self) -> Option<&str> {
        self.project.as_deref().filter(|_| self.local_machine())
    }
}

#[cfg(test)]
mod tests;
