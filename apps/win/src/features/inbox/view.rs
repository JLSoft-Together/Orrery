use super::model::{AnswerState, CardKind, Counts, InboxCard, InboxGroup, InboxState, MachineCount, MachineInput, build, counts, hide_snoozed};
use crate::ui::i18n::{os_name, t, t_args};
use crate::ui::icons::Icon;
use crate::ui::kit::{self, ButtonKind, TextInput, Tone};
use crate::ui::tokens::{Size, Space};
use crate::vm::machines::{MachineInfo, SessionRef};
use crate::vm::model::VmModel;
use crate::vm::pane_input::PaneInput;
use crate::vm::status::Status;
use crate::vm::tree::Provider;
use gpui::{AnyElement, App, Context, Entity, EventEmitter, FocusHandle, Focusable, IntoElement, KeyDownEvent, Render, ScrollHandle, SharedString, Subscription, Window, div, prelude::*};
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::Arc;

#[derive(Clone, Debug, PartialEq)]
pub enum InboxEvent {
    OpenSession(SessionRef),
    ViewDiff(SessionRef),
    Review(String),
    Close,
    Adopt(String),
}

pub struct InboxView {
    pub(super) vm: Entity<VmModel>,
    pub(super) input: Arc<dyn PaneInput>,
    pub(super) state: InboxState,
    pub(super) groups: Rc<Vec<InboxGroup>>,
    pub(super) focus: FocusHandle,
    pub(super) scroll: ScrollHandle,
    pub(super) fields: HashMap<String, (Entity<TextInput>, Subscription)>,
    pub(super) snooze_timer: kit::Timer,
    pub(super) snooze_due: Vec<i64>,
    pub(super) menus: super::menu_board::MenuBoard,
    pub(super) text_ready: std::collections::HashSet<SessionRef>,
    pub(super) menu_asked: std::collections::HashSet<String>,
    pub(super) menu_notes: HashMap<String, AnswerState>,
    pub(super) menu_sent: HashMap<String, String>,
    pub(super) menu_timer: kit::Timer,
    pub(super) text_timer: kit::Timer,
    pub(super) text_retry: super::menu_ui::Retry,
    pub(super) external: std::collections::HashSet<String>,
    _obs: Subscription,
}

impl EventEmitter<InboxEvent> for InboxView {}

impl Focusable for InboxView {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

impl InboxView {
    pub fn set_external(&mut self, external: std::collections::HashSet<String>, cx: &mut Context<Self>) {
        if self.external != external {
            self.external = external;
            cx.notify();
        }
    }

    pub fn new(vm: Entity<VmModel>, input: Arc<dyn PaneInput>, cx: &mut Context<Self>) -> InboxView {
        let obs = cx.observe(&vm, |this, _, cx| this.refresh(cx));
        let mut v = InboxView { vm, input, state: InboxState::default(), groups: Rc::new(Vec::new()), focus: cx.focus_handle(), scroll: ScrollHandle::new(), fields: HashMap::new(), snooze_timer: Default::default(), snooze_due: Vec::new(), menus: Default::default(), text_ready: Default::default(), menu_asked: Default::default(), menu_notes: HashMap::new(), menu_sent: HashMap::new(), menu_timer: Default::default(), text_timer: Default::default(), text_retry: Default::default(), external: Default::default(), _obs: obs };
        v.refresh(cx);
        v
    }

    pub fn groups(&self) -> &[InboxGroup] {
        &self.groups
    }

    pub fn refresh(&mut self, cx: &mut Context<Self>) {
        let vm = self.vm.read(cx);
        let mut inputs = vec![MachineInput { info: &vm.local, state: &vm.state, questions: &vm.questions }];
        inputs.extend(vm.peers.iter().map(|p| MachineInput { info: &p.info, state: &p.state, questions: &p.questions }));
        let mut next = build(&inputs, &self.state.dismissed, jiff::Timestamp::now());
        hide_snoozed(&mut next, |s| s.machine == vm.local.id && vm.is_snoozed(&s.id));
        super::host::overlay(&mut next, &vm.host, &vm.local.id);
        if next != *self.groups {
            self.state.prune(&next);
            self.state.prune_drafts(&next);
            self.sync_fields(&next, cx);
            self.groups = Rc::new(next);
            self.sync_menus(cx);
            cx.notify();
        }
    }

