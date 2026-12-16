use core_vm::frame::{Changes, SliceMask};
use std::collections::BTreeSet;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum VmChanged {
    Slices(SliceMask),
    Rows(Vec<String>),
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Touched {
    pub rows: BTreeSet<String>,
    pub slices: SliceMask,
}

impl Touched {
    pub fn of(changes: &Changes, full: bool) -> Touched {
        let mut t = Touched { rows: BTreeSet::new(), slices: changes.slices };
        if full {
            t.slices.insert(SliceMask::SNAPSHOT);
            return t;
        }
        for d in [&changes.terminals, &changes.agents] {
            t.rows.extend(d.upserted.iter().chain(d.removed.iter()).map(|id| id.to_string()));
        }
        t
    }

    pub fn is_empty(&self) -> bool {
        self.rows.is_empty() && self.slices.is_empty()
    }

    pub fn merge(&mut self, other: Touched) {
        self.rows.extend(other.rows);
        self.slices.insert(other.slices);
    }

    pub fn events(self) -> Vec<VmChanged> {
        let mut out = Vec::new();
        if !self.slices.is_empty() {
            out.push(VmChanged::Slices(self.slices));
        }
        if !self.rows.is_empty() {
            out.push(VmChanged::Rows(self.rows.into_iter().collect()));
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn upsert(ids: &[&str]) -> Changes {
        let mut c = Changes::default();
        c.terminals.upserted = ids.iter().map(|s| (*s).into()).collect();
        c
    }

    #[test]
    fn empty_changes_are_empty() {
        assert!(Touched::of(&Changes::default(), false).is_empty());
    }

    #[test]
    fn rows_cover_upserted_and_removed_of_both_kinds() {
        let mut c = upsert(&["a"]);
        c.terminals.removed = vec!["b".into()];
        c.agents.upserted = vec!["a".into(), "c".into()];
        let t = Touched::of(&c, false);
        assert_eq!(t.rows.into_iter().collect::<Vec<_>>(), ["a", "b", "c"]);
    }

    #[test]
    fn full_frame_reports_snapshot_not_rows() {
        let t = Touched::of(&upsert(&["a"]), true);
        assert!(t.rows.is_empty());
        assert!(t.slices.contains(SliceMask::SNAPSHOT));
    }

    #[test]
    fn merge_unions_rows_and_slices() {
        let mut a = Touched::of(&upsert(&["a"]), false);
        let mut c = upsert(&["b"]);
        c.slices.insert(SliceMask::EXTRAS);
        a.merge(Touched::of(&c, false));
        assert_eq!(a.rows.len(), 2);
        assert!(a.slices.contains(SliceMask::EXTRAS));
        assert_eq!(a.events().len(), 2);
    }
}
