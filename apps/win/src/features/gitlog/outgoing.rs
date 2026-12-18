use super::boundary::{boundary_at, display_of};
use super::view::LogView;
use core_vm::git_refs::{has_filters, outgoing_hashes};
use std::collections::HashSet;

impl LogView {
    pub(super) fn sync_outgoing(&mut self) {
        self.outgoing = match &self.state.refs {
            Some(refs) => outgoing_hashes(refs, &self.state.commits),
            None => HashSet::new(),
        };
        let head = self.state.refs.as_ref().and_then(|r| r.head.hash.as_deref());
        self.boundary = boundary_at(&self.state.commits, head, self.outgoing.len(), has_filters(&self.state.filters));
    }

    pub fn is_outgoing(&self, hash: &str) -> bool {
        self.outgoing.contains(hash)
    }

    pub fn boundary_row_index(&self) -> Option<usize> {
        self.boundary
    }

    pub(super) fn display_index(&self, commit: usize) -> usize {
        display_of(commit, self.boundary)
    }
}
