use super::model::{AnswerState, CardKind, InboxCard, InboxGroup, InboxState};
use crate::vm::machines::SessionRef;
use crate::vm::pane_input::{AnswerOutcome, PaneInput, TextAsk};
use core_vm::derive::inbox_answer::{ANSWER_TEXT_MAX, clean_answer_text};

pub const SNOOZE_MINUTES: i64 = 15;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InboxKey {
    Next,
    Prev,
    Open,
    Dismiss,
    Snooze,
    NextMenu,
    Close,
}

pub fn map_key(key: &str) -> Option<InboxKey> {
    match key {
        "j" | "down" => Some(InboxKey::Next),
        "k" | "up" => Some(InboxKey::Prev),
        "enter" => Some(InboxKey::Open),
        "e" => Some(InboxKey::Dismiss),
        "s" => Some(InboxKey::Snooze),
        "m" => Some(InboxKey::NextMenu),
        "escape" => Some(InboxKey::Close),
        _ => None,
    }
}

pub fn card_ids<'a>(groups: impl Iterator<Item = &'a InboxGroup>) -> Vec<String> {
    groups.flat_map(|g| g.cards.iter().map(|c| c.id.clone())).collect()
}

pub fn step(ids: &[String], current: Option<&str>, forward: bool) -> Option<String> {
    if ids.is_empty() {
        return None;
    }
    let pos = current.and_then(|c| ids.iter().position(|i| i == c));
    let next = match (pos, forward) {
        (None, true) => 0,
        (None, false) => ids.len() - 1,
        (Some(p), true) => (p + 1).min(ids.len() - 1),
        (Some(p), false) => p.saturating_sub(1),
    };
    Some(ids[next].clone())
}

pub fn is_text_card(card: &InboxCard) -> bool {
    card.kind == CardKind::Question && card.choices.is_empty() && card.question_id.is_some()
}

pub fn text_ask(card: &InboxCard, text: &str) -> TextAsk {
    TextAsk { session: card.session.clone(), item: card.item.clone(), text: text.to_owned() }
}

pub fn first_waiting<'a>(groups: impl Iterator<Item = &'a InboxGroup>, after: Option<&str>) -> Option<&'a InboxCard> {
    let cards: Vec<&InboxCard> = groups.flat_map(|g| &g.cards).filter(|c| matches!(c.kind, CardKind::Permission | CardKind::Question)).collect();
    let pos = after.and_then(|a| cards.iter().position(|c| c.id == a));
    cards.get(pos.map_or(0, |p| p + 1)).or(cards.first()).copied()
}

impl InboxState {
    pub fn draft(&self, card_id: &str) -> &str {
        self.drafts.get(card_id).map(String::as_str).unwrap_or("")
    }

    pub fn set_draft(&mut self, card_id: &str, text: &str) {
        let mut units = 0;
        let capped: String = text
            .chars()
            .filter(|c| !c.is_control())
            .take_while(|c| {
                units += c.len_utf16();
                units <= ANSWER_TEXT_MAX
            })
            .collect();
        if capped.is_empty() {
            self.drafts.remove(card_id);
        } else {
            self.drafts.insert(card_id.to_owned(), capped);
        }
    }

    pub fn can_send_text(&self, card: &InboxCard) -> bool {
        is_text_card(card) && self.can_send(card) && !clean_answer_text(self.draft(&card.id)).is_empty()
    }

    pub fn begin_text(&mut self, card: &InboxCard) -> Option<(String, String)> {
        if !self.can_send_text(card) {
            return None;
        }
        let text = clean_answer_text(self.draft(&card.id));
        let qid = card.question_id.clone()?;
        self.answers.insert(qid.clone(), AnswerState::Sending(text.clone()));
        Some((qid, text))
    }

    pub fn finish_text(&mut self, card_id: &str, qid: &str, text: &str, out: AnswerOutcome) -> AnswerState {
        let state = self.finish(qid, text, out);
        if out == AnswerOutcome::Sent {
            self.drafts.remove(card_id);
            if self.editing.as_deref() == Some(card_id) {
                self.editing = None;
            }
        }
        state
    }

