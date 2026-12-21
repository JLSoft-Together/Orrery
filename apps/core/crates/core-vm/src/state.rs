use std::collections::HashSet;

use core_store::extra::{Dict, SensitiveSettings, SnoozeEntry};
use core_store::{ActivityEvent, Agent, MonitorEvent, MonitorSnapshot, TerminalSession};
use serde_json::Value;

use crate::entities::{Activity, EntityMap, EntityOp, Extras, Favorites, HistoryStore, Peers, PromptSearchStore, ToolSpans, UsageStore};
use crate::frame::{Changes, SliceMask};

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Focus {
    pub terminal: Option<String>,
    pub agent: Option<String>,
}

#[derive(Debug, Clone, Default)]
pub struct MonitorState {
    pub terminals: EntityMap<TerminalSession>,
    pub agents: EntityMap<Agent>,
    pub peers: Peers,
    pub activity: Activity,
    pub tool_spans: ToolSpans,
    pub extras: Extras,
    pub favorites: Favorites,
    pub usage: UsageStore,
    pub history: HistoryStore,
    pub snoozes: Dict<SnoozeEntry>,
    pub resources: Option<Value>,
    pub sensitive: Option<SensitiveSettings>,
    pub sessions_loading: bool,
    pub has_data: bool,
    pub supported_claude_version: Option<String>,
    pub focus: Focus,
}

struct Batch<'a> {
    terminal_ops: Vec<EntityOp<'a, TerminalSession>>,
    agent_ops: Vec<EntityOp<'a, Agent>>,
    removed_agents: HashSet<&'a str>,
    activity: Vec<&'a ActivityEvent>,
    spans: bool,
}

impl MonitorState {
    pub fn hydrate(&mut self, snapshot: &MonitorSnapshot, changes: &mut Changes) {
        changes.terminals.merge(self.terminals.replace_all(&snapshot.terminals));
        changes.agents.merge(self.agents.replace_all(&snapshot.agents));
        self.peers.replace_all(snapshot.peer_links.as_deref().unwrap_or_default());
        self.activity.replace_all(&snapshot.activity);
        self.favorites.replace_all(snapshot.favorites.as_deref().unwrap_or_default());
        self.extras.hydrate(snapshot);
        self.usage.reset(snapshot.usage.as_ref());
        self.history.invalidate();
        self.supported_claude_version = Some(snapshot.supported_claude_version.clone());
        self.snoozes = snapshot.snoozes.clone().unwrap_or_default();
        self.resources = snapshot.resources.clone();
        self.sensitive = snapshot.sensitive.clone();
        if let Some(notify) = &snapshot.notify {
            self.extras.notify = Some(notify.clone());
        }
        if self.focus.agent.as_deref().is_some_and(|a| !self.agents.contains(a)) {
            self.focus.agent = None;
            changes.slices.insert(SliceMask::FOCUS);
        }
        self.sessions_loading = snapshot.loading == Some(true);
        self.has_data = true;
        changes.slices.insert(SliceMask(
            SliceMask::SNAPSHOT.0
                | SliceMask::TERMINALS.0
                | SliceMask::AGENTS.0
                | SliceMask::LINKS.0
                | SliceMask::ACTIVITY.0
                | SliceMask::EXTRAS.0
                | SliceMask::FAVORITES.0
                | SliceMask::LOADING.0
                | SliceMask::SETTINGS.0
                | SliceMask::USAGE.0,
        ));
    }

    fn flush_entities(&mut self, batch: &mut Batch<'_>, changes: &mut Changes) {
        if !batch.terminal_ops.is_empty() {
            let delta = self.terminals.apply_ops(&batch.terminal_ops);
            if !delta.is_empty() {
                changes.slices.insert(SliceMask::TERMINALS);
            }
            changes.terminals.merge(delta);
        }
        if !batch.agent_ops.is_empty() {
            let delta = self.agents.apply_ops(&batch.agent_ops);
            if !delta.is_empty() {
                changes.slices.insert(SliceMask::AGENTS);
            }
            changes.agents.merge(delta);
        }
        batch.terminal_ops.clear();
        batch.agent_ops.clear();
    }

