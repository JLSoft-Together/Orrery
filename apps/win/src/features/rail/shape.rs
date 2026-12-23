use std::collections::HashSet;

pub const WHY_REMOTE: &str = "rail.why.remote";
pub const WHY_SHARE: &str = "rail.why.share";
pub const WHY_NEED_TWO: &str = "rail.why.needTwo";
pub const WHY_SAME_TAB: &str = "rail.why.sameTab";
pub const WHY_ALONE: &str = "rail.why.alone";
pub const WHY_MAX: &str = "rail.why.maxGroups";
pub const WHY_NO_TARGET: &str = "rail.why.noTarget";
pub const WHY_NO_OTHERS: &str = "rail.why.noOthers";
pub const WHY_NOT_YET: &str = "rail.why.notYet";
pub const WHY_NOT_OPEN: &str = "rail.why.notOpen";
pub const WHY_ENDED: &str = "rail.why.ended";
pub const WHY_NO_CHANGES: &str = "rail.why.noChanges";
pub const WHY_PROJECT: &str = "rail.why.project";

pub const DEFAULT_MAX_GROUPS: usize = crate::vm::pref_defs::PANE_LIMIT as usize;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Gate {
    On,
    Off(&'static str),
}

impl Gate {
    pub fn is_on(self) -> bool {
        self == Gate::On
    }

    pub fn when(on: bool, why: &'static str) -> Gate {
        if on { Gate::On } else { Gate::Off(why) }
    }

    pub fn or(self, other: Gate) -> Gate {
        if self.is_on() { other } else { self }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RegroupOp {
    Merge(Vec<String>),
    Split(Vec<String>),
    MergeInto { id: String, onto: String },
    MoveTo { id: String, group: usize },
    Detach(String),
    Isolate(String),
    SplitBeside(String),
    SplitBelow(String),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RailAgent {
    Compact,
    CtxSources,
    TurnReview,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RailShape {
    pub groups: Vec<Vec<Option<String>>>,
    pub max_groups: usize,
}

impl Default for RailShape {
    fn default() -> RailShape {
        RailShape { groups: Vec::new(), max_groups: DEFAULT_MAX_GROUPS }
    }
}

impl RailShape {
    pub fn new(groups: Vec<Vec<Option<String>>>, max_groups: usize) -> RailShape {
        RailShape { groups, max_groups }
    }

    pub fn group_of(&self, id: &str) -> Option<usize> {
        self.groups.iter().position(|g| g.iter().any(|t| t.as_deref() == Some(id)))
    }

    pub fn is_open(&self, id: &str) -> bool {
        self.group_of(id).is_some()
    }

    pub fn open_ids(&self) -> HashSet<String> {
        self.groups.iter().flatten().flatten().cloned().collect()
    }

    pub fn tabs_in(&self, group: usize) -> usize {
        self.groups.get(group).map_or(0, Vec::len)
    }

    pub fn can_split_more(&self) -> bool {
        self.groups.len() < self.max_groups
    }

    pub fn peers(&self, id: &str) -> Vec<String> {
        let Some(g) = self.group_of(id) else { return Vec::new() };
        self.groups[g].iter().flatten().filter(|s| s.as_str() != id).cloned().collect()
    }

    pub fn move_targets(&self, id: &str) -> Vec<usize> {
        let own = self.group_of(id);
        (0..self.groups.len()).filter(|g| Some(*g) != own).collect()
    }

    pub fn group_label(&self, group: usize) -> Option<&str> {
        self.groups.get(group)?.iter().flatten().next().map(String::as_str)
    }

    pub fn group_gate(&self, ids: &[String]) -> Gate {
        let mut unique: Vec<&String> = Vec::new();
        for id in ids {
            if !unique.contains(&id) {
                unique.push(id);
            }
        }
        if unique.len() < 2 {
            return Gate::Off(WHY_NEED_TWO);
        }
        let mut slots: Vec<Option<usize>> = Vec::new();
        for id in &unique {
            let slot = self.group_of(id);
            if slot.is_none() || !slots.contains(&slot) {
                slots.push(slot);
            }
        }
        Gate::when(slots.len() > 1, WHY_SAME_TAB)
    }

    pub fn ungroup_gate(&self, ids: &[String]) -> Gate {
        let crowded = ids.iter().any(|id| self.group_of(id).is_some_and(|g| self.tabs_in(g) > 1));
        if !crowded {
            return Gate::Off(WHY_ALONE);
        }
        Gate::when(self.can_split_more(), WHY_MAX)
    }

    pub fn move_out_gate(&self, id: &str) -> Gate {
        let Some(g) = self.group_of(id) else { return Gate::Off(WHY_NOT_OPEN) };
        if self.tabs_in(g) < 2 {
            return Gate::Off(WHY_ALONE);
        }
        Gate::when(self.can_split_more(), WHY_MAX)
    }

    pub fn close_others_gate(&self, id: &str) -> Gate {
        Gate::when(!self.peers(id).is_empty(), WHY_NO_OTHERS)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn s(v: &[&[Option<&str>]], max: usize) -> RailShape {
        RailShape::new(v.iter().map(|g| g.iter().map(|t| t.map(str::to_owned)).collect()).collect(), max)
    }

    fn ids(v: &[&str]) -> Vec<String> {
        v.iter().map(|x| (*x).to_owned()).collect()
    }

    #[test]
    fn group_gate_needs_two_sessions_in_different_tabs() {
        let sh = s(&[&[Some("a"), Some("b")], &[Some("c")]], 4);
        assert_eq!(sh.group_gate(&ids(&["a"])), Gate::Off(WHY_NEED_TWO));
        assert_eq!(sh.group_gate(&ids(&["a", "a"])), Gate::Off(WHY_NEED_TWO));
        assert_eq!(sh.group_gate(&ids(&["a", "b"])), Gate::Off(WHY_SAME_TAB));
        assert_eq!(sh.group_gate(&ids(&["a", "c"])), Gate::On);
        assert_eq!(sh.group_gate(&ids(&["a", "zz"])), Gate::On);
        assert_eq!(sh.group_gate(&ids(&["y", "zz"])), Gate::On);
    }

    #[test]
    fn ungroup_gate_needs_a_crowded_tab_and_a_free_column() {
        let sh = s(&[&[Some("a"), Some("b")], &[Some("c")]], 4);
        assert_eq!(sh.ungroup_gate(&ids(&["a", "c"])), Gate::On);
        assert_eq!(sh.ungroup_gate(&ids(&["c"])), Gate::Off(WHY_ALONE));
        assert_eq!(sh.ungroup_gate(&ids(&["nope"])), Gate::Off(WHY_ALONE));
        let full = s(&[&[Some("a"), Some("b")], &[Some("c")]], 2);
        assert_eq!(full.ungroup_gate(&ids(&["a"])), Gate::Off(WHY_MAX));
        let shells = s(&[&[Some("a"), None]], 4);
        assert_eq!(shells.ungroup_gate(&ids(&["a"])), Gate::On);
    }

    #[test]
    fn row_gates_follow_the_open_tab_layout() {
        let sh = s(&[&[Some("a"), Some("b"), None], &[Some("c")]], 4);
        assert_eq!(sh.move_out_gate("a"), Gate::On);
        assert_eq!(sh.move_out_gate("c"), Gate::Off(WHY_ALONE));
        assert_eq!(sh.move_out_gate("x"), Gate::Off(WHY_NOT_OPEN));
        assert_eq!(sh.close_others_gate("a"), Gate::On);
        assert_eq!(sh.close_others_gate("c"), Gate::Off(WHY_NO_OTHERS));
        assert_eq!(sh.peers("a"), ids(&["b"]));
        assert_eq!(sh.move_targets("a"), vec![1]);
        assert_eq!(sh.move_targets("x"), vec![0, 1]);
        assert_eq!(sh.group_label(0), Some("a"));
        assert!(sh.is_open("c") && !sh.is_open("x"));
        assert_eq!(sh.open_ids().len(), 3);
        assert!(sh.can_split_more());
        assert!(!s(&[&[None], &[None]], 2).can_split_more());
    }

    #[test]
    fn gate_helpers_compose() {
        assert!(Gate::On.is_on());
        assert_eq!(Gate::when(false, WHY_MAX), Gate::Off(WHY_MAX));
        assert_eq!(Gate::Off(WHY_REMOTE).or(Gate::On), Gate::Off(WHY_REMOTE));
        assert_eq!(Gate::On.or(Gate::Off(WHY_MAX)), Gate::Off(WHY_MAX));
        assert_eq!(RailShape::default().max_groups, DEFAULT_MAX_GROUPS);
    }
}