    pub fn answer(&mut self, card_id: &str, choice_key: &str, cx: &mut Context<Self>) -> Option<AnswerState> {
        let card = self.groups.iter().flat_map(|g| &g.cards).find(|c| c.id == card_id)?.clone();
        let choice = card.choices.iter().find(|c| c.key == choice_key)?.clone();
        let qid = self.state.begin(&card, &choice)?;
        let (input, target, key, label) = (self.input.clone(), card.session.clone(), choice.key.clone(), choice.label.clone());
        cx.spawn(async move |this, cx| {
            let out = cx.background_spawn(async move { input.answer(&target, &key) }).await;
            let _ = this.update(cx, |v, cx| {
                v.state.finish(&qid, &label, out);
                cx.notify();
            });
        })
        .detach();
        cx.notify();
        Some(AnswerState::Sending(choice.label))
    }

    pub(super) fn dismiss(&mut self, card_id: String, cx: &mut Context<Self>) {
        self.state.dismissed.insert(card_id);
        self.refresh(cx);
    }

    fn set_filter(&mut self, f: Option<String>, cx: &mut Context<Self>) {
        self.state.filter = f;
        cx.notify();
    }

    fn machine_name(m: &MachineInfo, cx: &App) -> SharedString {
        if m.is_local() { t_args(cx, "pane.local", &[("os", os_name().into())]) } else { SharedString::from(m.name.clone()) }
    }

    fn header(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let Counts { waiting, total, machines } = counts(&self.groups);
        let mut h = kit::page_header(Icon::Pin, t(cx, "inbox.title"), cx).debug_selector(|| "page.inbox.head".into()).min_w_0().overflow_hidden();
        if waiting > 0 {
            h = h.child(kit::tone_chip(None, t_args(cx, "inbox.waiting", &[("count", waiting.to_string())]), Tone::Status(Status::Waiting), cx));
        }
        h = h.child(div().flex_1()).child(
            kit::filter_chip("inbox-all", None, t(cx, "inbox.all"), Some(total), self.state.filter.is_none(), cx).on_click(cx.listener(|this, _, _, cx| this.set_filter(None, cx))),
        );
        for MachineCount { id, name, count: n } in machines {
            let label = name.map(|n| SharedString::from(crate::vm::share::name(cx, &n))).unwrap_or_else(|| t_args(cx, "pane.local", &[("os", os_name().into())]));
            let on = self.state.filter.as_deref() == Some(id.as_str());
            let fid = id.clone();
            h = h.child(kit::filter_chip(SharedString::from(format!("inbox-f-{id}")), None, label, Some(n), on, cx).on_click(cx.listener(move |this, _, _, cx| {
                this.set_filter(Some(fid.clone()), cx);
            })));
        }
        h
    }

    fn card_title(card: &InboxCard) -> (&'static str, Tone) {
        match card.kind {
            CardKind::Permission => ("inbox.kind.permission", Tone::Status(Status::Waiting)),
            CardKind::Question => ("inbox.kind.question", Tone::Status(Status::Waiting)),
            CardKind::Waiting => ("inbox.kind.waiting", Tone::Status(Status::Waiting)),
            CardKind::Error => ("inbox.kind.error", Tone::Status(Status::Error)),
            CardKind::Changes => ("inbox.kind.changes", Tone::Status(Status::Done)),
        }
    }

    fn answer_note(&self, card: &InboxCard, cx: &App) -> Option<AnyElement> {
        let state = card.question_id.as_ref().and_then(|q| self.state.answers.get(q)).or_else(|| self.menu_note(card));
        let el = match state {
            Some(AnswerState::Sending(label)) => kit::status_label(Status::Working, t_args(cx, "inbox.sending", &[("choice", crate::vm::share::choice(cx, label, 0))]), cx),
            Some(AnswerState::Sent(label)) => kit::status_label(Status::Done, t_args(cx, "inbox.sent", &[("choice", crate::vm::share::choice(cx, label, 0))]), cx),
            Some(AnswerState::Unavailable) => kit::status_label(Status::Stale, t(cx, "inbox.unavailable"), cx),
            Some(AnswerState::Refused) => kit::status_label(Status::Error, t(cx, "inbox.refused"), cx),
            Some(AnswerState::Changed) => kit::status_label(Status::Stale, t(cx, "inbox.menu.changed"), cx),
            Some(AnswerState::TextOnly) => kit::status_label(Status::Error, t(cx, "inbox.textOnly"), cx),
            Some(AnswerState::QuestionChanged) => kit::status_label(Status::Stale, t(cx, "inbox.reply.changed"), cx),
            Some(AnswerState::Busy) => kit::status_label(Status::Stale, t(cx, "inbox.reply.busy"), cx),
            Some(AnswerState::Draft) => kit::status_label(Status::Error, t(cx, "inbox.reply.draft"), cx),
            None if !card.can_answer && !card.choices.is_empty() => kit::status_label(Status::Stale, t(cx, "inbox.readOnly"), cx),
            None => return None,
        };
        Some(el.into_any_element())
    }