    pub fn send_text(&mut self, card: &InboxCard, input: &dyn PaneInput) -> Option<AnswerState> {
        let (qid, text) = self.begin_text(card)?;
        let out = input.submit(&text_ask(card, &text));
        Some(self.finish_text(&card.id, &qid, &text, out))
    }

    pub fn prune_drafts(&mut self, groups: &[InboxGroup]) {
        let live: std::collections::HashSet<&str> = groups.iter().flat_map(|g| &g.cards).map(|c| c.id.as_str()).collect();
        self.drafts.retain(|k, _| live.contains(k.as_str()));
        if self.selected.as_deref().is_some_and(|s| !live.contains(s)) {
            self.selected = None;
        }
        if self.editing.as_deref().is_some_and(|s| !live.contains(s)) {
            self.editing = None;
        }
    }
}

pub fn next_selection(old: &[String], gone: &str, new: &[String]) -> Option<String> {
    let pos = old.iter().position(|x| x == gone).unwrap_or(0);
    let alive = |x: &&String| new.contains(x);
    old.iter().skip(pos + 1).find(alive).or_else(|| old.iter().take(pos).rev().find(alive)).cloned()
}

pub fn session_of<'a>(groups: &'a [InboxGroup], card_id: &str) -> Option<&'a SessionRef> {
    groups.iter().flat_map(|g| &g.cards).find(|c| c.id == card_id).map(|c| &c.session)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::features::inbox::model::{MachineInput, build};
    use crate::vm::fixture::snapshot;
    use crate::vm::fixture_peers::{local_questions, peers};
    use crate::vm::machines::MachineInfo;
    use crate::vm::state::MonitorState;
    use parking_lot::Mutex;
    use std::collections::HashSet;

    struct Rec(Mutex<Vec<String>>, AnswerOutcome);

    impl PaneInput for Rec {
        fn answer(&self, _: &SessionRef, _: &str) -> AnswerOutcome {
            AnswerOutcome::Unavailable
        }
        fn submit(&self, ask: &TextAsk) -> AnswerOutcome {
            self.0.lock().push(format!("{}/{}={}", ask.session.id, ask.item.as_ref().map_or("-", |i| i.stamp.as_str()), ask.text));
            self.1
        }
    }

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

    fn text_card() -> InboxCard {
        let mut c = groups().into_iter().flat_map(|g| g.cards).find(|c| c.question_id.is_some()).expect("question");
        c.kind = CardKind::Question;
        c.choices.clear();
        c.can_answer = true;
        c
    }

    #[test]
    fn keys_map_and_selection_clamps() {
        assert_eq!(["j", "down", "k", "up", "enter", "e", "s", "escape", "x"].map(map_key), [Some(InboxKey::Next), Some(InboxKey::Next), Some(InboxKey::Prev), Some(InboxKey::Prev), Some(InboxKey::Open), Some(InboxKey::Dismiss), Some(InboxKey::Snooze), Some(InboxKey::Close), None]);
        let ids: Vec<String> = ["a", "b", "c"].map(String::from).into();
        assert_eq!(step(&ids, None, true).as_deref(), Some("a"));
        assert_eq!(step(&ids, None, false).as_deref(), Some("c"));
        assert_eq!(step(&ids, Some("c"), true).as_deref(), Some("c"));
        assert_eq!(step(&ids, Some("a"), false).as_deref(), Some("a"));
        assert_eq!(step(&ids, Some("a"), true).as_deref(), Some("b"));
        assert_eq!(step(&[], Some("a"), true), None);
        assert_eq!(step(&ids, Some("gone"), true).as_deref(), Some("a"));
    }

    #[test]
    fn five_hundred_cards_navigate_to_both_ends() {
        let ids: Vec<String> = (0..500).map(|i| format!("c{i}")).collect();
        let mut cur: Option<String> = None;
        for _ in 0..600 {
            cur = step(&ids, cur.as_deref(), true);
        }
        assert_eq!(cur.as_deref(), Some("c499"));
        for _ in 0..600 {
            cur = step(&ids, cur.as_deref(), false);
        }
        assert_eq!(cur.as_deref(), Some("c0"));
    }

    #[test]
    fn next_waiting_cycles_and_empty_is_none() {
        let g = groups();
        let first = first_waiting(g.iter(), None).expect("first");
        let second = first_waiting(g.iter(), Some(&first.id)).expect("second");
        assert_ne!(first.id, second.id);
        assert_eq!(first_waiting(g.iter(), Some(&second.id)).map(|c| c.id.clone()), Some(first.id.clone()));
        assert!(first_waiting([].iter(), None).is_none());
    }

    #[test]
    fn text_answer_is_capped_cleaned_and_sent_once() {
        let card = &text_card();
        let mut st = InboxState::default();
        assert!(!st.can_send_text(card));
        st.set_draft(&card.id, &"x".repeat(700));
        assert_eq!(st.draft(&card.id).chars().count(), ANSWER_TEXT_MAX);
        st.set_draft(&card.id, &"\u{1F600}".repeat(400));
        assert_eq!(st.draft(&card.id).chars().count(), ANSWER_TEXT_MAX / 2);
        st.set_draft(&card.id, "hi\u{7} there");
        let rec = Rec(Mutex::new(Vec::new()), AnswerOutcome::Sent);
        assert!(matches!(st.send_text(card, &rec), Some(AnswerState::Sent(_))));
        assert_eq!(rec.0.lock().len(), 1);
        assert!(st.send_text(card, &rec).is_none());
        assert_eq!(st.draft(&card.id), "");
    }

    #[test]
    fn unavailable_text_answer_keeps_draft_for_retry() {
        let card = &text_card();
        let mut st = InboxState::default();
        st.set_draft(&card.id, "answer");
        let rec = Rec(Mutex::new(Vec::new()), AnswerOutcome::Unavailable);
        assert_eq!(st.send_text(card, &rec), Some(AnswerState::Unavailable));
        assert_eq!(st.draft(&card.id), "answer");
    }

    #[test]
    fn a_text_answer_carries_the_item_stamp_and_a_refusal_can_be_retried() {
        let mut card = text_card();
        card.item = Some(crate::vm::pane_input::ItemKey { id: "i1".into(), stamp: "s1".into() });
        let mut st = InboxState::default();
        st.set_draft(&card.id, "answer");
        for (out, want) in [(AnswerOutcome::Draft, AnswerState::Draft), (AnswerOutcome::Busy, AnswerState::Busy), (AnswerOutcome::Changed, AnswerState::QuestionChanged)] {
            let rec = Rec(Mutex::new(Vec::new()), out);
            assert_eq!(st.send_text(&card, &rec), Some(want));
            assert_eq!(*rec.0.lock(), [format!("{}/s1=answer", card.session.id)]);
            assert_eq!(st.draft(&card.id), "answer");
        }
    }

    #[test]
    fn text_typed_without_enter_is_not_sent_again() {
        let card = &text_card();
        let mut st = InboxState::default();
        st.set_draft(&card.id, "answer");
        let rec = Rec(Mutex::new(Vec::new()), AnswerOutcome::TextOnly);
        assert_eq!(st.send_text(card, &rec), Some(AnswerState::TextOnly));
        assert!(st.send_text(card, &rec).is_none());
        assert_eq!(rec.0.lock().len(), 1);
    }

    #[test]
    fn next_selection_skips_vanished_cards_and_falls_back_before() {
        let v = |a: &[&str]| a.iter().map(|x| x.to_string()).collect::<Vec<_>>();
        assert_eq!(next_selection(&v(&["a", "b", "c"]), "b", &v(&["a", "c"])).as_deref(), Some("c"));
        assert_eq!(next_selection(&v(&["a", "b", "c"]), "b", &v(&["a"])).as_deref(), Some("a"));
        assert_eq!(next_selection(&v(&["a", "b", "c"]), "b", &v(&["a", "c"])).as_deref(), Some("c"));
        assert_eq!(next_selection(&v(&["a", "b", "c"]), "c", &v(&["a", "b"])).as_deref(), Some("b"));
        assert_eq!(next_selection(&v(&["a"]), "a", &[]), None);
    }

    #[test]
    fn prune_drops_state_of_vanished_cards() {
        let g = groups();
        let mut st = InboxState { selected: Some("gone".into()), editing: Some("gone".into()), ..Default::default() };
        st.set_draft("gone", "x");
        st.prune_drafts(&g);
        assert!(st.selected.is_none() && st.editing.is_none() && st.drafts.is_empty());
    }
}
