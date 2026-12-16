use super::*;
use crate::vm::fixture::snapshot;
use crate::vm::fixture_peers::{local_questions, peers};
use crate::vm::pane_input::{DevPaneInput, UnavailablePaneInput};

fn groups(dismissed: &HashSet<String>) -> Vec<InboxGroup> {
    let now: Timestamp = "2026-12-15T10:00:00Z".parse().expect("ts");
    let local = MachineInfo::local();
    let state = MonitorState::from_snapshot(snapshot(now));
    let lq = local_questions();
    let ps = peers(now);
    let mut inputs = vec![MachineInput { info: &local, state: &state, questions: &lq }];
    inputs.extend(ps.iter().map(|p| MachineInput { info: &p.info, state: &p.state, questions: &p.questions }));
    build(&inputs, dismissed, now)
}

#[test]
fn builds_cards_like_wireframe() {
    let g = groups(&HashSet::new());
    let kinds: Vec<CardKind> = g.iter().map(|g| g.cards[0].kind).collect();
    assert_eq!(kinds, [CardKind::Question, CardKind::Permission, CardKind::Error, CardKind::Changes]);
    assert_eq!(g[1].cards[0].choices.len(), 3);
    assert_eq!(g[3].cards[0].diff.map(|d| d.files), Some(4));
    let c = counts(&g);
    assert_eq!((c.waiting, c.total), (2, 4));
    assert_eq!(c.machines.iter().map(|p| p.count).collect::<Vec<_>>(), [3, 1]);
}

#[test]
fn building_never_answers_and_click_answers_once() {
    let input = DevPaneInput::default();
    let g = groups(&HashSet::new());
    assert!(input.sent().is_empty());
    let mut st = InboxState::default();
    let card = &g[1].cards[0];
    let choice = card.choices[1].clone();
    assert_eq!(st.answer(card, &choice, &input), Some(AnswerState::Sent("Allow and remember".into())));
    assert_eq!(st.answer(card, &choice, &input), None);
    assert_eq!(input.sent(), ["local/t-review=2"]);
    let wrong = AnswerChoice::new("9", "x");
    assert_eq!(st.answer(&g[0].cards[0], &wrong, &input), None);
}

#[test]
fn unavailable_input_keeps_retry_and_dismiss_hides() {
    let g = groups(&HashSet::new());
    let mut st = InboxState::default();
    let card = &g[0].cards[0];
    assert_eq!(st.answer(card, &card.choices[0], &UnavailablePaneInput), Some(AnswerState::Unavailable));
    assert!(st.can_send(card));
    let dismissed = HashSet::from([g[2].cards[0].id.clone()]);
    assert_eq!(groups(&dismissed).len(), 3);
    st.filter = Some("local".into());
    assert_eq!(st.shown(&g).count(), 1);
    st.prune(&g[..1]);
    assert_eq!(st.answers.len(), 1);
}

#[test]
fn snoozed_local_waits_leave_the_inbox() {
    let mut g = groups(&HashSet::new());
    let first = g[0].cards[0].session.clone();
    hide_snoozed(&mut g, |s| *s == first);
    assert_eq!(g.len(), 3);
    assert!(g.iter().all(|x| x.cards[0].session != first));
    let mut all = groups(&HashSet::new());
    hide_snoozed(&mut all, |_| true);
    assert!(all.iter().all(|x| !x.cards[0].status.needs_owner()));
}
