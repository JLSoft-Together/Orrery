use std::collections::HashMap;

use core_store::model::TerminalStatus;
use core_vm::derive::inbox::InboxItem;
use core_vm::frame::VmSnapshot;

use super::inbox_feed::{idle_items, pane_index};
use super::vm::VmHandle;
use crate::sync::lock;

impl VmHandle {
    fn panes_of(&self, snap: &VmSnapshot) -> HashMap<String, String> {
        let ctx = lock(&self.inputs().inbox).clone();
        let rail = lock(&self.inputs().rail).clone();
        pane_index(&snap.state, &ctx, rail.as_deref(), &self.inputs().board.panes())
    }

    pub fn pane_of(&self, terminal_id: &str) -> Option<String> {
        self.panes_of(&self.snapshot()).remove(terminal_id)
    }

    pub fn turn_of(&self, terminal_id: &str) -> Option<(TerminalStatus, Option<String>)> {
        if let Some(m) = lock(&self.monitor).as_ref() {
            return m.turn_of(terminal_id);
        }
        self.snapshot().state.terminals.get(terminal_id).map(|t| (t.status, t.status_since.clone()))
    }

    pub fn idle_items(&self) -> Vec<InboxItem> {
        idle_items(&self.panes_of(&self.snapshot()), &|id| self.turn_of(id))
    }
}
