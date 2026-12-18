use super::view::LogView;
use core_vm::git_refs::outgoing_hashes;
use std::collections::HashSet;

impl LogView {
    pub(super) fn sync_outgoing(&mut self) {
        self.outgoing = match &self.state.refs {
            Some(refs) => outgoing_hashes(refs, &self.state.commits),
            None => HashSet::new(),
        };
    }

    pub fn is_outgoing(&self, hash: &str) -> bool {
        self.outgoing.contains(hash)
    }
}
