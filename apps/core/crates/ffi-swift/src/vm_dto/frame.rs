use crate::vm_tree_dto::{RailTreeDto, StatusCellDto};

use super::header::HeaderDto;
use super::inbox::InboxItemDto;
use super::rail::RailFrameDto;
use super::usage::UsageViewDto;
use host_core::facade::{EntityParts, Frame, HistoryParts, SliceMask};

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
    pub notify: Option<String>,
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
    pub prompt_search: Option<String>,
}

impl From<HistoryParts> for HistoryEntitiesDto {
    fn from(p: HistoryParts) -> Self {
        HistoryEntitiesDto { sessions: p.sessions, timeline: p.timeline, heatmap: p.heatmap, tool_stats: p.tool_stats, prompt_search: p.prompt_search }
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
        let extras = f.frame.full || c.slices.contains(SliceMask::SNAPSHOT) || c.slices.contains(SliceMask::EXTRAS);
        let notify = f.snapshot.state.extras.notify.as_ref().filter(|_| extras).and_then(|n| serde_json::to_string(n).ok());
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
            notify,
        }
    }
}
