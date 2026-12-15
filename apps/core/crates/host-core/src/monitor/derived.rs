use std::sync::Arc;

use core_vm::derive::header::HeaderSlice;
use core_vm::derive::inbox::InboxItem;
use core_vm::derive::local::day_key;
use core_vm::derive::rail_tree::RailTree;
use core_vm::derive::statusbar::Cell;
use core_vm::derive::usage::UsageView;
use core_vm::frame::{DerivedView, SliceMask};
use core_vm::state::MonitorState;

use super::inbox_feed::build_inbox;
use super::inputs::{VmInputs, DIRTY_INBOX, DIRTY_MENUS, DIRTY_RAIL, DIRTY_STATUS, DIRTY_TREE, DIRTY_USAGE};
use super::status_feed::cells_of;
use super::tree_feed::tree_of;
use super::rail_feed::{RailFeed, RailFrame};
use crate::sync::lock;

#[derive(Debug, Clone, Default, PartialEq)]
pub struct DerivedOut {
    pub header: Option<HeaderSlice>,
    pub rail: Option<RailFrame>,
    pub tree: Option<Arc<RailTree>>,
    pub status_bar: Option<Arc<Vec<Cell>>>,
    pub inbox: Option<Arc<Vec<InboxItem>>>,
    pub usage: Option<Arc<UsageView>>,
}

impl DerivedOut {
    pub fn is_empty(&self) -> bool {
        self.header.is_none() && self.rail.is_none() && self.tree.is_none() && self.status_bar.is_none() && self.inbox.is_none() && self.usage.is_none()
    }
}

#[derive(Debug, Clone, Copy, Default)]
pub struct Trigger {
    pub slices: SliceMask,
    pub full: bool,
    pub dirty: u32,
    pub tick: bool,
}

#[derive(Default)]
pub struct Derived {
    header: Option<HeaderSlice>,
    header_at: i64,
    day: String,
    rail: RailFeed,
    rail_on: bool,
    tree: Option<Arc<RailTree>>,
    status_bar: Option<Arc<Vec<Cell>>>,
    inbox: Option<Arc<Vec<InboxItem>>>,
    usage: Option<Arc<UsageView>>,
}

fn any(slices: SliceMask, of: &[SliceMask]) -> bool {
    of.iter().any(|m| slices.contains(*m))
}

impl Derived {
    pub fn tick_due(&self, wall_ms: i64, every_ms: u64) -> bool {
        self.header.is_some() && wall_ms - self.header_at >= every_ms as i64
    }

    pub fn compute(&mut self, state: &MonitorState, inputs: &VmInputs, wall_ms: i64, t: Trigger) -> DerivedOut {
        let Trigger { slices, full, dirty, tick } = t;
        let mut out = DerivedOut::default();
        let today = day_key(wall_ms, &inputs.zone);
        let new_day = today != self.day;
        self.day = today.clone();
        if full || tick || self.header.is_none() || any(slices, &[SliceMask::TERMINALS, SliceMask::EXTRAS, SliceMask::SNAPSHOT]) {
            let next = HeaderSlice::derive(state, wall_ms, &inputs.zone);
            self.header_at = wall_ms;
            if full || self.header.as_ref() != Some(&next) {
                out.header = Some(next.clone());
            }
            self.header = Some(next);
        }
        let entities = full || any(slices, &[SliceMask::TERMINALS, SliceMask::AGENTS, SliceMask::SNAPSHOT]);
        if inputs.observed(DerivedView::Rail) {
            let fresh = !self.rail_on;
            if fresh {
                self.rail.reset();
                self.rail_on = true;
            }
            if fresh || entities || tick || dirty & (DIRTY_RAIL | DIRTY_TREE) != 0 {
                let ctx = lock(&inputs.rail).clone();
                let clusters = ctx.as_deref().map(|c| self.rail.clusters(state, c)).unwrap_or_default();
                let frame = self.rail.update_clusters(&clusters);
                if !frame.is_empty() || fresh {
                    out.rail = Some(frame);
                }
                let host = lock(&inputs.host).clone();
                let next = tree_of(&clusters, &inputs.tree.fold(), &host.machine_name, host.tasks, wall_ms as f64);
                if self.tree.as_deref() != Some(&next) {
                    let next = Arc::new(next);
                    self.tree = Some(next.clone());
                    out.tree = Some(next);
                }
            }
        } else if self.rail_on {
            self.rail.reset();
            self.rail_on = false;
            self.tree = None;
        }
        if full || tick || self.status_bar.is_none() || dirty & DIRTY_STATUS != 0 || any(slices, &[SliceMask::TERMINALS, SliceMask::EXTRAS, SliceMask::SETTINGS, SliceMask::SNAPSHOT]) {
            let host = lock(&inputs.host).clone();
            let next = cells_of(state, &host, wall_ms);
            if self.status_bar.as_deref() != Some(&next) {
                let next = Arc::new(next);
                self.status_bar = Some(next.clone());
                out.status_bar = Some(next);
            }
        }
        if inputs.observed(DerivedView::Inbox) {
            let fresh = self.inbox.is_none();
            if fresh || entities || tick || any(slices, &[SliceMask::SETTINGS]) || dirty & (DIRTY_INBOX | DIRTY_MENUS | DIRTY_RAIL) != 0 {
                let ctx = lock(&inputs.inbox).clone();
                let rail = lock(&inputs.rail).clone();
                let board = inputs.board.panes();
                let next = build_inbox(state, &ctx, rail.as_deref(), &board, wall_ms);
                if self.inbox.as_deref() != Some(&next) {
                    let next = Arc::new(next);
                    self.inbox = Some(next.clone());
                    out.inbox = Some(next);
                }
            }
        } else {
            self.inbox = None;
        }
        if inputs.observed(DerivedView::Usage) {
            let fresh = self.usage.is_none();
            if fresh || full || new_day || any(slices, &[SliceMask::USAGE]) || dirty & DIRTY_USAGE != 0 {
                let mut q = lock(&inputs.usage).clone();
                if q.today.is_empty() {
                    q.today = today;
                }
                let next = UsageView::compute(&state.usage.buckets, &state.usage.roots, &q);
                if self.usage.as_deref() != Some(&next) || fresh {
                    let next = Arc::new(next);
                    self.usage = Some(next.clone());
                    out.usage = Some(next);
                }
            }
        } else {
            self.usage = None;
        }
        out
    }
}
