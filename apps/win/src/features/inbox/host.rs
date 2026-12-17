use super::model::{CardKind, InboxCard, InboxGroup};
use crate::vm::host_view::{HostView, InboxEntry};
use crate::vm::pane_input::ItemKey;
use crate::vm::status::Status;

fn needs_host(kind: CardKind) -> bool {
    !matches!(kind, CardKind::Changes)
}

fn retag(card: &mut InboxCard, entry: &InboxEntry) {
    if card.status != Status::Waiting || card.question_id.is_some() {
        return;
    }
    match entry.reason.as_str() {
        "permission" | "menu" => card.kind = CardKind::Permission,
        "question" => {
            card.kind = CardKind::Question;
            card.question_id = Some(format!("{}|{}", entry.id, entry.stamp));
            if card.message.is_none() {
                card.message = entry.question.clone();
            }
        }
        _ => {}
    }
}

pub fn overlay(groups: &mut Vec<InboxGroup>, host: &HostView, local: &str) {
    if !host.inbox_seen {
        return;
    }
    for g in groups.iter_mut().filter(|g| g.machine.id == local) {
        g.cards.retain_mut(|c| {
            if !needs_host(c.kind) {
                return true;
            }
            match host.entry_for(&c.session.id) {
                Some(e) => {
                    c.item = Some(ItemKey { id: e.id.clone(), stamp: e.stamp.clone() });
                    retag(c, e);
                    true
                }
                None => false,
            }
        });
    }
    groups.retain(|g| !g.cards.is_empty());
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::features::inbox::model::{MachineInput, build};
    use crate::vm::fixture::snapshot;
    use crate::vm::fixture_peers::{local_questions, peers};
    use crate::vm::host_view::HostFeed;
    use crate::vm::machines::MachineInfo;
    use crate::vm::state::MonitorState;
    use std::collections::HashSet;

    fn groups() -> Vec<InboxGroup> {
        let now: jiff::Timestamp = "2026-12-15T10:00:00Z".parse().expect("ts");
        let local = MachineInfo::local();
        let state = MonitorState::from_snapshot(snapshot(now));
        let lq = local_questions();
        let ps = peers(now);
        let mut inputs = vec![MachineInput { info: &local, state: &state, questions: &lq }];
        inputs.extend(ps.iter().map(|p| MachineInput { info: &p.info, state: &p.state, questions: &p.questions }));
        build(&inputs, &HashSet::new(), now)
    }

    fn entry(reason: &str, terminal: &str, q: Option<&str>) -> InboxEntry {
        InboxEntry { id: terminal.into(), stamp: "s1".into(), reason: reason.into(), terminal_id: Some(terminal.into()), pane_key: None, question: q.map(Into::into) }
    }

    fn host(entries: Vec<InboxEntry>) -> HostView {
        let mut h = HostView::default();
        h.apply(HostFeed { inbox: Some(entries), ..Default::default() });
        h
    }

    #[test]
    fn without_a_host_feed_nothing_changes() {
        let mut g = groups();
        let before = g.clone();
        overlay(&mut g, &HostView::default(), "local");
        assert_eq!(g, before);
    }

    #[test]
    fn local_attention_cards_need_a_host_entry_but_changes_and_peers_stay() {
        let mut g = groups();
        let local_ids: Vec<(String, CardKind)> = g.iter().filter(|x| x.machine.id == "local").map(|x| (x.cards[0].session.id.clone(), x.cards[0].kind)).collect();
        let peer_cards = g.iter().filter(|x| x.machine.id != "local").count();
        let keep = local_ids.iter().find(|(_, k)| matches!(k, CardKind::Permission | CardKind::Question | CardKind::Waiting | CardKind::Error)).expect("attention").0.clone();
        overlay(&mut g, &host(vec![entry("permission", &keep, None)]), "local");
        let local_after: Vec<&InboxGroup> = g.iter().filter(|x| x.machine.id == "local").collect();
        let attention: Vec<_> = local_after.iter().filter(|x| needs_host(x.cards[0].kind)).collect();
        assert_eq!(attention.len(), 1);
        assert_eq!(attention[0].cards[0].session.id, keep);
        assert_eq!(g.iter().filter(|x| x.machine.id != "local").count(), peer_cards);
        assert!(g.iter().any(|x| x.cards[0].kind == CardKind::Changes) || !local_ids.iter().any(|(_, k)| *k == CardKind::Changes));
    }

    #[test]
    fn plain_waiting_takes_the_host_reason_and_question() {
        let now = jiff::Timestamp::now();
        let state = MonitorState::from_snapshot(snapshot(now));
        let id = state.terminals.iter().find(|t| t.status == "waiting").map(|t| t.id.clone()).expect("waiting");
        let local = MachineInfo::local();
        let q = crate::vm::machines::Questions::new();
        let inputs = [MachineInput { info: &local, state: &state, questions: &q }];
        let mut g = build(&inputs, &HashSet::new(), now);
        assert_eq!(g.iter().find(|x| x.cards[0].session.id == id).map(|x| x.cards[0].kind), Some(CardKind::Waiting));
        overlay(&mut g, &host(vec![entry("question", &id, Some("Which file?"))]), "local");
        let card = &g.iter().find(|x| x.cards[0].session.id == id).expect("kept").cards[0];
        assert_eq!(card.kind, CardKind::Question);
        assert_eq!(card.item, Some(ItemKey { id: id.clone(), stamp: "s1".into() }));
        assert!(card.message.is_some());
        assert!(crate::features::inbox::nav::is_text_card(card));
        let mut st = crate::features::inbox::model::InboxState::default();
        st.set_draft(&card.id, "the second one");
        assert!(st.can_send_text(card));
        st.begin_text(card).expect("sends");
        assert!(!st.can_send_text(card));
        let mut later = build(&inputs, &HashSet::new(), now);
        let next = InboxEntry { stamp: "s2".into(), ..entry("question", &id, Some("Which folder?")) };
        overlay(&mut later, &host(vec![next]), "local");
        let card = &later.iter().find(|x| x.cards[0].session.id == id).expect("kept").cards[0];
        st.set_draft(&card.id, "src");
        assert!(st.can_send_text(card), "a new stamp is a new question");
    }

    #[test]
    fn a_permission_never_becomes_a_text_card() {
        let now = jiff::Timestamp::now();
        let state = MonitorState::from_snapshot(snapshot(now));
        let id = state.terminals.iter().find(|t| t.status == "waiting").map(|t| t.id.clone()).expect("waiting");
        let local = MachineInfo::local();
        let q = crate::vm::machines::Questions::new();
        let mut g = build(&[MachineInput { info: &local, state: &state, questions: &q }], &HashSet::new(), now);
        overlay(&mut g, &host(vec![entry("permission", &id, None)]), "local");
        let card = &g.iter().find(|x| x.cards[0].session.id == id).expect("kept").cards[0];
        assert!(!crate::features::inbox::nav::is_text_card(card));
    }
}
