use core_vm::git_refs::LogCommit;
use core_vm::graph::{GraphEdge, GraphRow, Half, MAX_LANES};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Slot {
    Incoming,
    Boundary,
    Commit(usize),
}

pub fn boundary_at(commits: &[LogCommit], head: Option<&str>, outgoing: usize, filtered: bool) -> Option<usize> {
    if outgoing == 0 || filtered {
        return None;
    }
    let head = head?;
    commits.iter().position(|c| c.hash == head)
}

pub fn slot_at(display: usize, boundary: Option<usize>) -> Slot {
    match boundary {
        Some(at) if display == at => Slot::Boundary,
        Some(at) if display > at => Slot::Commit(display - 1),
        _ => Slot::Commit(display),
    }
}

pub fn slot_with_top(display: usize, top: bool, boundary: Option<usize>) -> Slot {
    match (top, display) {
        (true, 0) => Slot::Incoming,
        (true, d) => slot_at(d - 1, boundary),
        (false, d) => slot_at(d, boundary),
    }
}

pub fn display_with_top(commit: usize, top: bool, boundary: Option<usize>) -> usize {
    display_of(commit, boundary) + usize::from(top)
}

pub fn len_with_top(commits: usize, top: bool, boundary: Option<usize>) -> usize {
    display_len(commits, boundary) + usize::from(top)
}

pub fn incoming_graph(first: &GraphRow) -> GraphRow {
    let edge = GraphEdge { from: first.lane, to: first.lane, color: first.color, half: Half::Bottom };
    GraphRow { lane: first.lane, color: first.color, edges: vec![edge], width: first.lane + 1 }
}

pub fn display_of(commit: usize, boundary: Option<usize>) -> usize {
    match boundary {
        Some(at) if commit >= at => commit + 1,
        _ => commit,
    }
}

pub fn display_len(commits: usize, boundary: Option<usize>) -> usize {
    commits + usize::from(boundary.is_some())
}

fn waiting_in_lane(head: &GraphRow) -> bool {
    head.edges.iter().any(|e| e.half == Half::Top && e.from == head.lane)
}

fn pass_through(head: &GraphRow) -> Vec<GraphEdge> {
    let mut out: Vec<GraphEdge> = Vec::new();
    for e in head.edges.iter().filter(|e| e.half == Half::Top) {
        for half in [Half::Top, Half::Bottom] {
            let edge = GraphEdge { from: e.from, to: e.from, color: e.color, half };
            if !out.contains(&edge) {
                out.push(edge);
            }
        }
    }
    out
}

fn node_lane(head: &GraphRow) -> usize {
    if waiting_in_lane(head) { head.width.min(MAX_LANES - 1) } else { head.lane }
}

pub fn boundary_graph(head: &GraphRow) -> GraphRow {
    let lane = node_lane(head);
    let mut edges = pass_through(head);
    edges.push(GraphEdge { from: lane, to: head.lane, color: head.color, half: Half::Bottom });
    let width = edges.iter().fold(lane + 1, |w, e| w.max(e.from + 1).max(e.to + 1));
    GraphRow { lane, color: head.color, edges, width }
}

pub fn head_graph(head: &GraphRow) -> GraphRow {
    if waiting_in_lane(head) {
        return head.clone();
    }
    let mut row = head.clone();
    row.edges.push(GraphEdge { from: head.lane, to: head.lane, color: head.color, half: Half::Top });
    row
}

#[cfg(test)]
mod tests {
    use super::*;

    fn commit(hash: &str) -> LogCommit {
        LogCommit { hash: hash.into(), parents: Vec::new(), author: String::new(), email: String::new(), time: 0, refs: String::new(), subject: String::new() }
    }

    fn edge(from: usize, to: usize, half: Half) -> GraphEdge {
        GraphEdge { from, to, color: 7, half }
    }

    fn head_row(lane: usize, edges: Vec<GraphEdge>) -> GraphRow {
        let width = edges.iter().fold(lane + 1, |w, e| w.max(e.from + 1).max(e.to + 1));
        GraphRow { lane, color: 7, edges, width }
    }

