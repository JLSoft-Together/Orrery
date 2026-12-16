use std::collections::HashMap;

use crate::vm_tree_dto::{RailTreeDto, StatusCellDto};

use host_core::facade::{
    inbox_group_of, Aggregate, DayRow, EntityParts, Frame, GroupRow, HistoryParts, HeaderSlice, InboxAnswerPlan, InboxItem, LimitRisk, PreviousWindow, ProjectRow, RailCheckoutHead, RailDelta,
    RailFrame, RailGroup, RailGroupProject, RailHead, RailItem, RailPeer, RailRow, SeriesValues, UsageView, WorstLimit,
};
macro_rules! word {
    ($e:expr) => {
        match serde_json::to_value($e) {
            Ok(serde_json::Value::String(s)) => s,
            _ => String::new(),
        }
    };
}

fn ids(list: &[std::sync::Arc<str>]) -> Vec<String> {
    list.iter().map(|s| s.to_string()).collect()
}

#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct FrameDto {
    pub rev: u64,
    pub base_rev: u64,
    pub full: bool,
    pub stale: bool,
    pub urgent: bool,
    pub slices: u32,
    pub terminals: Vec<String>,
    pub terminals_removed: Vec<String>,
    pub terminal_order: Option<Vec<String>>,
    pub agents: Vec<String>,
    pub agents_removed: Vec<String>,
    pub links: Vec<String>,
    pub links_removed: Vec<String>,
    pub activity_appended: u32,
    pub header: Option<HeaderDto>,
    pub rail: Option<RailFrameDto>,
    pub tree: Option<RailTreeDto>,
    pub status_bar: Option<Vec<StatusCellDto>>,
    pub inbox: Option<Vec<InboxItemDto>>,
    pub usage: Option<UsageViewDto>,
    pub entities: Option<EntitiesDto>,
}

#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct EntitiesDto {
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
    pub history: Option<HistoryEntitiesDto>,
}

#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct HistoryEntitiesDto {
    pub sessions: Option<Vec<String>>,
    pub timeline: Option<String>,
    pub heatmap: Option<String>,
    pub tool_stats: Option<String>,
}

impl From<HistoryParts> for HistoryEntitiesDto {
    fn from(p: HistoryParts) -> Self {
        HistoryEntitiesDto { sessions: p.sessions, timeline: p.timeline, heatmap: p.heatmap, tool_stats: p.tool_stats }
    }
}

impl From<EntityParts> for EntitiesDto {
    fn from(p: EntityParts) -> Self {
        EntitiesDto {
            full: p.full,
            terminals: p.terminals,
            agents: p.agents,
            activity: p.activity,
            spans: p.spans,
            spans_removed: p.spans_removed,
            limits: p.limits,
            codex_limits: p.codex_limits,
            favorites: p.favorites,
            snoozes: p.snoozes,
            resources: p.resources,
            usage: p.usage,
            history: p.history.map(HistoryEntitiesDto::from),
        }
    }
}

