use std::sync::Arc;

use serde::Serialize;

pub use crate::derive::header::HeaderSlice;
pub use crate::entities::KeyDelta;
use crate::state::MonitorState;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default, Serialize)]
pub struct Rev(pub u64);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize)]
pub struct SliceMask(pub u32);

impl SliceMask {
    pub const SNAPSHOT: SliceMask = SliceMask(1);
    pub const TERMINALS: SliceMask = SliceMask(1 << 1);
    pub const AGENTS: SliceMask = SliceMask(1 << 2);
    pub const LINKS: SliceMask = SliceMask(1 << 3);
    pub const ACTIVITY: SliceMask = SliceMask(1 << 4);
    pub const TOOL_SPANS: SliceMask = SliceMask(1 << 5);
    pub const EXTRAS: SliceMask = SliceMask(1 << 6);
    pub const FAVORITES: SliceMask = SliceMask(1 << 7);
    pub const LOADING: SliceMask = SliceMask(1 << 8);
    pub const FOCUS: SliceMask = SliceMask(1 << 9);
    pub const USAGE: SliceMask = SliceMask(1 << 10);
    pub const HISTORY: SliceMask = SliceMask(1 << 11);
    pub const SEARCH: SliceMask = SliceMask(1 << 12);
    pub const SETTINGS: SliceMask = SliceMask(1 << 13);
    pub const REPLIES: SliceMask = SliceMask(1 << 14);
    pub const STALE: SliceMask = SliceMask(1 << 15);
    pub const PROMPT_SEARCH: SliceMask = SliceMask(1 << 16);

    pub fn contains(self, other: SliceMask) -> bool {
        self.0 & other.0 == other.0 && other.0 != 0
    }

    pub fn insert(&mut self, other: SliceMask) {
        self.0 |= other.0;
    }

    pub fn is_empty(self) -> bool {
        self.0 == 0
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct Changes {
    pub terminals: KeyDelta,
    pub agents: KeyDelta,
    pub links: KeyDelta,
    pub tool_spans: KeyDelta,
    pub activity_appended: u32,
    pub slices: SliceMask,
}

impl Changes {
    pub fn is_empty(&self) -> bool {
        self.terminals.is_empty() && self.agents.is_empty() && self.links.is_empty() && self.tool_spans.is_empty() && self.activity_appended == 0 && self.slices.is_empty()
    }

    pub fn merge(&mut self, other: Changes) {
        self.terminals.merge(other.terminals);
        self.agents.merge(other.agents);
        self.links.merge(other.links);
        self.tool_spans.merge(other.tool_spans);
        self.activity_appended = self.activity_appended.saturating_add(other.activity_appended);
        self.slices.insert(other.slices);
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Frame {
    pub rev: Rev,
    pub base_rev: Rev,
    pub full: bool,
    pub changes: Changes,
    pub terminal_order: Option<Vec<Arc<str>>>,
    pub order_changed: bool,
    pub header: Option<HeaderSlice>,
    pub urgent: bool,
}

impl Frame {
    pub fn merge(self, next: Frame) -> Frame {
        let full = self.full || next.full || self.rev != next.base_rev;
        let mut changes = self.changes;
        changes.merge(next.changes);
        Frame {
            rev: next.rev,
            base_rev: self.base_rev,
            full,
            changes,
            order_changed: self.order_changed || next.order_changed,
            terminal_order: next.terminal_order.or(self.terminal_order),
            header: next.header.or(self.header),
            urgent: self.urgent || next.urgent,
        }
    }
}

pub trait FrameSink: Send + Sync {
    fn on_frame(&self, frame: Frame);
}

pub type VmState = MonitorState;

#[derive(Debug, Clone, Default)]
pub struct VmSnapshot {
    pub rev: Rev,
    pub stale: bool,
    pub state: Arc<VmState>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum DerivedView {
    Header,
    Groups,
    Rail,
    Inbox,
    Usage,
}
