use core_vm::notify::grouping::{group_counts, group_lead, group_names, group_tag, is_merged, join_group, GroupMember, GroupState, GROUP_NAMES_SHOWN, GROUP_WINDOW_MS};

#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct NotifyGroupMemberDto {
    pub id: String,
    pub name: String,
    pub waiting: bool,
}

#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct NotifyGroupStateDto {
    pub started_at_ms: f64,
    pub members: Vec<NotifyGroupMemberDto>,
}

#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct NotifyGroupDto {
    pub state: NotifyGroupStateDto,
    pub merged: bool,
    pub done: u32,
    pub waiting: u32,
    pub names_shown: String,
    pub names_more: u32,
    pub tag: String,
    pub lead_id: Option<String>,
}

fn member_in(m: NotifyGroupMemberDto) -> GroupMember {
    GroupMember { id: m.id, name: m.name, waiting: m.waiting }
}

fn member_out(m: &GroupMember) -> NotifyGroupMemberDto {
    NotifyGroupMemberDto { id: m.id.clone(), name: m.name.clone(), waiting: m.waiting }
}

fn count(n: f64) -> u32 {
    if n.is_finite() && n > 0.0 {
        n.min(u32::MAX as f64) as u32
    } else {
        0
    }
}

#[uniffi::export]
pub fn notify_group_window_ms() -> f64 {
    GROUP_WINDOW_MS
}

#[uniffi::export]
pub fn notify_group_names_shown() -> u32 {
    GROUP_NAMES_SHOWN as u32
}

#[uniffi::export]
pub fn notify_group_join(state: Option<NotifyGroupStateDto>, at_ms: f64, member: NotifyGroupMemberDto) -> NotifyGroupDto {
    let before = state.map(|s| GroupState { started_at: s.started_at_ms, members: s.members.into_iter().map(member_in).collect() });
    let next = join_group(before.as_ref(), at_ms, member_in(member));
    let counts = group_counts(&next);
    let names = group_names(&next);
    NotifyGroupDto {
        merged: is_merged(&next),
        done: count(counts.done),
        waiting: count(counts.waiting),
        names_shown: names.shown,
        names_more: count(names.more),
        tag: group_tag(&next),
        lead_id: group_lead(&next).map(|m| m.id.clone()),
        state: NotifyGroupStateDto { started_at_ms: next.started_at, members: next.members.iter().map(member_out).collect() },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn m(id: &str, waiting: bool) -> NotifyGroupMemberDto {
        NotifyGroupMemberDto { id: id.into(), name: id.to_uppercase(), waiting }
    }

    #[test]
    fn single_then_merged_inside_window() {
        let a = notify_group_join(None, 1_000.0, m("a", false));
        assert!(!a.merged);
        assert_eq!(a.tag, "ccm-group|1000");
        let b = notify_group_join(Some(a.state), 5_000.0, m("b", true));
        assert!(b.merged);
        assert_eq!((b.done, b.waiting), (1, 1));
        assert_eq!(b.lead_id.as_deref(), Some("b"));
        assert_eq!(b.names_shown, "A, B");
        assert_eq!(b.tag, "ccm-group|1000");
    }

    #[test]
    fn window_closes_and_same_member_counts_once() {
        let a = notify_group_join(None, 0.0, m("a", false));
        let again = notify_group_join(Some(a.state.clone()), 100.0, m("a", true));
        assert!(!again.merged);
        assert_eq!((again.done, again.waiting), (0, 1));
        let late = notify_group_join(Some(a.state), notify_group_window_ms() + 1.0, m("b", false));
        assert!(!late.merged);
        assert_eq!(late.state.started_at_ms, notify_group_window_ms() + 1.0);
    }

    #[test]
    fn names_cap_and_more() {
        let mut s = None;
        let mut last = None;
        for (i, id) in ["a", "b", "c", "d", "e", "f"].iter().enumerate() {
            let g = notify_group_join(s, i as f64, m(id, false));
            s = Some(g.state.clone());
            last = Some(g);
        }
        let g = last.expect("group");
        assert_eq!(g.names_shown, "A, B, C, D");
        assert_eq!(g.names_more, 2);
        assert_eq!(g.done, 6);
        assert_eq!(notify_group_names_shown(), 4);
    }
}
