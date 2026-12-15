use std::collections::{HashMap, HashSet};

use core_store::extra::{ToolOutcome, ToolSpan};
use core_store::model::AgentRole;
use core_store::Agent;
use serde::Serialize;

use crate::collate::locale_compare;
use crate::derive::header::js_round;
use crate::entities::parse_ms;

pub const WINDOWS: [u32; 3] = [15, 30, 60];
const MIN_MS: f64 = 60_000.0;

pub trait TreeNode {
    fn node_id(&self) -> &str;
    fn parent(&self) -> Option<&str>;
    fn is_main(&self) -> bool;
}

impl TreeNode for Agent {
    fn node_id(&self) -> &str {
        &self.id
    }
    fn parent(&self) -> Option<&str> {
        self.parent_id.as_deref()
    }
    fn is_main(&self) -> bool {
        self.role == AgentRole::Main
    }
}

pub fn tree_order<A: TreeNode>(agents: &[A]) -> Vec<(usize, u32)> {
    let main = agents.iter().position(TreeNode::is_main);
    let ids: HashSet<&str> = agents.iter().map(TreeNode::node_id).collect();
    let root = main.map_or("", |i| agents[i].node_id());
    let mut children: HashMap<&str, Vec<usize>> = HashMap::new();
    for (i, a) in agents.iter().enumerate() {
        if Some(i) == main {
            continue;
        }
        let parent = match a.parent() {
            Some(p) if !p.is_empty() && p != a.node_id() && ids.contains(p) => p,
            _ => root,
        };
        children.entry(parent).or_default().push(i);
    }
    let mut out = Vec::new();
    let mut seen: HashSet<&str> = HashSet::new();
    let mut stack: Vec<(&str, u32, usize)> = vec![(root, 1, 0)];
    while let Some((id, depth, at)) = stack.pop() {
        let Some(kids) = children.get(id) else { continue };
        let Some(&child) = kids.get(at) else { continue };
        stack.push((id, depth, at + 1));
        let cid = agents[child].node_id();
        if !seen.insert(cid) {
            continue;
        }
        out.push((child, depth));
        stack.push((cid, depth + 1, 0));
    }
    for (i, a) in agents.iter().enumerate() {
        if Some(i) != main && !seen.contains(a.node_id()) {
            out.push((i, 1));
        }
    }
    out
}

fn start_ms(s: &ToolSpan) -> f64 {
    parse_ms(&s.start)
}

fn open(s: &ToolSpan) -> bool {
    s.end.as_deref().is_none_or(str::is_empty)
}

pub fn spans_in_window<'a>(spans: impl IntoIterator<Item = &'a ToolSpan>, from_ms: f64) -> Vec<&'a ToolSpan> {
    let mut out: Vec<&ToolSpan> = spans.into_iter().filter(|s| open(s) || s.end.as_deref().map_or(f64::NAN, parse_ms) >= from_ms).collect();
    out.sort_by(|a, b| (start_ms(a) - start_ms(b)).partial_cmp(&0.0).unwrap_or(std::cmp::Ordering::Equal));
    out
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Bar<'a> {
    pub span: &'a ToolSpan,
    pub left: f64,
    pub width: f64,
    pub running: bool,
}

fn clamp(v: f64) -> f64 {
    v.clamp(0.0, 100.0)
}

pub fn lane_layout<'a>(spans: &[&'a ToolSpan], from_ms: f64, now_ms: f64) -> Vec<Bar<'a>> {
    let range = (now_ms - from_ms).max(1.0);
    spans
        .iter()
        .map(|span| {
            let running = open(span);
            let start = from_ms.max(start_ms(span));
            let end = if running { now_ms } else { now_ms.min(span.end.as_deref().map_or(f64::NAN, parse_ms)) };
            let left = clamp((start - from_ms) / range * 100.0);
            let width = (100.0 - left).min(clamp((end - start) / range * 100.0));
            Bar { span, left, width, running }
        })
        .collect()
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Lane<'a, A> {
    pub agent_id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub agent: Option<&'a A>,
    pub depth: u32,
    pub spans: Vec<&'a ToolSpan>,
}

