use super::*;

fn seen(id: &str, cwd: Option<&str>, status: &str) -> Seen {
    Seen { id: id.into(), cwd: cwd.map(str::to_owned), title: "Fix bug".into(), status: status.into() }
}

#[test]
fn a_turn_start_takes_a_before_snapshot_and_a_settle_takes_an_after_one() {
    let mut s = CpState::default();
    assert!(s.step(&[seen("t 1", Some("/w/a"), "idle")], 0).is_empty());
    let before = s.step(&[seen("t 1", Some("/w/a"), "working")], 10_000);
    assert_eq!(before, vec![Take { cwd: "/w/a".into(), label: "before@t%201:Fix bug".into() }]);
    let after = s.step(&[seen("t 1", Some("/w/a"), "waiting")], 20_000);
    assert_eq!(after, vec![Take { cwd: "/w/a".into(), label: "after@t%201:Fix bug".into() }]);
}

#[test]
fn the_first_sight_a_repeat_and_non_turn_edges_take_nothing() {
    let mut s = CpState::default();
    assert!(s.step(&[seen("a", Some("/w"), "working")], 0).is_empty());
    assert!(s.step(&[seen("a", Some("/w"), "working")], 10_000).is_empty());
    assert!(s.step(&[seen("a", Some("/w"), "error")], 20_000).is_empty());
    assert!(s.step(&[seen("a", Some("/w"), "idle")], 30_000).is_empty());
    assert!(s.step(&[seen("b", None, "idle")], 40_000).is_empty());
    assert!(s.step(&[seen("b", None, "working")], 50_000).is_empty());
    assert!(s.step(&[seen("b", Some(""), "idle")], 60_000).is_empty());
}

#[test]
fn a_second_edge_in_the_same_folder_within_4_seconds_is_dropped() {
    let mut s = CpState::default();
    s.step(&[seen("a", Some("/w"), "idle"), seen("b", Some("/w"), "idle")], 0);
    let both = s.step(&[seen("a", Some("/w"), "working"), seen("b", Some("/w"), "working")], 10_000);
    assert_eq!(both.len(), 1);
    let later = s.step(&[seen("a", Some("/w"), "idle"), seen("b", Some("/w"), "working")], 14_001);
    assert_eq!(later.len(), 1);
    assert!(later[0].label.starts_with("after@a:"));
}

#[test]
fn a_closed_terminal_is_forgotten_so_its_next_life_starts_fresh() {
    let mut s = CpState::default();
    s.step(&[seen("a", Some("/w"), "idle")], 0);
    s.step(&[], 1_000);
    assert!(s.step(&[seen("a", Some("/w"), "working")], 20_000).is_empty());
}

#[test]
fn labels_match_the_web_encoding() {
    assert_eq!(encode_component("a b/ü!'()*~"), "a%20b%2F%C3%BC!'()*~");
    assert_eq!(label("after", "x", "T: 1"), "after@x:T: 1");
}