    #[test]
    fn the_summary_row_sits_right_above_head_and_only_when_ahead_and_unfiltered() {
        let commits = [commit("a"), commit("b"), commit("c")];
        assert_eq!(boundary_at(&commits, Some("b"), 2, false), Some(1));
        assert_eq!(boundary_at(&commits, Some("b"), 0, false), None);
        assert_eq!(boundary_at(&commits, Some("b"), 2, true), None);
        assert_eq!(boundary_at(&commits, Some("zzz"), 2, false), None);
        assert_eq!(boundary_at(&commits, None, 2, false), None);
    }

    #[test]
    fn display_and_commit_indices_map_both_ways() {
        let at = Some(2);
        let slots: Vec<Slot> = (0..5).map(|d| slot_at(d, at)).collect();
        assert_eq!(slots, [Slot::Commit(0), Slot::Commit(1), Slot::Boundary, Slot::Commit(2), Slot::Commit(3)]);
        assert_eq!((0..4).map(|c| display_of(c, at)).collect::<Vec<_>>(), [0, 1, 3, 4]);
        assert_eq!(display_len(4, at), 5);
        assert_eq!(display_len(4, None), 4);
        assert_eq!(slot_at(3, None), Slot::Commit(3));
        assert_eq!(display_of(3, None), 3);
    }

    #[test]
    fn the_incoming_row_takes_display_zero_and_shifts_everything_below() {
        let at = Some(2);
        let slots: Vec<Slot> = (0..6).map(|d| slot_with_top(d, true, at)).collect();
        assert_eq!(slots, [Slot::Incoming, Slot::Commit(0), Slot::Commit(1), Slot::Boundary, Slot::Commit(2), Slot::Commit(3)]);
        assert_eq!((0..4).map(|c| display_with_top(c, true, at)).collect::<Vec<_>>(), [1, 2, 4, 5]);
        assert_eq!(len_with_top(4, true, at), 6);
        assert_eq!(slot_with_top(0, false, None), Slot::Commit(0));
        assert_eq!(display_with_top(3, false, None), 3);
        assert_eq!(len_with_top(4, false, None), 4);
    }

    #[test]
    fn a_head_at_the_top_gets_a_node_in_its_own_lane_and_a_line_down_to_it() {
        let head = head_row(0, vec![edge(0, 0, Half::Bottom)]);
        let b = boundary_graph(&head);
        assert_eq!((b.lane, b.width), (0, 1));
        assert_eq!(b.edges, [edge(0, 0, Half::Bottom)]);
        let h = head_graph(&head);
        assert!(h.edges.contains(&edge(0, 0, Half::Top)), "head now has the line coming in from above");
        assert_eq!(h.edges.len(), 2);
    }

    #[test]
    fn lines_of_other_lanes_run_straight_through_the_summary_row() {
        let head = head_row(1, vec![edge(0, 0, Half::Top), edge(2, 1, Half::Top), edge(1, 1, Half::Bottom)]);
        let b = boundary_graph(&head);
        assert_eq!(b.lane, 1);
        for half in [Half::Top, Half::Bottom] {
            assert!(b.edges.contains(&edge(0, 0, half)) && b.edges.contains(&edge(2, 2, half)));
        }
        assert!(b.edges.contains(&edge(1, 1, Half::Bottom)));
        assert_eq!(b.width, 3);
    }

    #[test]
    fn a_head_already_fed_from_above_takes_a_new_lane_for_the_node() {
        let head = head_row(0, vec![edge(0, 0, Half::Top), edge(0, 0, Half::Bottom)]);
        let b = boundary_graph(&head);
        assert_eq!(b.lane, 1);
        assert!(b.edges.contains(&edge(1, 0, Half::Bottom)), "the node curves back into head's lane");
        assert!(b.edges.contains(&edge(0, 0, Half::Top)) && b.edges.contains(&edge(0, 0, Half::Bottom)));
        assert_eq!(head_graph(&head), head, "head row keeps its own lines");
    }
}