    fn render_card(&self, card: &InboxCard, cx: &mut Context<Self>) -> AnyElement {
        let (key, tone) = Self::card_title(card);
        let agent = t(cx, if card.provider == Provider::Codex { "sbar.codex" } else { "sbar.claude" });
        let tint = matches!(card.kind, CardKind::Permission | CardKind::Question | CardKind::Changes).then_some(tone);
        let title = div()
            .flex()
            .items_center()
            .gap(Space::MD)
            .child(kit::status_icon(card.status, cx))
            .child(kit::strong(t(cx, key), tone, cx))
            .child(kit::tag(agent, cx))
            .child(div().flex_1())
            .when_some(card.age.clone(), |d, age| d.child(kit::icon(Icon::Clock, Tone::Tertiary, cx)).child(kit::caption(age, cx)));
        let message = match card.kind {
            CardKind::Waiting => card.message.as_deref().map(|w| t_args(cx, "chat.waitingFor", &[("what", crate::vm::share::name(cx, w))]).to_string()),
            CardKind::Error => Some(t(cx, "inbox.errorBody").to_string()),
            _ => card.message.as_deref().map(|m| crate::vm::share::name(cx, m)),
        };
        let detail = match card.diff {
            Some(d) => Some(t_args(cx, "inbox.diff", &[("files", d.files.to_string()), ("add", d.insertions.to_string()), ("del", d.deletions.to_string())]).to_string()),
            None => card.detail.as_deref().map(|d| crate::vm::share::name(cx, d)),
        };
        let can_send = self.state.can_send(card);
        let mut buttons = kit::button_row();
        for (i, choice) in card.choices.iter().enumerate() {
            let kind = if i == 0 { ButtonKind::Primary } else { ButtonKind::Secondary };
            let (cid, ck) = (card.id.clone(), choice.key.clone());
            let b = kit::button(SharedString::from(format!("ans-{}-{}", card.id, choice.key)), None, SharedString::from(crate::vm::share::choice(cx, &choice.label, i + 1)), kind, can_send, cx);
            buttons = buttons.child(if can_send {
                b.on_click(cx.listener(move |this, _, _, cx| {
                    this.answer(&cid, &ck, cx);
                }))
            } else {
                b
            });
        }
        buttons = self.menu_buttons(card, buttons, cx);
        let open_key = if card.kind == CardKind::Changes { "inbox.viewDiff" } else { "inbox.openPane" };
        let open_kind = if card.choices.is_empty() && !self.menus.has(&card.session) { ButtonKind::Primary } else { ButtonKind::Secondary };
        let sid = card.session.clone();
        let changes = card.kind == CardKind::Changes;
        let open_ev = move || if changes { InboxEvent::ViewDiff(sid.clone()) } else { InboxEvent::OpenSession(sid.clone()) };
        let open = kit::button(SharedString::from(format!("open-{}", card.id)), None, t(cx, open_key), open_kind, card.can_open_pane, cx);
        buttons = buttons.child(if card.can_open_pane { open.on_click(cx.listener(move |_, _, _, cx| cx.emit(open_ev()))) } else { open });
        if card.session.machine == crate::vm::machines::LOCAL_ID && self.external.contains(&card.session.id) {
            let aid = card.session.id.clone();
            buttons = buttons.child(
                kit::button(SharedString::from(format!("adopt-{}", card.id)), Some(Icon::Jump), t(cx, "adopt.open"), ButtonKind::Secondary, true, cx)
                    .tooltip(kit::tip(t(cx, "adopt.tip")))
                    .on_click(cx.listener(move |_, _, _, cx| cx.emit(InboxEvent::Adopt(aid.clone())))),
            );
        }
        if changes {
            let local = card.session.machine == crate::vm::machines::LOCAL_ID;
            let rid = card.session.id.clone();
            let review = kit::button(SharedString::from(format!("review-{}", card.id)), Some(Icon::Codex), t(cx, "inbox.review"), ButtonKind::Secondary, local, cx);
            buttons = buttons.child(if local { review.on_click(cx.listener(move |_, _, _, cx| cx.emit(InboxEvent::Review(rid.clone())))) } else { review });
        }
        if card.status.needs_owner() && card.session.machine == crate::vm::machines::LOCAL_ID {
            let zid = card.id.clone();
            buttons = buttons.child(
                kit::button(SharedString::from(format!("snooze-{}", card.id)), Some(Icon::Snooze), t(cx, "inbox.snooze"), ButtonKind::Ghost, true, cx)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.snooze(&zid, cx);
                    })),
            );
        }
        if matches!(card.kind, CardKind::Error | CardKind::Changes | CardKind::Waiting) {
            let did = card.id.clone();
            buttons = buttons.child(
                kit::button(SharedString::from(format!("skip-{}", card.id)), None, t(cx, "inbox.dismiss"), ButtonKind::Ghost, true, cx)
                    .on_click(cx.listener(move |this, _, _, cx| this.dismiss(did.clone(), cx))),
            );
        }
        let selected = self.state.selected.as_deref() == Some(card.id.as_str());
        let sel_id = card.id.clone();
        let text_row = self.text_row(card, cx);
        kit::card(tint, cx)
            .id(SharedString::from(format!("card-{}", card.id)))
            .when(selected, |d| d.border_color(crate::ui::theme::theme(cx).focus))
            .on_click(cx.listener(move |this, _, window, cx| {
                this.state.selected = Some(sel_id.clone());
                if this.state.editing.as_deref() != Some(sel_id.as_str()) {
                    this.state.editing = None;
                    window.focus(&this.focus, cx);
                }
                cx.notify();
            }))
            .child(title)
            .when_some(message, |d, m| d.child(kit::text(m, crate::ui::tokens::Type::BASE, Tone::Secondary, cx)))
            .when_some(detail, |d, m| d.child(kit::code_block(m, cx)))
            .when_some(text_row, |d, r| d.child(r))
            .child(buttons)
            .when_some(self.answer_note(card, cx), |d, n| d.child(n))
            .into_any_element()
    }

    fn render_group(&self, g: &InboxGroup, cx: &mut Context<Self>) -> AnyElement {
        let place = match (&g.project, &g.branch) {
            (Some(p), Some(b)) => format!("{} / {}", crate::vm::share::name(cx, p), crate::vm::share::name(cx, b)),
            (Some(p), None) => crate::vm::share::name(cx, p),
            _ => String::new(),
        };
        let mut head = kit::group_header(Icon::Desktop, cx).child(kit::strong(SharedString::from(if g.machine.id == crate::vm::machines::LOCAL_ID { Self::machine_name(&g.machine, cx).to_string() } else { crate::vm::share::name(cx, &Self::machine_name(&g.machine, cx)) }), Tone::Primary, cx)).child(SharedString::from(place));
        head = match g.machine.role {
            Some(r) => head.child(kit::tag(t_args(cx, "inbox.role", &[("role", t(cx, r.key()).to_string())]), cx)),
            None => head.child(kit::tag(SharedString::from(crate::vm::share::name(cx, &g.title)), cx)),
        };
        let mut col = div().flex().flex_col().gap(Space::MD).child(head);
        for c in &g.cards {
            col = col.child(self.render_card(c, cx));
        }
        col.into_any_element()
    }
}

impl Render for InboxView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.retry_text_later(cx);
        let groups = self.groups.clone();
        let shown: Vec<&InboxGroup> = self.state.shown(&groups).collect();
        let mut list = div().id("inbox-list").track_scroll(&self.scroll).flex_1().min_h_0().overflow_y_scroll().px(Space::XXL + Space::XXS).py(Space::XL).flex().flex_col().gap(Space::XXL);
        if shown.is_empty() {
            list = list.child(kit::empty_state(Icon::Inbox, t(cx, "inbox.empty.title"), t(cx, "inbox.empty.body"), cx));
        }
        for g in shown {
            list = list.child(div().max_w(Size::INBOX_MAX).child(self.render_group(g, cx)));
        }
        kit::canvas_fill(cx)
            .id("inbox")
            .debug_selector(|| "page.inbox".into())
            .track_focus(&self.focus)
            .on_key_down(cx.listener(|this, ev: &KeyDownEvent, window, cx| this.on_key(ev, window, cx)))
            .flex_1()
            .min_w_0()
            .flex()
            .flex_col()
            .overflow_hidden()
            .child(self.header(cx))
            .child(list)
    }
}
