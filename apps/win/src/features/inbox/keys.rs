use super::model::{AnswerState, CardKind, InboxCard, InboxGroup};
use super::nav::{self, InboxKey, SNOOZE_MINUTES};
use super::view::{InboxEvent, InboxView};
use crate::ui::i18n::t;
use crate::ui::kit::{self, ButtonKind, InputEvent, TextInput};
use crate::ui::tokens::Space;
use gpui::{AnyElement, Context, Focusable, IntoElement, KeyDownEvent, SharedString, Window, div, prelude::*};
use std::time::Duration;

impl InboxView {
    pub(super) fn visible_ids(&self) -> Vec<String> {
        nav::card_ids(self.state.shown(&self.groups))
    }

    pub fn selected(&self) -> Option<&str> {
        self.state.selected.as_deref()
    }

    pub(super) fn scroll_to(&self, id: &str) {
        if let Some(i) = self.state.shown(&self.groups).position(|g| g.cards.iter().any(|c| c.id == id)) {
            self.scroll.scroll_to_item(i);
        }
    }

    pub fn select_next_waiting(&mut self, cx: &mut Context<Self>) -> Option<String> {
        let id = nav::first_waiting(self.state.shown(&self.groups), self.state.selected.as_deref())?.id.clone();
        self.state.selected = Some(id.clone());
        self.scroll_to(&id);
        cx.notify();
        Some(id)
    }

    pub fn snooze(&mut self, card_id: &str, cx: &mut Context<Self>) -> bool {
        let Some(card) = self.groups.iter().flat_map(|g| &g.cards).find(|c| c.id == card_id) else { return false };
        if card.session.machine != crate::vm::machines::LOCAL_ID || !card.status.needs_owner() {
            return false;
        }
        let sid = card.session.id.clone();
        let done = self.vm.update(cx, |m, cx| m.snooze(&sid, Some(SNOOZE_MINUTES), cx));
        if let Some(until) = self.vm.read(cx).snoozed_until(&sid) {
            self.snooze_due.push(until);
        }
        self.refresh(cx);
        self.arm_snooze_refresh(cx);
        done
    }

    fn arm_snooze_refresh(&mut self, cx: &mut Context<Self>) {
        let now = jiff::Timestamp::now().as_millisecond();
        self.snooze_due.retain(|u| *u > now);
        match self.snooze_due.iter().min() {
            Some(until) => {
                let wait = (until - now).max(0) as u64 + 500;
                self.snooze_timer.set(cx, Duration::from_millis(wait), |v, cx| {
                    v.snooze_due.retain(|u| *u > jiff::Timestamp::now().as_millisecond());
                    v.refresh(cx);
                    v.arm_snooze_refresh(cx);
                });
            }
            None => self.snooze_timer.cancel(),
        }
    }

    pub(super) fn sync_fields(&mut self, groups: &[InboxGroup], cx: &mut Context<Self>) {
        let wanted: Vec<String> = groups.iter().flat_map(|g| &g.cards).filter(|c| nav::is_text_card(c) && c.can_answer).map(|c| c.id.clone()).collect();
        self.fields.retain(|k, _| wanted.contains(k));
        for id in wanted {
            if self.fields.contains_key(&id) {
                continue;
            }
            let placeholder = t(cx, "inbox.reply");
            let field = cx.new(|cx| TextInput::new(placeholder, None, cx));
            let cid = id.clone();
            let sub = cx.subscribe(&field, move |this, _, ev: &InputEvent, cx| {
                let InputEvent::Changed(text) = ev;
                this.state.set_draft(&cid, text);
                cx.notify();
            });
            self.fields.insert(id, (field, sub));
        }
    }

    pub(super) fn card(&self, card_id: &str) -> Option<InboxCard> {
        self.groups.iter().flat_map(|g| &g.cards).find(|c| c.id == card_id).cloned()
    }

