use std::cmp::Ordering;
use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use core_store::model::{AgentRole, AgentStatus, Provider, TerminalStatus};
use core_store::{Agent, TerminalSession};
use serde::{Deserialize, Serialize};

use crate::collate::{locale_compare, NAME};
use crate::derive::local::{parse_opt, start_of_day, Zone};
use crate::entities::parse_ms;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum SessionSort {
    #[default]
    Activity,
    Started,
    Status,
    Name,
}

impl SessionSort {
    pub const ALL: [SessionSort; 4] = [SessionSort::Activity, SessionSort::Started, SessionSort::Status, SessionSort::Name];

    pub fn read(stored: Option<&str>) -> SessionSort {
        match stored {
            Some("started") => SessionSort::Started,
            Some("status") => SessionSort::Status,
            Some("name") => SessionSort::Name,
            _ => SessionSort::Activity,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            SessionSort::Activity => "activity",
            SessionSort::Started => "started",
            SessionSort::Status => "status",
            SessionSort::Name => "name",
        }
    }
}

pub const SESSION_SORT_KEY: &str = "ccm.sessionSort";

pub trait SessionLike {
    fn id(&self) -> &str;
    fn status(&self) -> TerminalStatus;
    fn title(&self) -> &str;
    fn alias(&self) -> Option<&str>;
    fn started_at(&self) -> Option<&str>;
    fn last_activity_at(&self) -> Option<&str>;
    fn ended_at(&self) -> Option<&str>;
    fn status_since(&self) -> Option<&str>;
    fn waiting_for(&self) -> Option<&str>;
    fn cwd(&self) -> Option<&str>;
}

impl SessionLike for TerminalSession {
    fn id(&self) -> &str {
        &self.id
    }
    fn status(&self) -> TerminalStatus {
        self.status
    }
    fn title(&self) -> &str {
        &self.title
    }
    fn alias(&self) -> Option<&str> {
        self.alias.as_deref()
    }
    fn started_at(&self) -> Option<&str> {
        self.started_at.as_deref()
    }
    fn last_activity_at(&self) -> Option<&str> {
        self.last_activity_at.as_deref()
    }
    fn ended_at(&self) -> Option<&str> {
        self.ended_at.as_deref()
    }
    fn status_since(&self) -> Option<&str> {
        self.status_since.as_deref()
    }
    fn waiting_for(&self) -> Option<&str> {
        self.waiting_for.as_deref()
    }
    fn cwd(&self) -> Option<&str> {
        self.cwd.as_deref()
    }
}

impl<T: SessionLike + ?Sized> SessionLike for Arc<T> {
    fn id(&self) -> &str {
        (**self).id()
    }
    fn status(&self) -> TerminalStatus {
        (**self).status()
    }
    fn title(&self) -> &str {
        (**self).title()
    }
    fn alias(&self) -> Option<&str> {
        (**self).alias()
    }
    fn started_at(&self) -> Option<&str> {
        (**self).started_at()
    }
    fn last_activity_at(&self) -> Option<&str> {
        (**self).last_activity_at()
    }
    fn ended_at(&self) -> Option<&str> {
        (**self).ended_at()
    }
    fn status_since(&self) -> Option<&str> {
        (**self).status_since()
    }
    fn waiting_for(&self) -> Option<&str> {
        (**self).waiting_for()
    }
    fn cwd(&self) -> Option<&str> {
        (**self).cwd()
    }
}

pub fn display_title<S: SessionLike + ?Sized>(s: &S) -> &str {
    match s.alias() {
        Some(a) if !a.is_empty() => a,
        _ => s.title(),
    }
}

fn status_rank(s: TerminalStatus) -> i32 {
    match s {
        TerminalStatus::Waiting => 0,
        TerminalStatus::Error => 1,
        TerminalStatus::Working => 2,
        TerminalStatus::Idle => 3,
        TerminalStatus::Unknown => 4,
        TerminalStatus::Stale => 5,
    }
}

fn time(iso: Option<&str>) -> f64 {
    let n = iso.map_or(f64::NAN, parse_ms);
    if n.is_finite() {
        n
    } else {
        0.0
    }
}

fn minute(iso: Option<&str>) -> f64 {
    (time(iso) / 60_000.0).floor()
}

fn num_order(x: f64) -> Ordering {
    x.partial_cmp(&0.0).unwrap_or(Ordering::Equal)
}

fn compare_by<S: SessionLike>(a: &S, b: &S, by: SessionSort) -> Ordering {
    match by {
        SessionSort::Activity => num_order(minute(b.last_activity_at().or(b.started_at())) - minute(a.last_activity_at().or(a.started_at()))),
        SessionSort::Started => num_order(time(b.started_at()) - time(a.started_at())),
        SessionSort::Status => (status_rank(a.status()) - status_rank(b.status()))
            .cmp(&0)
            .then_with(|| num_order(minute(b.last_activity_at()) - minute(a.last_activity_at()))),
        SessionSort::Name => NAME.compare(display_title(a), display_title(b)),
    }
}

pub fn sort_sessions<'a, S: SessionLike>(list: &'a [S], by: SessionSort, pinned: &HashSet<String>) -> Vec<&'a S> {
    let rank = |x: &S| {
        if x.status() == TerminalStatus::Stale {
            2
        } else if pinned.contains(x.id()) {
            0
        } else {
            1
        }
    };
    let mut out: Vec<&S> = list.iter().collect();
    out.sort_by(|a, b| rank(a).cmp(&rank(b)).then_with(|| compare_by(*a, *b, by)).then_with(|| locale_compare(a.id(), b.id())));
    out
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SessionGroupKey {
    Needs,
    Running,
    Idle,
    Ended,
}

