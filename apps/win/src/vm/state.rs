use super::dto::{Activity, Agent, Event, PlanLimits, Snapshot, Terminal, ToolSpan, UsageBucket, UsageScan, UsageSnapshot, apply_patch};
use super::dto_marks::{PortConflict, SnoozeEntry};
use std::collections::{BTreeMap, VecDeque};

pub const MAX_ACTIVITY: usize = 400;
pub const MAX_SPANS: usize = 4000;
const SPAN_SCAN: usize = 512;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct UsageState {
    pub buckets: BTreeMap<String, UsageBucket>,
    pub scan: Option<UsageScan>,
    pub received: bool,
    pub rev: u64,
}

impl UsageState {
    fn reset(&mut self, s: UsageSnapshot) {
        self.buckets = s.buckets.into_iter().map(|b| (b.key.clone(), b)).collect();
        self.scan = Some(s.scan);
        self.received = true;
        self.rev += 1;
    }

    fn update(&mut self, list: Vec<UsageBucket>) {
        for b in list {
            self.buckets.insert(b.key.clone(), b);
        }
        self.received = true;
        self.rev += 1;
    }
}

#[derive(Clone, Debug, Default)]
pub struct MonitorState {
    pub terminals: Vec<Terminal>,
    pub agents: Vec<Agent>,
    pub activity: VecDeque<Activity>,
    pub limits: Option<PlanLimits>,
    pub codex_limits: Option<PlanLimits>,
    pub ram_bytes: Option<f64>,
    pub spans: VecDeque<ToolSpan>,
    pub usage: UsageState,
    pub conflicts: Vec<PortConflict>,
    pub snoozes: BTreeMap<String, SnoozeEntry>,
    pub jobs: Vec<core_vm::derive::recap::BackgroundJob>,
    pub rev: u64,
}

fn upsert<T>(list: &mut Vec<T>, item: T, id: impl Fn(&T) -> &str) {
    let key = id(&item).to_owned();
    match list.iter_mut().find(|x| id(x) == key) {
        Some(slot) => *slot = item,
        None => list.push(item),
    }
}

impl MonitorState {
    pub fn from_snapshot(s: Snapshot) -> MonitorState {
        let mut m = MonitorState::default();
        m.apply(Event::Snapshot(Box::new(s)));
        m
    }

    pub fn terminal(&self, id: &str) -> Option<&Terminal> {
        self.terminals.iter().find(|t| t.id == id)
    }

    pub fn main_agent(&self, terminal_id: &str) -> Option<&Agent> {
        self.agents.iter().find(|a| a.terminal_id == terminal_id && a.role == "main")
    }