    pub fn send_text(&mut self, card_id: &str, cx: &mut Context<Self>) -> Option<AnswerState> {
        let card = self.card(card_id)?;
        let (qid, text) = self.state.begin_text(&card)?;
        let (input, target, cid, sent) = (self.input.clone(), card.session.clone(), card.id.clone(), text.clone());
        cx.spawn(async move |this, cx| {
            let out = cx.background_spawn(async move { input.submit(&target, &sent) }).await;
            let _ = this.update(cx, |v, cx| {
                let done = v.state.finish_text(&cid, &qid, &text, out);
                if done == AnswerState::Sent(text.clone())
                    && let Some((f, _)) = v.fields.get(&cid)
                {
                    f.update(cx, |f, cx| f.set_text("", cx));
                }
                cx.notify();
            });
        })
        .detach();
        cx.notify();
        Some(AnswerState::Sending(card.id))
    }

    pub(super) fn on_key(&mut self, ev: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        let key = ev.keystroke.key.as_str();
        let m = &ev.keystroke.modifiers;
        if m.control || m.alt || m.platform {
            return;
        }
        if let Some(id) = self.state.editing.clone() {
            match key {
                "escape" => {
                    self.state.editing = None;
                    window.focus(&self.focus, cx);
                }
                "enter" => {
                    self.send_text(&id, cx);
                }
                _ => return,
            }
            cx.stop_propagation();
            cx.notify();
            return;
        }
        let Some(action) = nav::map_key(key) else { return };
        let ids = self.visible_ids();
        let sel = self.state.selected.clone();
        match action {
            InboxKey::Next | InboxKey::Prev => {
                self.state.selected = nav::step(&ids, sel.as_deref(), action == InboxKey::Next);
                if let Some(id) = self.state.selected.clone() {
                    self.scroll_to(&id);
                }
            }
            InboxKey::Open => {
                if let Some(c) = sel.as_deref().and_then(|s| self.card(s)).filter(|c| c.can_open_pane) {
                    cx.emit(if c.kind == CardKind::Changes { InboxEvent::ViewDiff(c.session) } else { InboxEvent::OpenSession(c.session) });
                }
            }
            InboxKey::Dismiss => {
                if let Some(s) = sel {
                    self.dismiss_at(s, &ids, cx);
                }
            }
            InboxKey::Snooze => {
                if let Some(s) = sel {
                    self.snooze_at(s, &ids, cx);
                }
            }
            InboxKey::NextMenu => {
                self.select_next_menu(cx);
            }
            InboxKey::Close => {
                if self.state.selected.take().is_none() {
                    cx.emit(InboxEvent::Close);
                }
            }
        }
        cx.stop_propagation();
        cx.notify();
    }

    pub(super) fn dismiss_at(&mut self, id: String, ids: &[String], cx: &mut Context<Self>) {
        self.dismiss(id.clone(), cx);
        self.state.selected = nav::next_selection(ids, &id, &self.visible_ids());
    }

    pub(super) fn snooze_at(&mut self, id: String, ids: &[String], cx: &mut Context<Self>) {
        if self.snooze(&id, cx) {
            self.state.selected = nav::next_selection(ids, &id, &self.visible_ids());
        }
    }

    pub(super) fn text_row(&self, card: &InboxCard, cx: &mut Context<Self>) -> Option<AnyElement> {
        if !nav::is_text_card(card) || !card.can_answer {
            return None;
        }
        let (field, _) = self.fields.get(&card.id)?;
        let (fid, sid, focus) = (card.id.clone(), card.id.clone(), field.clone());
        let field = kit::field_box(cx).id(SharedString::from(format!("txt-{}", card.id))).child(div().flex_1().min_w_0().child(field.clone())).on_click(cx.listener(move |this, _, window, cx| {
            this.state.selected = Some(fid.clone());
            this.state.editing = Some(fid.clone());
            let h = focus.focus_handle(cx);
            window.focus(&h, cx);
            cx.notify();
        }));
        let can = self.state.can_send_text(card);
        let send = kit::button(SharedString::from(format!("send-{}", card.id)), None, t(cx, "inbox.send"), ButtonKind::Primary, can, cx);
        let send = if can {
            send.on_click(cx.listener(move |this, _, _, cx| {
                this.send_text(&sid, cx);
            }))
        } else {
            send
        };
        Some(div().flex().items_center().gap(Space::MD).child(div().flex_1().min_w_0().child(field)).child(send).into_any_element())
    }
}
