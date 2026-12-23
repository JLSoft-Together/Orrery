use super::super::layout::{LocalLaunch, MAX_GROUPS};
use super::*;

fn shell() -> TabKind {
    TabKind::Local(LocalLaunch::shell())
}

fn order(l: &Layout) -> Vec<Vec<Vec<TabId>>> {
    l.columns().into_iter().map(|c| l.groups[c].iter().map(|g| g.tabs.iter().map(|t| t.id).collect()).collect()).collect()
}

fn pair() -> (Layout, TabId, TabId) {
    let mut l = Layout::default();
    let a = l.open_session("a");
    let b = l.split_right(TabKind::Session("b".into()), 1.0).expect("split");
    (l, a, b)
}

#[test]
fn the_pointer_picks_the_nearest_edge_or_the_middle() {
    assert_eq!(side_at(0.1, 0.5), Some(Side::Left));
    assert_eq!(side_at(0.9, 0.5), Some(Side::Right));
    assert_eq!(side_at(0.5, 0.05), Some(Side::Top));
    assert_eq!(side_at(0.45, 0.95), Some(Side::Bottom));
    assert_eq!(side_at(0.5, 0.5), None);
}

#[test]
fn a_tab_docks_on_all_four_sides_of_a_pane() {
    let start = || {
        let mut l = Layout::default();
        let (a, b) = (l.open_session("a"), l.open_session("b"));
        (l, a, b)
    };
    for (side, want) in [(Side::Top, [1, 0]), (Side::Bottom, [0, 1])] {
        let (mut l, a, b) = start();
        assert!(l.dock(b, 0, side));
        let ids = [a, b];
        assert_eq!(order(&l), vec![want.iter().map(|i| vec![ids[*i]]).collect::<Vec<_>>()], "{side:?}");
        assert_eq!(l.active_tab().map(|t| t.id), Some(b));
        assert_eq!((l.groups[0].below, l.groups[1].below, l.groups[0].height, l.groups[1].height), (false, true, 0.5, 0.5));
    }
    for (side, want) in [(Side::Left, [1, 0]), (Side::Right, [0, 1])] {
        let (mut l, a, b) = start();
        assert!(l.dock(b, 0, side));
        let ids = [a, b];
        assert_eq!(order(&l), want.iter().map(|i| vec![vec![ids[*i]]]).collect::<Vec<_>>(), "{side:?}");
    }
}

#[test]
fn a_whole_pane_moves_under_another_even_when_the_count_is_at_the_max() {
    let (mut l, a, b) = pair();
    assert!(!l.dock(b, 1, Side::Bottom), "a pane cannot split itself");
    assert!(l.dock(b, 0, Side::Bottom));
    assert_eq!(order(&l), vec![vec![vec![a], vec![b]]]);
    let c = l.split_right(shell(), 1.0).expect("column");
    let d = l.split_down(shell()).expect("row");
    assert_eq!(order(&l), vec![vec![vec![a], vec![b]], vec![vec![c], vec![d]]]);
    let mut last = d;
    while let Some(id) = l.split_down(shell()) {
        last = id;
    }
    let full = l.groups.len();
    assert_eq!(full, MAX_GROUPS);
    assert!(l.split_down(shell()).is_none() && l.dock_session("new", 0, Side::Top).is_none());
    assert_eq!(l.aim(None, 0, Some(Side::Top)), Some(None), "at the max a new session can only join");
    assert_eq!(l.aim(Some(last), 0, Some(Side::Top)), Some(Some(Side::Top)));
    assert_eq!(l.aim(Some(last), full - 1, Some(Side::Top)), None);
    assert!(l.dock(last, 0, Side::Top));
    assert_eq!(order(&l)[0], vec![vec![last], vec![a], vec![b]]);
    assert_eq!((l.focused, l.groups.len()), (0, full));
}

#[test]
fn closing_the_top_pane_lifts_the_one_below_and_keeps_the_column_width() {
    let (mut l, a, b) = pair();
    let c = l.split_below("a", shell()).expect("row");
    assert_eq!(order(&l), vec![vec![vec![a], vec![c]], vec![vec![b]]]);
    assert!(l.apply_weights(&[3.0, 1.0]));
    assert!(l.close(a));
    assert_eq!(order(&l), vec![vec![vec![c]], vec![vec![b]]]);
    assert_eq!(l.weights(), [3.0, 1.0]);
    assert!(l.move_tab(c, 1, 0));
    assert_eq!(order(&l), vec![vec![vec![c, b]]]);
}

#[test]
fn a_new_column_never_lands_inside_a_stack() {
    let (mut l, a, b) = pair();
    let c = l.split_below("a", shell()).expect("row");
    l.activate(a);
    let d = l.split_right(shell(), 1.0).expect("column");
    assert_eq!(order(&l), vec![vec![vec![a], vec![c]], vec![vec![d]], vec![vec![b]]]);
}

#[test]
fn rows_resize_inside_their_column_only() {
    let (mut l, a, _) = pair();
    l.split_below("a", shell()).expect("row");
    let widths = l.weights();
    assert!(l.resize_row(1, 0.75));
    assert!((l.groups[0].height / (l.groups[0].height + l.groups[1].height) - 0.75).abs() < 1e-4);
    assert!(l.resize_row(1, 0.0));
    assert!((l.groups[0].height / (l.groups[0].height + l.groups[1].height) - MIN_GROUP_FRAC).abs() < 1e-4);
    assert!(!l.resize_row(0, 0.5) && !l.resize_row(2, 0.5));
    l.reset_row(1);
    assert_eq!(l.groups[0].height, l.groups[1].height);
    assert_eq!(l.weights(), widths);
    assert_eq!(l.position(a), Some((0, 0)));
}

#[test]
fn a_saved_stack_comes_back_and_a_missing_top_pane_lifts_the_next() {
    let (mut l, _, _) = pair();
    l.split_below("a", shell()).expect("row");
    assert!(l.apply_weights(&[3.0, 1.0]));
    l.resize_row(1, 0.7);
    let saved = l.to_saved("w");
    let back = Layout::default().restored(&saved, &|_| true);
    assert_eq!(back.columns(), vec![0..2, 2..3]);
    assert_eq!((back.groups[0].height, back.groups[1].height), (l.groups[0].height, l.groups[1].height));
    let less = Layout::default().restored(&saved, &|id| id != "a");
    assert_eq!(less.columns(), vec![0..1, 1..2]);
    assert_eq!(less.weights(), [3.0, 1.0]);
}

#[test]
fn a_lower_limit_keeps_open_panes_and_only_stops_new_ones() {
    let mut l = Layout::default();
    l.open_session("a");
    while l.split_down(shell()).is_some() {}
    l.max = 4;
    let saved = l.to_saved("w");
    let mut back = Layout { max: 4, ..Layout::default() }.restored(&saved, &|_| true);
    assert_eq!((back.groups.len(), back.max), (MAX_GROUPS, 4));
    assert!(back.split_down(shell()).is_none());
    back.max = MAX_GROUPS + 1;
    assert!(back.split_down(shell()).is_some());
}
