use super::menu_board::{MenuAnswer, answer_confirmed};
use super::model::{AnswerState, InboxCard};
use super::nav::is_text_card;
use super::view::InboxView;
use crate::ui::kit::{self, ButtonKind};
use crate::vm::machines::{LOCAL_ID, SessionRef};
use gpui::{Context, Div, SharedString, prelude::*};
use std::collections::HashSet;
use std::time::Duration;

const MENU_REQUERY_MS: u64 = 1500;
pub const TEXT_RETRY_MAX: u8 = 20;

#[derive(Debug, Default)]
pub struct Retry {
    used: u8,
    armed: bool,
}

impl Retry {
    pub fn arm(&mut self, missing: bool) -> bool {
        let go = missing && !self.armed && self.used < TEXT_RETRY_MAX;
        if go {
            self.armed = true;
            self.used += 1;
        }
        go
    }

    pub fn fired(&mut self) {
        self.armed = false;
    }

    pub fn reset(&mut self) {
        self.used = 0;
    }
}

impl InboxView {
    fn menu_candidates(&self) -> Vec<InboxCard> {
        self.groups.iter().flat_map(|g| &g.cards).filter(|c| c.session.machine == LOCAL_ID && c.can_answer && c.choices.is_empty() && c.status.needs_owner()).cloned().collect()
    }

