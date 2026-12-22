use super::dto::{Activity, Agent, Event, PlanLimits, Resources, Snapshot, Terminal, ToolSpan, UsageBucket, UsageScan, UsageSnapshot};
use serde::de::DeserializeOwned;
use serde_json::Value;
use std::collections::{HashMap, HashSet};
use std::hash::{DefaultHasher, Hash, Hasher};

#[derive(Default)]
pub struct Memo(HashMap<String, u64>);

fn digest(v: &Value) -> u64 {
    let mut h = DefaultHasher::new();
    v.to_string().hash(&mut h);
    h.finish()
}

impl Memo {
    pub fn changed(&mut self, key: &str, v: &Value) -> bool {
        let next = digest(v);
        self.0.insert(key.to_owned(), next) != Some(next)
    }

    pub fn clear(&mut self) {
        self.0.clear();
    }

    pub fn keep(&mut self, prefix: &str, live: &HashSet<String>) {
        self.0.retain(|k, _| k.strip_prefix(prefix).is_none_or(|id| live.contains(id)));
    }

    pub fn len(&self) -> usize {
        self.0.len()
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
}

#[derive(Default)]
pub struct UsageParts {
    pub buckets: Vec<Value>,
    pub scan: Option<Value>,
}

#[derive(Default)]
pub struct Parts {
    pub full: bool,
    pub terminals: Vec<Value>,
    pub terminals_removed: Vec<String>,
    pub agents: Vec<Value>,
    pub agents_removed: Vec<String>,
    pub activity: Vec<Value>,
    pub limits: Option<Value>,
    pub codex_limits: Option<Value>,
    pub resources: Option<Value>,
    pub snoozes: Option<Value>,
    pub jobs: Option<Value>,
    pub spans: Option<Vec<Value>>,
    pub usage: Option<UsageParts>,
}

fn parse<T: DeserializeOwned>(v: Value) -> Option<T> {
    serde_json::from_value(v).ok()
}

fn parse_all<T: DeserializeOwned>(list: Vec<Value>) -> Vec<T> {
    list.into_iter().filter_map(parse).collect()
}

fn id_of(v: &Value, key: &str) -> Option<String> {
    v.get(key)?.as_str().map(str::to_owned)
}

fn fresh(memo: &mut Memo, prefix: &str, key: &str, list: Vec<Value>) -> Vec<Value> {
    let live: HashSet<String> = list.iter().filter_map(|v| id_of(v, key)).collect();
    let out = list.into_iter().filter(|v| id_of(v, key).is_some_and(|id| memo.changed(&format!("{prefix}{id}"), v))).collect();
    memo.keep(prefix, &live);
    out
}

fn once<T: DeserializeOwned>(memo: &mut Memo, key: &str, v: Option<Value>) -> Option<T> {
    let v = v?;
    memo.changed(key, &v).then(|| parse(v)).flatten()
}

fn full_events(p: Parts, memo: &mut Memo) -> Vec<Event> {
    memo.clear();
    let spans = p.spans.map(|s| fresh(memo, "s:", "id", s)).unwrap_or_default();
    let usage = p.usage.map(|u| {
        let buckets = fresh(memo, "u:", "key", u.buckets);
        UsageSnapshot { buckets: parse_all::<UsageBucket>(buckets), scan: u.scan.and_then(parse::<UsageScan>).unwrap_or_default() }
    });
    let limits = p.limits.inspect(|v| {
        memo.changed("limits", v);
    });
    let codex = p.codex_limits.inspect(|v| {
        memo.changed("codex", v);
    });
    let resources = p.resources.inspect(|v| {
        memo.changed("resources", v);
    });
    let snoozes = p.snoozes.inspect(|v| {
        memo.changed("snoozes", v);
    });
    let snap = Snapshot {
        terminals: parse_all::<Terminal>(p.terminals),
        agents: parse_all::<Agent>(p.agents),
        activity: parse_all::<Activity>(p.activity),
        limits: limits.and_then(parse::<PlanLimits>),
        codex_limits: codex.and_then(parse::<PlanLimits>),
        resources: resources.and_then(parse::<Resources>),
        usage,
        snoozes: snoozes.and_then(parse).filter(|m: &std::collections::BTreeMap<_, _>| !m.is_empty()),
    };
    let mut out = vec![Event::Snapshot(Box::new(snap))];
    out.extend(once(memo, "jobs", p.jobs).map(Event::Jobs));
    let spans: Vec<ToolSpan> = parse_all(spans);
    if !spans.is_empty() {
        out.push(Event::ToolSpans(spans));
    }
    out
}

pub fn events(p: Parts, memo: &mut Memo) -> Vec<Event> {
    if p.full {
        return full_events(p, memo);
    }
    let mut out = Vec::new();
    out.extend(parse_all::<Terminal>(p.terminals).into_iter().map(Event::TerminalUpsert));
    out.extend(p.terminals_removed.into_iter().map(Event::TerminalRemoved));
    out.extend(parse_all::<Agent>(p.agents).into_iter().map(Event::AgentUpsert));
    out.extend(p.agents_removed.into_iter().map(Event::AgentRemoved));
    out.extend(parse_all::<Activity>(p.activity).into_iter().map(Event::Activity));
    out.extend(once::<PlanLimits>(memo, "limits", p.limits).map(Event::Limits));
    out.extend(once::<PlanLimits>(memo, "codex", p.codex_limits).map(Event::CodexLimits));
    out.extend(once::<Resources>(memo, "resources", p.resources).map(Event::Resources));
    out.extend(once(memo, "snoozes", p.snoozes).map(Event::Snoozes));
    out.extend(once(memo, "jobs", p.jobs).map(Event::Jobs));
    if let Some(spans) = p.spans {
        let spans: Vec<ToolSpan> = parse_all(fresh(memo, "s:", "id", spans));
        if !spans.is_empty() {
            out.push(Event::ToolSpans(spans));
        }
    }
    if let Some(u) = p.usage {
        let buckets: Vec<UsageBucket> = parse_all(fresh(memo, "u:", "key", u.buckets));
        if !buckets.is_empty() {
            out.push(Event::UsageUpdated(buckets));
        }
        out.extend(once::<UsageScan>(memo, "scan", u.scan).map(Event::UsageScan));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn term(id: &str, status: &str) -> Value {
        json!({"id": id, "title": id, "status": status, "processId": 7})
    }

    #[test]
    fn full_frame_is_one_snapshot_plus_spans_and_usage() {
        let mut memo = Memo::default();
        let p = Parts {
            full: true,
            terminals: vec![term("a", "idle"), term("b", "working")],
            agents: vec![json!({"id": "g1", "terminalId": "a", "role": "main", "status": "idle"})],
            activity: vec![json!({"id": "x1", "at": "t", "kind": "tool.start"})],
            limits: Some(json!({"fiveHour": {"usedPct": 12.0}})),
            spans: Some(vec![json!({"id": "s1", "terminalId": "a", "tool": "Read", "start": "t"})]),
            usage: Some(UsageParts { buckets: vec![json!({"key": "k", "messages": 2})], scan: Some(json!({"state": "done"})) }),
            ..Parts::default()
        };
        let evs = events(p, &mut memo);
        assert_eq!(evs.len(), 2);
        let Event::Snapshot(s) = &evs[0] else { panic!("no snapshot") };
        assert_eq!(s.terminals.len(), 2);
        assert_eq!(s.terminals[1].process_id, Some(7));
        assert_eq!(s.agents[0].terminal_id, "a");
        assert_eq!(s.activity.len(), 1);
        assert!(s.limits.as_ref().is_some_and(|l| l.five_hour.is_some()));
        assert_eq!(s.usage.as_ref().map(|u| (u.buckets.len(), u.scan.state.as_str())), Some((1, "done")));
        assert!(matches!(&evs[1], Event::ToolSpans(l) if l.len() == 1));
    }

    #[test]
    fn incremental_frame_maps_each_slice() {
        let mut memo = Memo::default();
        let p = Parts {
            terminals: vec![term("a", "waiting")],
            terminals_removed: vec!["z".into()],
            agents_removed: vec!["g9".into()],
            activity: vec![json!({"id": "x2", "at": "t", "kind": "k"})],
            snoozes: Some(json!({"snoozes": {}})),
            ..Parts::default()
        };
        let evs = events(p, &mut memo);
        assert!(matches!(&evs[0], Event::TerminalUpsert(t) if t.status == "waiting"));
        assert_eq!(evs[1], Event::TerminalRemoved("z".into()));
        assert_eq!(evs[2], Event::AgentRemoved("g9".into()));
        assert!(matches!(&evs[3], Event::Activity(a) if a.id == "x2"));
    }

    #[test]
    fn jobs_reach_the_state_from_full_and_delta_frames() {
        let mut memo = Memo::default();
        let mut state = crate::vm::state::MonitorState::default();
        let one = json!([{"id": "aaaa", "state": "blocked"}]);
        for ev in events(Parts { full: true, jobs: Some(one.clone()), ..Parts::default() }, &mut memo) {
            state.apply(ev);
        }
        assert_eq!(state.jobs.len(), 1);
        assert!(events(Parts { jobs: Some(one), ..Parts::default() }, &mut memo).is_empty());
        for ev in events(Parts { jobs: Some(json!([])), ..Parts::default() }, &mut memo) {
            state.apply(ev);
        }
        assert!(state.jobs.is_empty());
    }

    #[test]
    fn unchanged_spans_usage_and_limits_are_not_resent() {
        let mut memo = Memo::default();
        let span = |end: Option<&str>| json!({"id": "s1", "terminalId": "a", "tool": "Read", "start": "t", "end": end});
        let frame = |end: Option<&str>| Parts {
            spans: Some(vec![span(end)]),
            usage: Some(UsageParts { buckets: vec![json!({"key": "k", "messages": 1})], scan: Some(json!({"state": "scan"})) }),
            limits: Some(json!({"fiveHour": {"usedPct": 3.0}})),
            ..Parts::default()
        };
        assert_eq!(events(frame(None), &mut memo).len(), 4);
        assert!(events(frame(None), &mut memo).is_empty());
        let again = events(frame(Some("e")), &mut memo);
        assert_eq!(again.len(), 1);
        assert!(matches!(&again[0], Event::ToolSpans(l) if l[0].end.as_deref() == Some("e")));
    }

    #[test]
    fn memo_forgets_spans_that_left_the_state() {
        let mut memo = Memo::default();
        let two = Parts { spans: Some(vec![json!({"id": "a"}), json!({"id": "b"})]), ..Parts::default() };
        events(two, &mut memo);
        assert_eq!(memo.len(), 2);
        let one = Parts { spans: Some(vec![json!({"id": "b"})]), ..Parts::default() };
        assert!(events(one, &mut memo).is_empty());
        assert_eq!(memo.len(), 1);
    }

    #[test]
    fn a_full_frame_resets_the_memo_and_bad_items_are_skipped() {
        let mut memo = Memo::default();
        events(Parts { limits: Some(json!({"fiveHour": {"usedPct": 1.0}})), ..Parts::default() }, &mut memo);
        let evs = events(Parts { full: true, terminals: vec![json!("junk"), term("a", "idle")], ..Parts::default() }, &mut memo);
        let Event::Snapshot(s) = &evs[0] else { panic!("no snapshot") };
        assert_eq!(s.terminals.len(), 1);
        let after = events(Parts { limits: Some(json!({"fiveHour": {"usedPct": 1.0}})), ..Parts::default() }, &mut memo);
        assert_eq!(after.len(), 1);
    }
}
