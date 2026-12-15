use serde::{Deserialize, Serialize};

use super::{recent_first, status_group_of, AttnKind, LayoutSection, LiveMode, LiveRow, STATUS_GROUPS};
use crate::derive::rail::RailState;
use crate::js::js_space;
use crate::text::fold;
use crate::workspace::num::write_f64;

pub fn detail_of(state: RailState, tool: Option<&str>, wait_text: Option<&str>, state_text: Option<&str>) -> Option<String> {
    if state == RailState::Working {
        if let Some(t) = tool.filter(|t| !t.is_empty()) {
            return Some(t.to_string());
        }
    }
    let text = if state == RailState::Asked { wait_text.or(state_text) } else { state_text };
    text.map(|t| if t.is_empty() { String::new() } else { t.replace(" · ", ", ") })
}

pub fn compact_elapsed(ms: f64) -> String {
    let s = (ms.max(0.0) / 1000.0).floor() as i64;
    if s < 1 {
        return String::new();
    }
    if s < 60 {
        return format!("{s}s");
    }
    let m = s / 60;
    if m < 10 {
        return format!("{m}m {:02}s", s % 60);
    }
    if m < 60 {
        return format!("{m}m");
    }
    let h = m / 60;
    if h < 24 {
        return format!("{h}h {:02}m", m % 60);
    }
    format!("{}d", h / 24)
}

pub fn time_label(since: f64, now_ms: f64) -> String {
    if since > 0.0 {
        compact_elapsed(now_ms - since)
    } else {
        String::new()
    }
}

fn job_key(label: &str) -> String {
    label.to_lowercase()
}

pub fn layout_of(rows: &[LiveRow], mode: LiveMode, cluster_order: &[String]) -> Vec<LayoutSection> {
    let mut sections = Vec::new();
    match mode {
        LiveMode::Job => {
            let mut groups: Vec<(String, Vec<LiveRow>)> = Vec::new();
            for r in rows {
                let key = r.job.as_deref().filter(|j| !j.is_empty()).map(job_key).unwrap_or_default();
                match groups.iter_mut().find(|(k, _)| *k == key) {
                    Some((_, items)) => items.push(r.clone()),
                    None => groups.push((key, vec![r.clone()])),
                }
            }
            let none = groups.iter().position(|(k, _)| k.is_empty()).map(|i| groups.remove(i));
            groups.extend(none);
            for (key, items) in groups {
                sections.push(LayoutSection { id: format!("j:{key}"), keys: recent_first(&items).into_iter().map(|r| r.key).collect() });
            }
        }
        LiveMode::Project => {
            for key in cluster_order {
                let keys: Vec<String> = rows.iter().filter(|r| &r.cluster_key == key).map(|r| r.key.clone()).collect();
                if !keys.is_empty() {
                    sections.push(LayoutSection { id: format!("p:{key}"), keys });
                }
            }
        }
        LiveMode::Status => {
            for g in STATUS_GROUPS {
                let mine: Vec<LiveRow> = rows.iter().filter(|r| status_group_of(r.state) == Some(g)).cloned().collect();
                let keys: Vec<String> = recent_first(&mine).into_iter().map(|r| r.key).collect();
                if !keys.is_empty() {
                    sections.push(LayoutSection { id: format!("s:{}", g.as_str()), keys });
                }
            }
        }
    }
    sections
}

pub fn needs_layout(needs: &[LiveRow]) -> Vec<LayoutSection> {
    if needs.is_empty() {
        return Vec::new();
    }
    vec![LayoutSection { id: "needs".into(), keys: needs.iter().map(|r| r.key.clone()).collect() }]
}

pub fn freeze_layout(prev: Option<&[LayoutSection]>, next: &[LayoutSection], hold: bool) -> Vec<LayoutSection> {
    let Some(prev) = prev.filter(|_| hold) else { return next.to_vec() };
    let next_keys: Vec<&String> = next.iter().flat_map(|s| &s.keys).collect();
    let mut placed: Vec<String> = Vec::new();
    let mut out: Vec<LayoutSection> = Vec::new();
    for s in prev {
        let keys: Vec<String> = s.keys.iter().filter(|k| next_keys.contains(k)).cloned().collect();
        placed.extend(keys.iter().cloned());
        out.push(LayoutSection { id: s.id.clone(), keys });
    }
    for s in next {
        let fresh: Vec<String> = s.keys.iter().filter(|k| !placed.contains(k)).cloned().collect();
        if fresh.is_empty() {
            continue;
        }
        match out.iter_mut().find(|o| o.id == s.id) {
            Some(at) => at.keys.extend(fresh),
            None => out.push(LayoutSection { id: s.id.clone(), keys: fresh }),
        }
    }
    out.retain(|s| !s.keys.is_empty());
    out
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CollapsedProject {
    pub cluster_key: String,
    pub name: String,
    #[serde(serialize_with = "write_f64")]
    pub tone: f64,
    pub rows: Vec<LiveRow>,
    pub needs: usize,
    pub failed: usize,
}

pub fn collapsed_projects(rows: &[LiveRow], cluster_order: &[String], snoozed: &dyn Fn(&str) -> bool) -> Vec<CollapsedProject> {
    let mut out = Vec::new();
    for key in cluster_order {
        let mine: Vec<LiveRow> = rows.iter().filter(|r| &r.cluster_key == key).cloned().collect();
        let Some(first) = mine.first() else { continue };
        let live: Vec<&LiveRow> = mine.iter().filter(|r| r.attn.is_some() && !snoozed(&r.key)).collect();
        out.push(CollapsedProject {
            cluster_key: key.clone(),
            name: first.cluster_name.clone(),
            tone: first.tone,
            needs: live.iter().filter(|r| r.attn != Some(AttnKind::Error)).count(),
            failed: live.iter().filter(|r| r.attn == Some(AttnKind::Error)).count(),
            rows: mine,
        });
    }
    out
}

pub fn is_signal_edge(prev: Option<RailState>, next: RailState) -> bool {
    prev.is_some_and(|p| p != next) && matches!(next, RailState::Asked | RailState::Failed)
}

pub fn filter_rows(rows: &[LiveRow], query: &str) -> Vec<LiveRow> {
    let q = fold(query);
    let words: Vec<&str> = q.split(js_space).filter(|w| !w.is_empty()).collect();
    if words.is_empty() {
        return rows.to_vec();
    }
    rows.iter()
        .filter(|r| {
            let hay = fold(&format!("{} {} {}", r.title, r.cluster_name, r.branch.as_deref().unwrap_or("")));
            words.iter().all(|w| hay.contains(w))
        })
        .cloned()
        .collect()
}