impl From<Frame> for FrameDto {
    fn from(f: Frame) -> Self {
        let c = &f.frame.changes;
        let entities = f.entities().map(EntitiesDto::from);
        FrameDto {
            rev: f.frame.rev.0,
            base_rev: f.frame.base_rev.0,
            full: f.frame.full,
            stale: f.snapshot.stale,
            urgent: f.frame.urgent,
            slices: c.slices.0,
            terminals: ids(&c.terminals.upserted),
            terminals_removed: ids(&c.terminals.removed),
            terminal_order: f.frame.terminal_order.as_deref().map(ids),
            agents: ids(&c.agents.upserted),
            agents_removed: ids(&c.agents.removed),
            links: ids(&c.links.upserted),
            links_removed: ids(&c.links.removed),
            activity_appended: c.activity_appended,
            header: f.frame.header.as_ref().map(HeaderDto::from),
            rail: f.rail.as_ref().map(RailFrameDto::from),
            tree: f.tree.as_deref().map(RailTreeDto::from),
            status_bar: f.status_bar.as_deref().map(|l| l.iter().map(StatusCellDto::from).collect()),
            inbox: f.inbox.as_deref().map(|l| l.iter().map(InboxItemDto::from).collect()),
            usage: f.usage.as_deref().map(UsageViewDto::from),
            entities,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct WorstLimitDto {
    pub provider: String,
    pub key: String,
    pub left: i64,
    pub level: String,
}

#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct LimitRiskDto {
    pub provider: String,
    pub key: String,
    pub full_at_ms: i64,
}

#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct HeaderDto {
    pub needs: u32,
    pub running: u32,
    pub idle: u32,
    pub ended: u32,
    pub worst: Option<WorstLimitDto>,
    pub worst_stale: bool,
    pub risk: Option<LimitRiskDto>,
}

impl From<&WorstLimit> for WorstLimitDto {
    fn from(w: &WorstLimit) -> Self {
        WorstLimitDto { provider: word!(&w.provider), key: word!(&w.key), left: w.left, level: word!(&w.level) }
    }
}

impl From<&LimitRisk> for LimitRiskDto {
    fn from(r: &LimitRisk) -> Self {
        LimitRiskDto { provider: word!(&r.provider), key: word!(&r.key), full_at_ms: r.full_at_ms }
    }
}

impl From<&HeaderSlice> for HeaderDto {
    fn from(h: &HeaderSlice) -> Self {
        HeaderDto {
            needs: h.needs,
            running: h.running,
            idle: h.idle,
            ended: h.ended,
            worst: h.worst.as_ref().map(WorstLimitDto::from),
            worst_stale: h.worst_stale,
            risk: h.risk.as_ref().map(LimitRiskDto::from),
        }
    }
}

#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct RailPeerDto {
    pub dir: String,
    pub kind: String,
    pub other: Option<String>,
    pub name: String,
    pub inside: bool,
    pub peers: f64,
    pub n: f64,
    pub at: f64,
    pub until: f64,
}

impl From<&RailPeer> for RailPeerDto {
    fn from(p: &RailPeer) -> Self {
        RailPeerDto { dir: word!(&p.dir), kind: word!(&p.kind), other: p.other.clone(), name: p.name.clone(), inside: p.inside, peers: p.peers, n: p.n, at: p.at, until: p.until }
    }
}

#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct RailRowDto {
    pub key: String,
    pub pane_key: String,
    pub tab_key: String,
    pub kind: String,
    pub preset: String,
    pub agent: String,
    pub task: Option<String>,
    pub ordinal: String,
    pub state: String,
    pub subagents: f64,
    pub run: Option<String>,
    pub since: f64,
    pub focused: bool,
    pub tab_active: bool,
    pub group: Option<String>,
    pub twin: Option<String>,
    pub peer: Option<RailPeerDto>,
    pub project: Option<String>,
    pub sub: Option<String>,
}

