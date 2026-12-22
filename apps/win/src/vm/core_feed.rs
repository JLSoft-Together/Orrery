use super::dto::Event;
use super::feed::{Memo, Parts, UsageParts, events};
use super::history_feed::HistoryFeed;
use super::host_view::{HostFeed, HostHeader, InboxEntry, RailHeadView, RailPart};
use host_core::facade::{Frame, RailFrame, SliceMask, VmSnapshot};
use serde::Serialize;
use serde_json::Value;

#[derive(Default)]
pub struct Feeder {
    memo: Memo,
}

pub struct Converted {
    pub events: Vec<Event>,
    pub host: HostFeed,
}

fn val<T: Serialize + ?Sized>(t: &T) -> Option<Value> {
    serde_json::to_value(t).ok()
}

fn vals<'a, T: Serialize + 'a>(it: impl Iterator<Item = &'a T>) -> Vec<Value> {
    it.filter_map(|t| val(t)).collect()
}

pub fn parts(vf: &Frame, snap: &VmSnapshot) -> Parts {
    let ch = &vf.frame.changes;
    let st = &snap.state;
    let full = vf.frame.full || ch.slices.contains(SliceMask::SNAPSHOT);
    let has = |m: SliceMask| full || ch.slices.contains(m);
    let mut p = Parts { full, ..Parts::default() };
    if full {
        p.terminals = vals(st.terminals.values().map(|t| t.as_ref()));
        p.agents = vals(st.agents.values().map(|a| a.as_ref()));
        p.activity = vals(st.activity.items().iter().rev().map(|a| a.as_ref()));
    } else {
        p.terminals = ch.terminals.upserted.iter().filter_map(|id| st.terminals.get(id)).filter_map(|t| val(t.as_ref())).collect();
        p.terminals_removed = ch.terminals.removed.iter().map(|id| id.to_string()).collect();
        p.agents = ch.agents.upserted.iter().filter_map(|id| st.agents.get(id)).filter_map(|a| val(a.as_ref())).collect();
        p.agents_removed = ch.agents.removed.iter().map(|id| id.to_string()).collect();
        let n = (ch.activity_appended as usize).min(st.activity.items().len());
        p.activity = vals(st.activity.items()[..n].iter().rev().map(|a| a.as_ref()));
    }
    if has(SliceMask::EXTRAS) {
        p.limits = st.extras.limits.as_ref().and_then(val);
        p.codex_limits = st.extras.codex_limits.as_ref().and_then(val);
        p.jobs = val(&st.extras.jobs);
    }
    if has(SliceMask::SETTINGS) {
        p.resources = st.resources.clone();
        p.snoozes = val(&st.snoozes);
    }
    if has(SliceMask::TOOL_SPANS) {
        p.spans = Some(st.tool_spans.spans_for(None).iter().filter_map(|s| val(s.as_ref())).collect());
    }
    if has(SliceMask::USAGE) {
        p.usage = Some(UsageParts { buckets: vals(st.usage.buckets.iter()), scan: st.usage.scan.as_ref().and_then(val) });
    }
    p
}

fn rail_part(r: &RailFrame) -> RailPart {
    RailPart {
        heads: r.heads.as_ref().map(|h| h.iter().filter_map(val).filter_map(|v| serde_json::from_value::<RailHeadView>(v).ok()).collect()),
        upserted: r.delta.upserted.iter().filter_map(|i| val(i).map(|v| (i.key().to_owned(), v))).collect(),
        removed: r.delta.removed.clone(),
        order: r.delta.order.clone(),
    }
}

fn entries(items: &[host_core::facade::InboxItem]) -> Vec<InboxEntry> {
    items
        .iter()
        .map(|i| InboxEntry {
            id: i.id.clone(),
            stamp: i.stamp.clone(),
            reason: val(&i.reason).and_then(|v| v.as_str().map(str::to_owned)).unwrap_or_default(),
            terminal_id: i.terminal_id.clone(),
            pane_key: i.pane_key.clone(),
            question: i.question.clone(),
        })
        .collect()
}

fn history_part(vf: &Frame, snap: &VmSnapshot) -> HistoryFeed {
    let ch = &vf.frame.changes;
    let full = vf.frame.full || ch.slices.contains(SliceMask::SNAPSHOT);
    let core = full || ch.slices.contains(SliceMask::HISTORY);
    let search = full || ch.slices.contains(SliceMask::PROMPT_SEARCH);
    let h = &snap.state.history;
    HistoryFeed {
        sessions: (core && h.loaded).then(|| vals(h.sessions.iter())),
        timeline: h.timeline.as_ref().filter(|_| core).and_then(|t| val(t.as_ref())),
        heatmap: h.heatmap.as_ref().filter(|_| core).and_then(|t| val(t.as_ref())),
        tool_stats: h.tool_stats.as_ref().filter(|_| core).and_then(|t| val(t.as_ref())),
        search: h.prompt_search.as_ref().filter(|_| search).and_then(|t| val(t.as_ref())),
    }
}

pub fn host_feed(vf: &Frame, snap: &VmSnapshot) -> HostFeed {
    let extras = vf.frame.full || vf.frame.changes.slices.contains(SliceMask::SNAPSHOT) || vf.frame.changes.slices.contains(SliceMask::EXTRAS);
    HostFeed {
        notify: snap.state.extras.notify.as_ref().filter(|_| extras).and_then(val).map(Box::new),
        stale: vf.frame.changes.slices.contains(SliceMask::STALE).then_some(snap.stale),
        order: vf.frame.terminal_order.as_ref().map(|o| o.iter().map(|s| s.to_string()).collect()),
        header: vf.frame.header.as_ref().and_then(val).and_then(|v| serde_json::from_value::<HostHeader>(v).ok()),
        rail: vf.rail.as_ref().filter(|r| !r.is_empty()).map(rail_part),
        inbox: vf.inbox.as_ref().map(|i| entries(i)),
        usage: vf.usage.as_ref().and_then(|u| val(u.as_ref())),
        history: history_part(vf, snap),
    }
}

impl Feeder {
    pub fn convert(&mut self, vf: &Frame) -> Converted {
        let snap: &VmSnapshot = &vf.snapshot;
        Converted { events: events(parts(vf, snap), &mut self.memo), host: host_feed(vf, snap) }
    }
}