pub fn lanes_for<'a, A: TreeNode>(spans: &'a [ToolSpan], agents: &'a [A]) -> Vec<Lane<'a, A>> {
    let mut order: Vec<&str> = Vec::new();
    let mut by_agent: HashMap<&str, Vec<&ToolSpan>> = HashMap::new();
    for s in spans {
        by_agent
            .entry(s.agent_id.as_str())
            .or_insert_with(|| {
                order.push(&s.agent_id);
                Vec::new()
            })
            .push(s);
    }
    let mut lanes = Vec::new();
    let mut known: HashSet<&str> = HashSet::new();
    let mut add = |agent: &'a A, depth: u32, lanes: &mut Vec<Lane<'a, A>>| {
        known.insert(agent.node_id());
        if let Some(own) = by_agent.get(agent.node_id()).filter(|v| !v.is_empty()) {
            lanes.push(Lane { agent_id: agent.node_id().to_string(), agent: Some(agent), depth, spans: own.clone() });
        }
    };
    if let Some(main) = agents.iter().find(|a| a.is_main()) {
        add(main, 0, &mut lanes);
    }
    for (i, depth) in tree_order(agents) {
        add(&agents[i], depth, &mut lanes);
    }
    for id in order {
        if !known.contains(id) {
            lanes.push(Lane { agent_id: id.to_string(), agent: None, depth: 1, spans: by_agent.remove(id).unwrap_or_default() });
        }
    }
    lanes
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ToolStat {
    pub tool: String,
    pub calls: usize,
    pub errors: usize,
    pub error_rate: f64,
    pub interrupted: usize,
    pub running: usize,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub p50: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub p95: Option<f64>,
    pub total_ms: f64,
    pub warn: bool,
}

pub fn percentile(sorted_ms: &[f64], p: f64) -> Option<f64> {
    if sorted_ms.is_empty() {
        return None;
    }
    let i = ((p / 100.0 * sorted_ms.len() as f64).ceil() - 1.0).max(0.0) as usize;
    sorted_ms.get(i).copied()
}

pub fn tool_stats(spans: &[&ToolSpan], now_ms: f64) -> Vec<ToolStat> {
    let mut order: Vec<&str> = Vec::new();
    let mut groups: HashMap<&str, Vec<&ToolSpan>> = HashMap::new();
    for s in spans {
        groups
            .entry(s.tool.as_str())
            .or_insert_with(|| {
                order.push(&s.tool);
                Vec::new()
            })
            .push(s);
    }
    let mut stats = Vec::new();
    for tool in order {
        let list = &groups[tool];
        let (mut ok, mut errors, mut interrupted, mut running) = (0usize, 0usize, 0usize, 0usize);
        let mut total_ms = 0.0;
        let mut durations: Vec<f64> = Vec::new();
        for s in list {
            let start = start_ms(s);
            if open(s) {
                running += 1;
                total_ms += (now_ms - start).max(0.0);
                continue;
            }
            let ms = (s.end.as_deref().map_or(f64::NAN, parse_ms) - start).max(0.0);
            total_ms += ms;
            match s.outcome {
                Some(ToolOutcome::Interrupted) => interrupted += 1,
                Some(ToolOutcome::Ok) => {
                    ok += 1;
                    durations.push(ms);
                }
                Some(ToolOutcome::Error) => {
                    errors += 1;
                    durations.push(ms);
                }
                None => {}
            }
        }
        durations.sort_by(f64::total_cmp);
        let done = ok + errors;
        let error_rate = if done > 0 { errors as f64 / done as f64 } else { 0.0 };
        stats.push(ToolStat {
            tool: tool.to_string(),
            calls: list.len(),
            errors,
            error_rate,
            interrupted,
            running,
            p50: percentile(&durations, 50.0),
            p95: percentile(&durations, 95.0),
            total_ms,
            warn: errors >= 3 && error_rate >= 0.2,
        });
    }
    stats.sort_by(|a, b| b.total_ms.partial_cmp(&a.total_ms).unwrap_or(std::cmp::Ordering::Equal).then_with(|| locale_compare(&a.tool, &b.tool)));
    stats
}

pub fn ticks(from_ms: f64, now_ms: f64, window_min: u32) -> Vec<f64> {
    let step = f64::from(if window_min == 60 { 10 } else { 5 }) * MIN_MS;
    let mut out = Vec::new();
    let mut t = (from_ms / step).ceil() * step;
    while t <= now_ms {
        out.push(t);
        t += step;
    }
    out
}

pub fn format_ms(ms: f64) -> String {
    if ms < 1000.0 {
        return format!("{} ms", js_round(ms));
    }
    if ms < MIN_MS {
        return format!("{:.1} s", ms / 1000.0);
    }
    let total = js_round(ms / 1000.0) as i64;
    format!("{}m {}s", total / 60, total % 60)
}
