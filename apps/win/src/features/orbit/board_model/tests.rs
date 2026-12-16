use super::*;

fn cols() -> Vec<Vec<usize>> {
    vec![vec![0, 1, 2], vec![3], vec![4, 5]]
}

#[test]
fn step_clamps_and_crosses_columns_keeping_row() {
    let c = cols();
    assert_eq!(step(&c, None, Step::Down), Some(0));
    assert_eq!(step(&c, None, Step::Last), Some(2));
    assert_eq!(step(&c, Some(2), Step::Down), Some(2));
    assert_eq!(step(&c, Some(0), Step::Up), Some(0));
    assert_eq!(step(&c, Some(2), Step::Right), Some(3));
    assert_eq!(step(&c, Some(3), Step::Right), Some(4));
    assert_eq!(step(&c, Some(5), Step::Left), Some(3));
    assert_eq!(step(&c, Some(0), Step::Left), Some(0));
    assert_eq!(step(&c, Some(4), Step::First), Some(4));
    assert_eq!(step(&c, Some(99), Step::Down), Some(0));
    assert_eq!(step(&[], Some(1), Step::Down), None);
}

#[test]
fn card_live_finds_the_open_file_span_and_no_meter_without_tokens() {
    use crate::vm::dto::Event;
    let (snap, spans) = crate::vm::fixture_orbit::load(Timestamp::now(), 2, 1);
    let mut st = MonitorState::default();
    st.apply(Event::Snapshot(Box::new(snap)));
    st.apply(Event::ToolSpans(spans));
    let live = card_live(&st, "L00", 500_000);
    assert_eq!(live.file.as_deref(), Some("file_0.rs"));
    assert_eq!(live.meter, None);
    assert_eq!(card_live(&st, "nope", 1), CardLive::default());
}

#[test]
fn frozen_order_wins_over_new_sort_and_unknown_ids_go_last() {
    let state = MonitorState::from_snapshot(crate::vm::fixture::snapshot(Timestamp::now()));
    let local = crate::vm::machines::MachineInfo::local();
    let machines = crate::vm::orbit::machines_of(&local, &state, &[]);
    let sessions = crate::vm::orbit::build_sessions(&machines, &std::collections::HashSet::new(), Timestamp::now());
    let mut b = Board { columns: [vec![0, 1, 2], vec![], vec![], vec![]] };
    let order: Vec<String> = [2, 0].iter().map(|&i| sessions[i].id.clone()).collect();
    apply_freeze(&mut b, &sessions, &order);
    assert_eq!(b.columns[0], [2, 0, 1]);
    apply_freeze(&mut b, &sessions, &[]);
    assert_eq!(b.columns[0], [2, 0, 1]);
}

#[test]
fn tokens_format() {
    assert_eq!(tokens_label(999), "999");
    assert_eq!(tokens_label(412_000), "412k");
    assert_eq!(tokens_label(1_500_000), "1.5M");
}

#[test]
fn lane_rows_split_active_and_ended() {
    let l = vec![
        LaneView { key: "a".into(), active: vec![0, 1], ended: vec![2], ..Default::default() },
        LaneView { key: "b".into(), active: vec![3], ..Default::default() },
    ];
    assert_eq!(
        lane_rows(&l),
        [LaneRow::Head(0), LaneRow::Card(0), LaneRow::Card(1), LaneRow::EndedHead(0), LaneRow::Card(2), LaneRow::Head(1), LaneRow::Card(3)]
    );
}
