use super::boundary::{boundary_at, display_with_top};
use super::view::LogView;
use core_vm::git_refs::{Tracking, has_filters, outgoing_hashes, tracking};
use std::collections::HashSet;

impl LogView {
    pub(super) fn sync_outgoing(&mut self) {
        self.outgoing = match &self.state.refs {
            Some(refs) => outgoing_hashes(refs, &self.state.commits),
            None => HashSet::new(),
        };
        let head = self.state.refs.as_ref().and_then(|r| r.head.hash.as_deref());
        let filtered = has_filters(&self.state.filters);
        self.boundary = boundary_at(&self.state.commits, head, self.outgoing.len(), filtered);
        self.tracking = self.state.refs.as_ref().and_then(tracking);
        self.incoming = !filtered && !self.state.commits.is_empty() && self.tracking.as_ref().is_some_and(|t| t.behind > 0);
        self.drop_stale_range();
    }

    pub fn is_outgoing(&self, hash: &str) -> bool {
        self.outgoing.contains(hash)
    }

    pub fn boundary_row_index(&self) -> Option<usize> {
        self.boundary
    }

    pub fn incoming_row_shown(&self) -> bool {
        self.incoming
    }

    pub(super) fn tracking_info(&self) -> Option<&Tracking> {
        self.tracking.as_ref()
    }

    pub(super) fn display_index(&self, commit: usize) -> usize {
        display_with_top(commit, self.incoming, self.boundary)
    }
}
