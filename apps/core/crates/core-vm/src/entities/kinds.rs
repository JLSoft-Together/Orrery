use std::cmp::Ordering;
use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::sync::Arc;

use core_store::model::{AgentRole, AgentStatus, TerminalStatus};
use core_store::{Agent, AgentPatch, TerminalPatch, TerminalSession};

use super::map::{Entity, EntityMap};

impl Entity for TerminalSession {
    type Patch = TerminalPatch;

    fn id(&self) -> &str {
        &self.id
    }

    fn patch_id(patch: &TerminalPatch) -> &str {
        &patch.id
    }

    fn apply_patch(&mut self, patch: &TerminalPatch) {
        self.apply(patch);
        if matches!(patch.title, Some(None)) {
            self.title.clear();
        }
        if matches!(patch.status, Some(None)) {
            self.status = TerminalStatus::Unknown;
        }
    }

    fn sanitize(mut self) -> Self {
        if self.title.is_empty() {
            self.title = self.id.clone();
        }
        self
    }
}

impl Entity for Agent {
    type Patch = AgentPatch;

    fn id(&self) -> &str {
        &self.id
    }

    fn patch_id(patch: &AgentPatch) -> &str {
        &patch.id
    }

    fn apply_patch(&mut self, patch: &AgentPatch) {
        self.apply(patch);
        if matches!(patch.status, Some(None)) {
            self.status = AgentStatus::Unknown;
        }
        if matches!(patch.role, Some(None)) {
            self.role = AgentRole::Subagent;
        }
    }
}

fn utf16_cmp(a: &str, b: &str) -> Ordering {
    a.encode_utf16().cmp(b.encode_utf16())
}

fn opt_cmp(a: &Option<String>, b: &Option<String>) -> Ordering {
    utf16_cmp(a.as_deref().unwrap_or(""), b.as_deref().unwrap_or(""))
}

pub fn terminal_order(terminals: &EntityMap<TerminalSession>) -> Vec<Arc<str>> {
    let mut list: Vec<(&Arc<str>, &Arc<TerminalSession>)> = terminals.iter().collect();
    list.sort_by(|(_, a), (_, b)| {
        let stale = |t: &TerminalSession| t.status == TerminalStatus::Stale;
        stale(a).cmp(&stale(b)).then_with(|| opt_cmp(&a.started_at, &b.started_at)).then_with(|| utf16_cmp(&a.id, &b.id))
    });
    list.into_iter().map(|(k, _)| k.clone()).collect()
}

pub fn agents_by_terminal(agents: &EntityMap<Agent>) -> BTreeMap<String, Vec<Arc<Agent>>> {
    let mut map: BTreeMap<String, Vec<Arc<Agent>>> = BTreeMap::new();
    for a in agents.values() {
        map.entry(a.terminal_id.clone()).or_default().push(a.clone());
    }
    for list in map.values_mut() {
        list.sort_by(|a, b| {
            let sub = |x: &Agent| x.role != AgentRole::Main;
            sub(a).cmp(&sub(b)).then_with(|| opt_cmp(&a.started_at, &b.started_at)).then_with(|| utf16_cmp(&a.id, &b.id))
        });
    }
    map
}

pub fn subagents(agents: &EntityMap<Agent>) -> Vec<Arc<Agent>> {
    agents.values().filter(|a| a.role == AgentRole::Subagent).cloned().collect()
}

pub fn main_agent_of(agents: &EntityMap<Agent>, terminal_id: &str) -> Option<Arc<Agent>> {
    agents_by_terminal(agents).remove(terminal_id)?.into_iter().find(|a| a.role == AgentRole::Main)
}

pub fn agent_lineage(agents: &EntityMap<Agent>, id: &str) -> BTreeSet<String> {
    let mut out = BTreeSet::from([id.to_string()]);
    let mut cur = agents.get(id);
    while let Some(parent) = cur.and_then(|a| a.parent_id.as_deref()) {
        if out.contains(parent) {
            break;
        }
        out.insert(parent.to_string());
        cur = agents.get(parent);
    }
    let mut queue = VecDeque::from([id.to_string()]);
    while let Some(parent) = queue.pop_front() {
        for a in agents.values() {
            if a.parent_id.as_deref() == Some(parent.as_str()) && !out.contains(&a.id) {
                out.insert(a.id.clone());
                queue.push_back(a.id.clone());
            }
        }
    }
    out
}