    pub fn apply(&mut self, events: &[MonitorEvent], now_ms: i64) -> Changes {
        let mut changes = Changes::default();
        let mut batch = Batch { terminal_ops: Vec::new(), agent_ops: Vec::new(), removed_agents: HashSet::new(), activity: Vec::new(), spans: false };
        for event in events {
            self.apply_one(event, now_ms, &mut batch, &mut changes);
        }
        self.flush_entities(&mut batch, &mut changes);
        if self.focus.agent.as_deref().is_some_and(|a| batch.removed_agents.contains(a)) {
            self.focus.agent = None;
            changes.slices.insert(SliceMask::FOCUS);
        }
        let added = self.activity.push(&batch.activity);
        if added > 0 {
            changes.activity_appended += added;
            changes.slices.insert(SliceMask::ACTIVITY);
        }
        if batch.spans {
            self.tool_spans.touch();
            changes.slices.insert(SliceMask::TOOL_SPANS);
        }
        changes
    }

    fn apply_one<'a>(&mut self, event: &'a MonitorEvent, now_ms: i64, batch: &mut Batch<'a>, changes: &mut Changes) {
        use MonitorEvent as E;
        match event {
            E::Snapshot(snapshot) => {
                self.flush_entities(batch, changes);
                batch.removed_agents.clear();
                self.hydrate(snapshot, changes);
            }
            E::SessionsLoading(p) => {
                self.sessions_loading = p.loading;
                changes.slices.insert(SliceMask::LOADING);
            }
            E::TerminalCreated(t) => batch.terminal_ops.push(EntityOp::Upsert(t.as_ref())),
            E::TerminalUpdated(p) => batch.terminal_ops.push(EntityOp::Patch(p.as_ref())),
            E::TerminalRemoved(p) => {
                batch.terminal_ops.push(EntityOp::Remove(&p.id));
                if self.tool_spans.remove_terminal(&p.id) {
                    changes.tool_spans.remove(p.id.as_str().into());
                    batch.spans = true;
                }
                for id in self.peers.drop_terminal(&p.id) {
                    changes.links.remove(id.into());
                    changes.slices.insert(SliceMask::LINKS);
                }
            }
            E::ToolSpan(s) => {
                self.tool_spans.upsert(s);
                changes.tool_spans.upsert(s.terminal_id.as_str().into());
                batch.spans = true;
            }
            E::ToolSpansData(d) => {
                self.tool_spans.apply_data(d);
                match &d.terminal_id {
                    Some(id) => changes.tool_spans.upsert(id.as_str().into()),
                    None => self.tool_spans.terminals().for_each(|id| changes.tool_spans.upsert(id.into())),
                }
                d.spans.iter().for_each(|s| changes.tool_spans.upsert(s.terminal_id.as_str().into()));
                batch.spans = true;
            }
            E::AgentCreated(a) => batch.agent_ops.push(EntityOp::Upsert(a.as_ref())),
            E::AgentUpdated(p) => batch.agent_ops.push(EntityOp::Patch(p.as_ref())),
            E::AgentRemoved(p) => {
                batch.agent_ops.push(EntityOp::Remove(&p.id));
                batch.removed_agents.insert(&p.id);
            }
            E::LinkCreated(l) => {
                if self.peers.upsert(l, self.sessions_loading, now_ms) {
                    changes.links.upsert(l.id.as_str().into());
                    changes.slices.insert(SliceMask::LINKS);
                }
            }
            E::LinkUpdated(p) => {
                if self.peers.patch(p, self.sessions_loading, now_ms) {
                    changes.links.upsert(p.id.as_str().into());
                    changes.slices.insert(SliceMask::LINKS);
                }
            }
            E::LinkRemoved(p) => {
                if self.peers.remove(&p.id) {
                    changes.links.remove(p.id.as_str().into());
                    changes.slices.insert(SliceMask::LINKS);
                }
            }
            E::Activity(a) => batch.activity.push(a),
            E::FavoritesUpdated(f) => {
                self.favorites.replace_all(&f.favorites);
                changes.slices.insert(SliceMask::FAVORITES);
            }
            E::FavoriteRejected(r) => {
                self.favorites.reject(&r.dir, r.reason);
                changes.slices.insert(SliceMask::FAVORITES);
            }
            _ => changes.slices.insert(self.apply_extra(event)),
        }
    }

    fn apply_extra(&mut self, event: &MonitorEvent) -> SliceMask {
        use MonitorEvent as E;
        match event {
            E::JobsUpdated(j) => self.extras.jobs = j.jobs.clone(),
            E::LimitsUpdated(l) => self.extras.limits = Some(l.clone()),
            E::CodexLimitsUpdated(l) => self.extras.codex_limits = Some(l.clone()),
            E::ResponseUpdated(r) => self.extras.response = Some(r.clone()),
            E::ModelsUpdated(m) => self.extras.model_names = m.model_names.clone(),
            E::DiagnosticsData(d) => self.extras.diagnostics = Some(d.clone()),
            E::NotifySettings(n) => self.extras.notify = Some(n.clone()),
            E::NotifyTestResult(r) => self.extras.toast_test = Some(r.clone()),
            E::SnoozeUpdated(s) => {
                self.snoozes = s.snoozes.clone();
                return SliceMask::SETTINGS;
            }
            E::Resources(r) => {
                self.resources = Some(r.clone());
                return SliceMask::SETTINGS;
            }
            E::SensitiveSettings(s) => {
                self.sensitive = Some(s.clone());
                return SliceMask::SETTINGS;
            }
            E::UsageReset(u) => {
                self.usage.reset(Some(u));
                return SliceMask::USAGE;
            }
            E::UsageUpdated(u) => {
                self.usage.update(&u.buckets);
                return SliceMask::USAGE;
            }
            E::UsageScan(u) => {
                self.usage.set_scan(u);
                return SliceMask::USAGE;
            }
            E::UsageRoots(r) => {
                self.usage.set_roots(&r.roots);
                return SliceMask::USAGE;
            }
            E::HistoryData(h) => {
                self.history.set_sessions(&h.sessions);
                return SliceMask::HISTORY;
            }
            E::HistoryAdded(r) => {
                self.history.add(r);
                return SliceMask::HISTORY;
            }
            E::TimelineData(t) => {
                self.history.timeline = Some(std::sync::Arc::new(t.clone()));
                return SliceMask::HISTORY;
            }
            E::HeatmapData(h) => {
                self.history.heatmap = Some(std::sync::Arc::new(h.clone()));
                return SliceMask::HISTORY;
            }
            E::ToolStatsData(t) => {
                self.history.tool_stats = Some(std::sync::Arc::new(t.clone()));
                return SliceMask::HISTORY;
            }
            E::PromptSearchProgress(p) => {
                if let Some(next) = PromptSearchStore::progress(self.history.prompt_search.as_deref(), p) {
                    self.history.prompt_search = Some(std::sync::Arc::new(next));
                }
                return SliceMask::PROMPT_SEARCH;
            }
            E::PromptSearchDone(p) => {
                if let Some(next) = PromptSearchStore::done(self.history.prompt_search.as_deref(), p) {
                    self.history.prompt_search = Some(std::sync::Arc::new(next));
                }
                return SliceMask::PROMPT_SEARCH;
            }
            E::PromptSearchOpenResult(_)
            | E::TranscriptSearchProgress(_)
            | E::TranscriptSearchDone(_) => return SliceMask::SEARCH,
            _ => return SliceMask::REPLIES,
        }
        SliceMask::EXTRAS
    }
}