    pub fn activity_for<'a>(&'a self, terminal_id: &'a str) -> impl Iterator<Item = &'a Activity> + 'a {
        self.activity.iter().filter(move |a| a.terminal_id.as_deref() == Some(terminal_id))
    }

    pub fn spans_for<'a>(&'a self, terminal_id: &'a str) -> impl Iterator<Item = &'a ToolSpan> + 'a {
        self.spans.iter().filter(move |s| s.terminal_id == terminal_id)
    }

    fn upsert_span(&mut self, span: ToolSpan) {
        let n = self.spans.len();
        if let Some(slot) = self.spans.iter_mut().rev().take(SPAN_SCAN).find(|s| s.id == span.id) {
            *slot = span;
            return;
        }
        if n >= MAX_SPANS {
            self.spans.pop_front();
        }
        self.spans.push_back(span);
    }

    pub fn to_snapshot(&self) -> Snapshot {
        Snapshot {
            terminals: self.terminals.clone(),
            agents: self.agents.clone(),
            activity: self.activity.iter().cloned().collect(),
            limits: self.limits.clone(),
            codex_limits: self.codex_limits.clone(),
            resources: None,
            usage: None,
            snoozes: Some(self.snoozes.clone()).filter(|m| !m.is_empty()),
        }
    }

    pub fn apply(&mut self, ev: Event) -> bool {
        match ev {
            Event::Snapshot(s) => {
                let s = *s;
                self.terminals = s.terminals;
                self.agents = s.agents;
                self.activity = s.activity.into_iter().rev().take(MAX_ACTIVITY).rev().collect();
                self.limits = s.limits;
                self.codex_limits = s.codex_limits;
                let res = s.resources.unwrap_or_default();
                self.ram_bytes = res.totals.map(|t| t.ram_bytes);
                self.conflicts = res.conflicts;
                self.snoozes = s.snoozes.unwrap_or_default();
                if let Some(u) = s.usage {
                    self.usage.reset(u);
                }
            }
            Event::TerminalUpsert(t) => upsert(&mut self.terminals, t, |t| &t.id),
            Event::TerminalPatch(p) => {
                let Some(id) = p.get("id").and_then(|v| v.as_str()) else { return false };
                let Some(slot) = self.terminals.iter_mut().find(|t| t.id == id) else { return false };
                let Some(next) = apply_patch(slot, &p) else { return false };
                *slot = next;
            }
            Event::TerminalRemoved(id) => {
                self.terminals.retain(|t| t.id != id);
                self.agents.retain(|a| a.terminal_id != id);
                self.spans.retain(|s| s.terminal_id != id);
            }
            Event::AgentUpsert(a) => upsert(&mut self.agents, a, |a| &a.id),
            Event::AgentPatch(p) => {
                let Some(id) = p.get("id").and_then(|v| v.as_str()) else { return false };
                let Some(slot) = self.agents.iter_mut().find(|a| a.id == id) else { return false };
                let Some(next) = apply_patch(slot, &p) else { return false };
                *slot = next;
            }
            Event::AgentRemoved(id) => self.agents.retain(|a| a.id != id),
            Event::Activity(a) => {
                self.activity.push_back(a);
                while self.activity.len() > MAX_ACTIVITY {
                    self.activity.pop_front();
                }
            }
            Event::Limits(l) => self.limits = Some(l),
            Event::CodexLimits(l) => self.codex_limits = Some(l),
            Event::Resources(r) => {
                self.ram_bytes = r.totals.map(|t| t.ram_bytes);
                self.conflicts = r.conflicts;
            }
            Event::Snoozes(m) => self.snoozes = m,
            Event::Jobs(j) => self.jobs = j,
            Event::ToolSpan(s) => self.upsert_span(s),
            Event::ToolSpans(list) => {
                for s in list {
                    self.upsert_span(s);
                }
            }
            Event::UsageReset(u) => self.usage.reset(u),
            Event::UsageUpdated(list) => self.usage.update(list),
            Event::UsageScan(s) => {
                self.usage.scan = Some(s);
                self.usage.rev += 1;
            }
        }
        self.rev += 1;
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::vm::dto::parse_frame;
    use serde_json::json;

    fn term(id: &str, status: &str) -> Terminal {
        Terminal { id: id.into(), title: id.into(), status: status.into(), ..Default::default() }
    }

    #[test]
    fn snapshot_then_incremental() {
        let mut s = MonitorState::from_snapshot(Snapshot { terminals: vec![term("a", "idle")], ..Default::default() });
        assert!(s.apply(Event::TerminalUpsert(term("b", "working"))));
        let frame = json!({"seq": 2, "events": [{"type": "terminal.updated", "payload": {"id": "a", "status": "waiting"}}]}).to_string();
        for ev in parse_frame(&frame) {
            s.apply(ev);
        }
        assert_eq!(s.terminal("a").map(|t| t.status.as_str()), Some("waiting"));
        assert_eq!(s.terminals.len(), 2);
        s.apply(Event::TerminalRemoved("a".into()));
        assert!(s.terminal("a").is_none());
    }

    #[test]
    fn patch_for_unknown_id_is_noop() {
        let mut s = MonitorState::default();
        let p = json!({"id": "x", "status": "idle"}).as_object().cloned().unwrap_or_default();
        assert!(!s.apply(Event::TerminalPatch(p)));
        assert_eq!(s.rev, 0);
    }

    #[test]
    fn spans_upsert_by_id_and_drop_with_terminal() {
        let mut s = MonitorState::from_snapshot(Snapshot { terminals: vec![term("a", "working")], ..Default::default() });
        let span = |id: &str, end: Option<&str>| ToolSpan { id: id.into(), terminal_id: "a".into(), tool: "Read".into(), end: end.map(Into::into), ..Default::default() };
        s.apply(Event::ToolSpan(span("1", None)));
        s.apply(Event::ToolSpans(vec![span("1", Some("e")), span("2", None)]));
        assert_eq!(s.spans.len(), 2);
        assert_eq!(s.spans[0].end.as_deref(), Some("e"));
        assert_eq!(s.spans_for("a").count(), 2);
        s.apply(Event::TerminalRemoved("a".into()));
        assert!(s.spans.is_empty());
        for i in 0..(MAX_SPANS + 5) {
            s.apply(Event::ToolSpan(span(&i.to_string(), None)));
        }
        assert_eq!(s.spans.len(), MAX_SPANS);
        let b = |k: &str, n: u64| UsageBucket { key: k.into(), messages: n, ..Default::default() };
        s.apply(Event::UsageReset(UsageSnapshot { buckets: vec![b("x", 1)], ..Default::default() }));
        s.apply(Event::UsageUpdated(vec![b("x", 3), b("y", 1)]));
        assert_eq!(s.usage.buckets.len(), 2);
        assert_eq!(s.usage.buckets["x"].messages, 3);
        assert!(s.usage.received);
    }

    #[test]
    fn activity_is_capped() {
        let mut s = MonitorState::default();
        for i in 0..(MAX_ACTIVITY + 10) {
            s.apply(Event::Activity(Activity { id: i.to_string(), ..Default::default() }));
        }
        assert_eq!(s.activity.len(), MAX_ACTIVITY);
        assert_eq!(s.activity.front().map(|a| a.id.as_str()), Some("10"));
    }
}