    pub(super) fn sync_menus(&mut self, cx: &mut Context<Self>) {
        let cards = self.menu_candidates();
        let live: HashSet<SessionRef> = cards.iter().map(|c| c.session.clone()).collect();
        let ids: HashSet<String> = cards.iter().map(|c| c.id.clone()).collect();
        self.menus.retain_sessions(&live);
        self.menu_asked.retain(|id| ids.contains(id));
        self.menu_notes.retain(|id, _| ids.contains(id));
        self.menu_sent.retain(|id, _| ids.contains(id));
        self.text_ready.retain(|s| live.contains(s));
        if cards.iter().any(|c| is_text_card(c) && !self.menu_asked.contains(&c.id)) {
            self.text_retry.reset();
        }
        let fresh: Vec<SessionRef> = cards.iter().filter(|c| self.menu_asked.insert(c.id.clone()) || self.text_missing(c)).map(|c| c.session.clone()).collect();
        if fresh.is_empty() {
            return;
        }
        let input = self.input.clone();
        cx.spawn(async move |this, cx| {
            let seen = cx
                .background_spawn(async move { fresh.into_iter().map(|s| (input.menu(&s), input.text_ready(&s), s)).collect::<Vec<_>>() })
                .await;
            let _ = this.update(cx, |v, cx| {
                let live: HashSet<SessionRef> = v.menu_candidates().into_iter().map(|c| c.session).collect();
                for (menu, ready, session) in seen {
                    if live.contains(&session) {
                        if ready {
                            v.text_ready.insert(session.clone());
                        } else {
                            v.text_ready.remove(&session);
                        }
                        v.menus.report(&session, menu);
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    fn text_missing(&self, card: &InboxCard) -> bool {
        is_text_card(card) && !self.text_ready.contains(&card.session)
    }

    pub(super) fn retry_text_later(&mut self, cx: &mut Context<Self>) {
        let missing = self.menu_candidates().iter().any(|c| self.text_missing(c));
        if self.text_retry.arm(missing) {
            self.text_timer.set(cx, Duration::from_millis(MENU_REQUERY_MS), |v, cx| {
                v.text_retry.fired();
                v.sync_menus(cx);
            });
        }
    }

    fn requery_menus_later(&mut self, cx: &mut Context<Self>) {
        self.menu_timer.set(cx, Duration::from_millis(MENU_REQUERY_MS), |v, cx| {
            v.menu_asked.clear();
            v.sync_menus(cx);
        });
    }

    pub(super) fn menu_note(&self, card: &InboxCard) -> Option<&AnswerState> {
        let note = self.menu_notes.get(&card.id)?;
        if let AnswerState::Sent(_) = note {
            let now = self.menus.options(&card.session).map(|o| o.sig);
            if now.is_some() && now.as_deref() != self.menu_sent.get(&card.id).map(String::as_str) {
                return None;
            }
        }
        Some(note)
    }

    fn menu_busy(&self, card: &InboxCard) -> bool {
        matches!(self.menu_note(card), Some(AnswerState::Sending(_) | AnswerState::Sent(_)))
    }

    pub fn answer_menu(&mut self, card_id: &str, sig: &str, index: i64, cx: &mut Context<Self>) -> bool {
        let Some(card) = self.card(card_id).filter(|c| c.can_answer && c.session.machine == LOCAL_ID) else { return false };
        if self.menu_busy(&card) {
            return false;
        }
        let Some(label) = self.menus.options(&card.session).filter(|o| o.sig == sig).and_then(|o| o.options.into_iter().find(|x| x.index == index)).map(|o| o.label) else { return false };
        self.menu_notes.insert(card.id.clone(), AnswerState::Sending(label.clone()));
        let (input, session, sent_sig, cid) = (self.input.clone(), card.session.clone(), sig.to_owned(), card.id.clone());
        let ask = sent_sig.clone();
        cx.spawn(async move |this, cx| {
            let out = cx.background_spawn(async move { answer_confirmed(input.as_ref(), &session, &ask, index) }).await;
            let _ = this.update(cx, |v, cx| {
                let state = match out {
                    MenuAnswer::Sent => AnswerState::Sent(label),
                    MenuAnswer::Changed => AnswerState::Changed,
                    MenuAnswer::Unavailable => AnswerState::Unavailable,
                    MenuAnswer::Refused => AnswerState::Refused,
                };
                if v.menu_notes.contains_key(&cid) {
                    v.menu_notes.insert(cid.clone(), state);
                    if out == MenuAnswer::Sent {
                        v.menu_sent.insert(cid.clone(), sent_sig);
                    }
                }
                match out {
                    MenuAnswer::Changed => {
                        v.menu_asked.remove(&cid);
                        v.sync_menus(cx);
                    }
                    MenuAnswer::Sent => v.requery_menus_later(cx),
                    _ => {}
                }
                cx.notify();
            });
        })
        .detach();
        cx.notify();
        true
    }

    pub fn reply_field(&self, card_id: &str) -> Option<gpui::Entity<crate::ui::kit::TextInput>> {
        self.fields.get(card_id).map(|(f, _)| f.clone())
    }

    pub fn shows_reply_field(&self, card_id: &str) -> bool {
        self.card(card_id).is_some_and(|c| self.takes_text(&c))
    }

    pub(super) fn takes_text(&self, card: &InboxCard) -> bool {
        is_text_card(card) && card.can_answer && self.text_ready.contains(&card.session) && !self.menus.has(&card.session)
    }

    pub fn menu_count(&self) -> usize {
        self.menus.count()
    }

    pub fn menu_options_of(&self, card_id: &str) -> Option<super::menu_board::MenuOptions> {
        self.menus.options(&self.card(card_id)?.session)
    }

    pub fn select_next_menu(&mut self, cx: &mut Context<Self>) -> Option<String> {
        let current = self.state.selected.as_deref().and_then(|s| self.card(s)).map(|c| c.session);
        let next = self.menus.next(current.as_ref())?;
        let id = self.groups.iter().flat_map(|g| &g.cards).find(|c| c.session == next && c.status.needs_owner())?.id.clone();
        self.state.selected = Some(id.clone());
        self.scroll_to(&id);
        cx.notify();
        Some(id)
    }

    pub(super) fn menu_buttons(&self, card: &InboxCard, mut row: Div, cx: &mut Context<Self>) -> Div {
        if !card.can_answer || !card.choices.is_empty() {
            return row;
        }
        let Some(opts) = self.menus.options(&card.session) else { return row };
        let busy = self.menu_busy(card);
        for (i, o) in opts.options.iter().enumerate() {
            let kind = if i == 0 { ButtonKind::Primary } else { ButtonKind::Secondary };
            let (cid, sig, index) = (card.id.clone(), opts.sig.clone(), o.index);
            let b = kit::button(SharedString::from(format!("mnu-{}-{}", card.id, o.index)), None, SharedString::from(crate::vm::share::choice(cx, &o.label, i + 1)), kind, !busy, cx);
            row = row.child(if busy {
                b
            } else {
                b.on_click(cx.listener(move |this, _, _, cx| {
                    this.answer_menu(&cid, &sig, index, cx);
                }))
            });
        }
        row
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_text_retry_runs_one_timer_at_a_time_and_stops_at_the_limit() {
        let mut r = Retry::default();
        assert!(!r.arm(false));
        for _ in 0..TEXT_RETRY_MAX {
            assert!(r.arm(true) && !r.arm(true));
            r.fired();
        }
        assert!(!r.arm(true));
        r.reset();
        assert!(r.arm(true));
    }
}