pub const GROUP_ORDER: [SessionGroupKey; 4] = [SessionGroupKey::Needs, SessionGroupKey::Running, SessionGroupKey::Idle, SessionGroupKey::Ended];

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SessionGroup {
    pub key: SessionGroupKey,
    pub ids: Vec<String>,
}

pub fn group_of(status: TerminalStatus) -> SessionGroupKey {
    match status {
        TerminalStatus::Waiting => SessionGroupKey::Needs,
        TerminalStatus::Working => SessionGroupKey::Running,
        TerminalStatus::Stale => SessionGroupKey::Ended,
        TerminalStatus::Idle | TerminalStatus::Error | TerminalStatus::Unknown => SessionGroupKey::Idle,
    }
}

pub fn group_sessions<S: SessionLike + ?Sized>(sorted: &[&S]) -> Vec<SessionGroup> {
    let mut by: [Vec<String>; 4] = Default::default();
    for s in sorted {
        by[group_of(s.status()) as usize].push(s.id().to_string());
    }
    GROUP_ORDER.iter().zip(by).filter(|(_, ids)| !ids.is_empty()).map(|(key, ids)| SessionGroup { key: *key, ids }).collect()
}

pub fn same_session_groups(a: Option<&[SessionGroup]>, b: &[SessionGroup]) -> bool {
    a.is_some_and(|a| a == b)
}

pub fn ended_today<S: SessionLike + ?Sized>(s: &S, now_ms: i64, zone: &dyn Zone) -> bool {
    if s.status() != TerminalStatus::Stale {
        return true;
    }
    match parse_opt(s.ended_at()).or_else(|| parse_opt(s.last_activity_at())) {
        None => true,
        Some(at) => at >= start_of_day(now_ms, zone),
    }
}

pub fn monitor_groups<S: SessionLike + ?Sized>(sorted: &[&S], now_ms: i64, zone: &dyn Zone) -> Vec<SessionGroup> {
    let kept: Vec<&S> = sorted.iter().copied().filter(|s| ended_today(*s, now_ms, zone)).collect();
    group_sessions(&kept)
}

pub fn count_of(groups: &[SessionGroup], key: SessionGroupKey) -> usize {
    groups.iter().find(|g| g.key == key).map_or(0, |g| g.ids.len())
}

pub fn frozen_sort<'a, T, F: Fn(&T) -> &str>(list: &'a [T], order: &[String], id_of: F) -> Vec<&'a T> {
    let pos: HashMap<&str, usize> = order.iter().enumerate().map(|(i, id)| (id.as_str(), i)).collect();
    let mut out: Vec<&T> = list.iter().collect();
    out.sort_by(|a, b| {
        let (x, y) = (id_of(a), id_of(b));
        pos.get(x).unwrap_or(&usize::MAX).cmp(pos.get(y).unwrap_or(&usize::MAX)).then_with(|| locale_compare(x, y))
    });
    out
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CommandRow {
    pub agent_id: String,
    pub terminal_id: String,
    pub role: AgentRole,
    pub provider: Provider,
    pub command: String,
    pub tool: String,
    pub started_at: Option<String>,
    pub started_ms: Option<i64>,
    pub waiting: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TermRef {
    pub status: TerminalStatus,
    pub provider: Option<Provider>,
}

pub fn running_commands<F: Fn(&str) -> Option<TermRef>>(agents: &[&Agent], terminal_of: F) -> Vec<CommandRow> {
    let mut rows = Vec::new();
    for a in agents {
        let Some(tool) = a.current_tool.as_deref().filter(|t| !t.is_empty()) else { continue };
        if a.status != AgentStatus::Working && a.status != AgentStatus::Waiting {
            continue;
        }
        let Some(term) = terminal_of(&a.terminal_id) else { continue };
        if term.status == TerminalStatus::Stale {
            continue;
        }
        let started_ms = parse_opt(a.current_tool_started_at.as_deref());
        let command = a.current_tool_summary.as_deref().filter(|s| !s.is_empty()).unwrap_or(tool);
        rows.push(CommandRow {
            agent_id: a.id.clone(),
            terminal_id: a.terminal_id.clone(),
            role: a.role,
            provider: a.provider.or(term.provider).unwrap_or(Provider::Claude),
            command: command.to_string(),
            tool: tool.to_string(),
            started_at: started_ms.and(a.current_tool_started_at.clone()),
            started_ms,
            waiting: a.status == AgentStatus::Waiting || (a.role == AgentRole::Main && term.status == TerminalStatus::Waiting),
        });
    }
    rows.sort_by(|x, y| match (x.started_ms, y.started_ms) {
        (None, Some(_)) => Ordering::Greater,
        (Some(_), None) => Ordering::Less,
        (a, b) => a.unwrap_or(0).cmp(&b.unwrap_or(0)).then_with(|| locale_compare(&x.agent_id, &y.agent_id)),
    });
    rows
}

pub fn longest_command(rows: &[CommandRow]) -> Option<&CommandRow> {
    rows.iter().find(|r| r.started_ms.is_some()).or(rows.first())
}

pub fn same_commands(a: Option<&[CommandRow]>, b: &[CommandRow]) -> bool {
    a.is_some_and(|a| {
        a.len() == b.len()
            && a.iter().zip(b).all(|(x, y)| {
                x.agent_id == y.agent_id
                    && x.command == y.command
                    && x.tool == y.tool
                    && x.started_ms == y.started_ms
                    && x.waiting == y.waiting
                    && x.terminal_id == y.terminal_id
            })
    })
}