impl From<&RailRow> for RailRowDto {
    fn from(r: &RailRow) -> Self {
        RailRowDto {
            key: r.key.clone(),
            pane_key: r.pane_key.clone(),
            tab_key: r.tab_key.clone(),
            kind: word!(&r.kind),
            preset: r.preset.clone(),
            agent: r.agent.clone(),
            task: r.task.clone(),
            ordinal: r.ordinal.clone(),
            state: r.state.as_str().to_owned(),
            subagents: r.subagents,
            run: r.run.as_ref().map(|x| word!(x)),
            since: r.since,
            focused: r.focused,
            tab_active: r.tab_active,
            group: r.group.clone(),
            twin: r.twin.clone(),
            peer: r.peer.as_ref().map(RailPeerDto::from),
            project: r.project.clone(),
            sub: r.sub.clone(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct RailGroupProjectDto {
    pub key: String,
    pub name: String,
    pub tone: f64,
    pub count: u32,
}

impl From<&RailGroupProject> for RailGroupProjectDto {
    fn from(p: &RailGroupProject) -> Self {
        RailGroupProjectDto { key: p.key.clone(), name: p.name.clone(), tone: p.tone, count: p.count as u32 }
    }
}

#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct RailGroupDto {
    pub key: String,
    pub tab_key: String,
    pub title: String,
    pub named: bool,
    pub count: u32,
    pub state: String,
    pub subagents: f64,
    pub folded: bool,
    pub tab_active: bool,
    pub focused: bool,
    pub pane_keys: Vec<String>,
    pub lead: Option<String>,
    pub peer: Option<RailPeerDto>,
    pub projects: Option<Vec<RailGroupProjectDto>>,
}

impl From<&RailGroup> for RailGroupDto {
    fn from(g: &RailGroup) -> Self {
        RailGroupDto {
            key: g.key.clone(),
            tab_key: g.tab_key.clone(),
            title: g.title.clone(),
            named: g.named,
            count: g.count as u32,
            state: g.state.as_str().to_owned(),
            subagents: g.subagents,
            folded: g.folded,
            tab_active: g.tab_active,
            focused: g.focused,
            pane_keys: g.pane_keys.clone(),
            lead: g.lead.clone(),
            peer: g.peer.as_ref().map(RailPeerDto::from),
            projects: g.projects.as_ref().map(|l| l.iter().map(RailGroupProjectDto::from).collect()),
        }
    }
}

#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct RailItemDto {
    pub key: String,
    pub kind: String,
    pub row: Option<RailRowDto>,
    pub group: Option<RailGroupDto>,
    pub project: Option<RailGroupProjectDto>,
}

impl From<&RailItem> for RailItemDto {
    fn from(i: &RailItem) -> Self {
        match i {
            RailItem::Group { key, group } => RailItemDto { key: key.clone(), kind: "group".into(), row: None, group: Some(group.into()), project: None },
            RailItem::Sub { key, project, group } => RailItemDto { key: key.clone(), kind: "sub".into(), row: None, group: Some(group.into()), project: Some(project.into()) },
            RailItem::Row { key, row, group } => RailItemDto { key: key.clone(), kind: "row".into(), row: Some(row.as_ref().into()), group: group.as_ref().map(RailGroupDto::from), project: None },
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct RailCheckoutDto {
    pub key: String,
    pub path: Option<String>,
    pub branch: Option<String>,
    pub worktree: bool,
    pub folder: bool,
    pub primary: bool,
    pub active: bool,
    pub items: Vec<String>,
}

impl From<&RailCheckoutHead> for RailCheckoutDto {
    fn from(k: &RailCheckoutHead) -> Self {
        RailCheckoutDto { key: k.key.clone(), path: k.path.clone(), branch: k.branch.clone(), worktree: k.worktree, folder: k.folder, primary: k.primary, active: k.active, items: k.items.clone() }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct RailHeadDto {
    pub key: String,
    pub name: String,
    pub root: Option<String>,
    pub live: bool,
    pub active: bool,
    pub needs: u32,
    pub failed: u32,
    pub tab_keys: Vec<String>,
    pub history: Vec<String>,
    pub checkouts: Vec<RailCheckoutDto>,
}

impl From<&RailHead> for RailHeadDto {
    fn from(h: &RailHead) -> Self {
        RailHeadDto {
            key: h.key.clone(),
            name: h.name.clone(),
            root: h.root.clone(),
            live: h.live,
            active: h.active,
            needs: h.needs as u32,
            failed: h.failed as u32,
            tab_keys: h.tab_keys.clone(),
            history: h.history.clone(),
            checkouts: h.checkouts.iter().map(RailCheckoutDto::from).collect(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct RailDeltaDto {
    pub upserted: Vec<RailItemDto>,
    pub removed: Vec<String>,
    pub order: Option<Vec<String>>,
}

impl From<&RailDelta> for RailDeltaDto {
    fn from(d: &RailDelta) -> Self {
        RailDeltaDto { upserted: d.upserted.iter().map(RailItemDto::from).collect(), removed: d.removed.clone(), order: d.order.clone() }
    }
}

#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct RailFrameDto {
    pub heads: Option<Vec<RailHeadDto>>,
    pub delta: RailDeltaDto,
}

impl From<&RailFrame> for RailFrameDto {
    fn from(r: &RailFrame) -> Self {
        RailFrameDto { heads: r.heads.as_ref().map(|l| l.iter().map(RailHeadDto::from).collect()), delta: (&r.delta).into() }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct InboxNoteDto {
    pub text: String,
    pub level: String,
    pub at: String,
    pub merged: u64,
}

#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct InboxItemDto {
    pub id: String,
    pub reason: String,
    pub group: String,
    pub terminal_id: Option<String>,
    pub pane_key: Option<String>,
    pub since: Option<String>,
    pub stamp: String,
    pub note: Option<InboxNoteDto>,
    pub question: Option<String>,
    pub file: Option<String>,
    pub peer: Option<String>,
}

impl From<&InboxItem> for InboxItemDto {
    fn from(i: &InboxItem) -> Self {
        InboxItemDto {
            id: i.id.clone(),
            reason: i.reason.as_str().to_owned(),
            group: word!(&inbox_group_of(i.reason)),
            terminal_id: i.terminal_id.clone(),
            pane_key: i.pane_key.clone(),
            since: i.since.clone(),
            stamp: i.stamp.clone(),
            note: i.note.as_ref().map(|n| InboxNoteDto { text: n.text.clone(), level: word!(&n.level), at: n.at.clone(), merged: n.merged }),
            question: i.question.clone(),
            file: i.file.clone(),
            peer: i.peer.clone(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct InboxAnswerOptionDto {
    pub index: i64,
    pub label: String,
    pub primary: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, uniffi::Enum)]
pub enum InboxAnswerPlanDto {
    Options { sig: String, stamp: String, options: Vec<InboxAnswerOptionDto> },
    Text { stamp: String },
}

impl From<InboxAnswerPlan> for InboxAnswerPlanDto {
    fn from(p: InboxAnswerPlan) -> Self {
        match p {
            InboxAnswerPlan::Options { sig, stamp, options } => {
                InboxAnswerPlanDto::Options { sig, stamp, options: options.into_iter().map(|o| InboxAnswerOptionDto { index: o.index, label: o.label, primary: o.primary }).collect() }
            }
            InboxAnswerPlan::Text { stamp } => InboxAnswerPlanDto::Text { stamp },
        }
    }
}

#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct AggregateDto {
    pub messages: u64,
    pub input: u64,
    pub output: u64,
    pub cache_write: u64,
    pub cache_read: u64,
    pub cost: f64,
    pub unpriced: u64,
}

impl From<&Aggregate> for AggregateDto {
    fn from(a: &Aggregate) -> Self {
        AggregateDto { messages: a.messages, input: a.input, output: a.output, cache_write: a.cache_write, cache_read: a.cache_read, cost: a.cost, unpriced: a.unpriced }
    }
}

#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct SeriesDto {
    pub input: f64,
    pub output: f64,
    pub cache_write: f64,
    pub cache_read: f64,
}

impl From<&SeriesValues> for SeriesDto {
    fn from(s: &SeriesValues) -> Self {
        SeriesDto { input: s.input, output: s.output, cache_write: s.cache_write, cache_read: s.cache_read }
    }
}

#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct DayRowDto {
    pub day: String,
    pub values: SeriesDto,
    pub total: f64,
}

#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct GroupRowDto {
    pub id: String,
    pub value: f64,
    pub agg: AggregateDto,
}

impl From<&GroupRow> for GroupRowDto {
    fn from(g: &GroupRow) -> Self {
        GroupRowDto { id: g.id.clone(), value: g.value, agg: (&g.agg).into() }
    }
}

#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct ProjectRowDto {
    pub id: String,
    pub folders: u32,
    pub drive: String,
    pub volume: u64,
    pub value: f64,
    pub models: u32,
    pub active_days: u32,
    pub last_day: String,
    pub agg: AggregateDto,
}

impl From<&ProjectRow> for ProjectRowDto {
    fn from(p: &ProjectRow) -> Self {
        ProjectRowDto {
            id: p.id.clone(),
            folders: p.folders as u32,
            drive: p.drive.clone(),
            volume: p.tokens,
            value: p.value,
            models: p.models as u32,
            active_days: p.active_days as u32,
            last_day: p.last_day.clone(),
            agg: (&p.agg).into(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct PreviousDto {
    pub from: String,
    pub to: String,
    pub totals: AggregateDto,
    pub value: f64,
}

impl From<&PreviousWindow> for PreviousDto {
    fn from(p: &PreviousWindow) -> Self {
        PreviousDto { from: p.from.clone(), to: p.to.clone(), totals: (&p.totals).into(), value: p.value }
    }
}

impl From<&DayRow> for DayRowDto {
    fn from(d: &DayRow) -> Self {
        DayRowDto { day: d.day.clone(), values: (&d.values).into(), total: d.total }
    }
}

#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct UsageViewDto {
    pub models: Vec<String>,
    pub projects: Vec<String>,
    pub model_slots: HashMap<String, u32>,
    pub start_day: String,
    pub selected_day: Option<String>,
    pub filtered: Vec<String>,
    pub visible_series: Vec<String>,
    pub totals: AggregateDto,
    pub series_totals: SeriesDto,
    pub hero_total: f64,
    pub previous: Option<PreviousDto>,
    pub daily: Vec<DayRowDto>,
    pub daily_average: Option<f64>,
    pub by_model: Vec<GroupRowDto>,
    pub by_project: Vec<GroupRowDto>,
    pub top_projects: Vec<GroupRowDto>,
    pub project_rows: Vec<ProjectRowDto>,
    pub today_cost: f64,
    pub today_volume: u64,
}

impl From<&UsageView> for UsageViewDto {
    fn from(u: &UsageView) -> Self {
        UsageViewDto {
            models: u.models.clone(),
            projects: u.projects.clone(),
            model_slots: u.model_slot.iter().map(|(k, v)| (k.clone(), v.map_or(0, |n| n as u32))).collect(),
            start_day: u.start_day.clone(),
            selected_day: u.selected_day.clone(),
            filtered: u.filtered.clone(),
            visible_series: u.visible_series.iter().map(|x| word!(x)).collect(),
            totals: (&u.totals).into(),
            series_totals: (&u.series_totals).into(),
            hero_total: u.hero_total,
            previous: u.previous.as_ref().map(PreviousDto::from),
            daily: u.daily.iter().map(DayRowDto::from).collect(),
            daily_average: u.daily_average,
            by_model: u.by_model.iter().map(GroupRowDto::from).collect(),
            by_project: u.by_project.iter().map(GroupRowDto::from).collect(),
            top_projects: u.top_projects.iter().map(GroupRowDto::from).collect(),
            project_rows: u.project_rows.iter().map(ProjectRowDto::from).collect(),
            today_cost: u.today_cost,
            today_volume: u.today_tokens,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use host_core::facade::{HeaderSlice, RailState};

    #[test]
    fn words_follow_the_wire_names() {
        assert_eq!(word!(&RailState::Asked), "asked");
        let h = HeaderDto::from(&HeaderSlice { needs: 2, ..HeaderSlice::default() });
        assert_eq!((h.needs, h.worst.is_none()), (2, true));
    }
}
