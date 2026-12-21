use serde::Serialize;
use serde_json::{json, Value};

use core_vm::frame::{Changes, SliceMask, VmSnapshot};
use core_vm::state::MonitorState;

use super::pump::VmFrame;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct EntityParts {
    pub full: bool,
    pub terminals: Vec<String>,
    pub agents: Vec<String>,
    pub activity: Vec<String>,
    pub spans: Vec<String>,
    pub spans_removed: Vec<String>,
    pub limits: Option<String>,
    pub codex_limits: Option<String>,
    pub favorites: Option<String>,
    pub snoozes: Option<String>,
    pub resources: Option<String>,
    pub usage: Option<String>,
    pub history: Option<HistoryParts>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct HistoryParts {
    pub sessions: Option<Vec<String>>,
    pub timeline: Option<String>,
    pub heatmap: Option<String>,
    pub tool_stats: Option<String>,
    pub prompt_search: Option<String>,
}

fn history_of(state: &MonitorState, core: bool, search: bool) -> Option<HistoryParts> {
    let h = &state.history;
    let parts = HistoryParts {
        sessions: (core && h.loaded).then(|| h.sessions.iter().filter_map(text).collect()),
        timeline: core.then(|| h.timeline.as_deref().and_then(text)).flatten(),
        heatmap: core.then(|| h.heatmap.as_deref().and_then(text)).flatten(),
        tool_stats: core.then(|| h.tool_stats.as_deref().and_then(text)).flatten(),
        prompt_search: search.then(|| h.prompt_search.as_deref().and_then(text)).flatten(),
    };
    (parts != HistoryParts::default()).then_some(parts)
}

fn text<T: Serialize + ?Sized>(t: &T) -> Option<String> {
    serde_json::to_string(t).ok()
}

fn spans_of(state: &MonitorState, terminal_id: &str) -> Option<String> {
    let spans: Vec<Value> = state
        .tool_spans
        .spans_for(Some(terminal_id))
        .iter()
        .filter_map(|s| serde_json::to_value(s.as_ref()).ok())
        .collect();
    text(&json!({ "terminalId": terminal_id, "spans": spans }))
}

fn usage_of(state: &MonitorState) -> String {
    let u = &state.usage;
    if !u.received && u.buckets.is_empty() {
        return "null".into();
    }
    text(&json!({ "buckets": u.buckets.as_ref(), "scan": u.scan, "roots": u.roots.as_ref() })).unwrap_or_else(|| "null".into())
}

impl VmFrame {
    pub fn entities(&self) -> Option<EntityParts> {
        entity_parts(&self.snapshot, &self.frame.changes, self.frame.full)
    }
}

pub fn entity_parts(snapshot: &VmSnapshot, ch: &Changes, full: bool) -> Option<EntityParts> {
    let state = &snapshot.state;
    if !state.has_data {
        return None;
    }
    let full = full || ch.slices.contains(SliceMask::SNAPSHOT);
    let has = |m: SliceMask| full || ch.slices.contains(m);
    let mut p = EntityParts { full, ..EntityParts::default() };
    if full {
        p.terminals = state.terminals.values().filter_map(|t| text(t.as_ref())).collect();
        p.agents = state.agents.values().filter_map(|a| text(a.as_ref())).collect();
        p.activity = state.activity.items().iter().rev().filter_map(|a| text(a.as_ref())).collect();
        let ids: Vec<&str> = state.tool_spans.terminals().collect();
        p.spans = ids.into_iter().filter_map(|id| spans_of(state, id)).collect();
    } else {
        p.terminals = ch
            .terminals
            .upserted
            .iter()
            .filter_map(|id| state.terminals.get(id))
            .filter_map(|t| text(t.as_ref()))
            .collect();
        p.agents = ch.agents.upserted.iter().filter_map(|id| state.agents.get(id)).filter_map(|a| text(a.as_ref())).collect();
        let n = (ch.activity_appended as usize).min(state.activity.items().len());
        p.activity = state.activity.items()[..n].iter().rev().filter_map(|a| text(a.as_ref())).collect();
        p.spans = ch.tool_spans.upserted.iter().filter_map(|id| spans_of(state, id)).collect();
        p.spans_removed = ch.tool_spans.removed.iter().map(|id| id.to_string()).collect();
    }
    if has(SliceMask::EXTRAS) {
        p.limits = text(&state.extras.limits);
        p.codex_limits = text(&state.extras.codex_limits);
    }
    if has(SliceMask::FAVORITES) {
        p.favorites = text(&state.favorites.list);
    }
    if has(SliceMask::SETTINGS) {
        p.snoozes = text(&state.snoozes);
        p.resources = text(&state.resources);
    }
    if has(SliceMask::USAGE) {
        p.usage = Some(usage_of(state));
    }
    let core = has(SliceMask::HISTORY);
    let search = has(SliceMask::PROMPT_SEARCH);
    if core || search {
        p.history = history_of(state, core, search);
    }
    Some(p)
}
