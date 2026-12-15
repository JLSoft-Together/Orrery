use crate::ui::i18n::{t, t_args};
use crate::ui::icons::Icon;
use crate::ui::kit::{self, ButtonKind, Dismiss, InputEvent, TextInput};
use crate::ui::tokens::{Size, Space};
use crate::vm::prefs_store;
use crate::vm::prompt_queue::{PaneQueue, QUEUE_MAX_ITEMS};
use gpui::{App, AppContext, Context, Entity, EventEmitter, FocusHandle, Focusable, IntoElement, KeyDownEvent, Render, SharedString, Subscription, Window, div, prelude::*};

#[derive(Clone, Debug, PartialEq)]
pub enum QueueEvent {
    Fill(String),
}

pub struct QueueView {
    session: String,
    title: String,
    input: Entity<TextInput>,
    seq: u64,
    editing: Option<String>,
    _sub: Subscription,
}

impl EventEmitter<Dismiss> for QueueView {}
impl EventEmitter<QueueEvent> for QueueView {}

impl Focusable for QueueView {
    fn focus_handle(&self, cx: &App) -> FocusHandle {
        self.input.focus_handle(cx)
    }
}

impl QueueView {
    pub fn new(session: String, title: String, cx: &mut Context<Self>) -> QueueView {
        let input = cx.new(|cx| TextInput::new(t(cx, "queue.add"), Some(Icon::Plus), cx));
        let sub = cx.subscribe(&input, |_, _, _: &InputEvent, cx| cx.notify());
        QueueView { session, title, input, seq: jiff::Timestamp::now().as_millisecond().unsigned_abs(), editing: None, _sub: sub }
    }

    pub fn queue(&self, cx: &App) -> PaneQueue {
        prefs_store::try_get(cx).and_then(|p| p.queues.get(&self.session).cloned()).unwrap_or_default()
    }

    fn edit(&self, cx: &mut Context<Self>, f: impl FnOnce(&mut PaneQueue)) {
        let key = self.session.clone();
        prefs_store::update(cx, |p| {
            let q = p.queues.entry(key.clone()).or_default();
            f(q);
            if q.is_empty() && !q.paused {
                p.queues.remove(&key);
            }
        });
        cx.notify();
    }

    pub fn set_input(&mut self, text: &str, cx: &mut Context<Self>) {
        self.input.update(cx, |i, cx| i.set_text(text, cx));
    }

    pub fn editing(&self) -> Option<&str> {
        self.editing.as_deref()
    }

    pub fn start_edit(&mut self, id: &str, cx: &mut Context<Self>) {
        let Some(text) = self.queue(cx).items.iter().find(|it| it.id == id).map(|it| it.text.clone()) else { return };
        self.editing = Some(id.to_owned());
        self.input.update(cx, |i, cx| {
            i.set_placeholder(t(cx, "queue.editing"));
            i.set_text(&text, cx);
        });
        cx.notify();
    }

    pub fn cancel_edit(&mut self, cx: &mut Context<Self>) -> bool {
        if self.editing.take().is_none() {
            return false;
        }
        self.input.update(cx, |i, cx| {
            i.set_placeholder(t(cx, "queue.add"));
            i.set_text("", cx);
        });
        cx.notify();
        true
    }

    pub fn add(&mut self, cx: &mut Context<Self>) {
        let text = self.input.read(cx).text().to_owned();
        if let Some(id) = self.editing.clone() {
            self.edit(cx, |q| q.edit_item(&id, &text));
            self.cancel_edit(cx);
            return;
        }
        if text.trim().is_empty() {
            return;
        }
        self.seq += 1;
        let id = format!("q{}", self.seq);
        self.edit(cx, |q| {
            q.add(&text, &id);
        });
        self.input.update(cx, |i, cx| i.set_text("", cx));
    }

    pub fn fill_now(&mut self, cx: &mut Context<Self>) {
        let mut next = None;
        self.edit(cx, |q| next = q.take_next());
        if let Some(it) = next {
            cx.emit(QueueEvent::Fill(it.text));
        }
    }
}

impl Render for QueueView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let q = self.queue(cx);
        let mut list = div().flex().flex_col().gap(Space::XXS);
        if q.items.is_empty() {
            list = list.child(kit::caption(t(cx, "queue.empty"), cx).p(Space::MD));
        }
        for (i, it) in q.items.iter().enumerate() {
            let (a, b, c, e) = (it.id.clone(), it.id.clone(), it.id.clone(), it.id.clone());
            list = list.child(
                kit::list_row(("queue-row", i), self.editing.as_deref() == Some(it.id.as_str()), cx)
                    .child(kit::caption(SharedString::from(format!("{}.", i + 1)), cx))
                    .child(kit::truncate(SharedString::from(it.text.clone())).flex_1())
                    .child(kit::icon_button(("queue-edit", i), Icon::Edit, cx).on_click(cx.listener(move |this, _, _, cx| this.start_edit(&e, cx))))
                    .child(kit::icon_button(("queue-up", i), Icon::ChevronUp, cx).on_click(cx.listener(move |this, _, _, cx| this.edit(cx, |q| q.move_item(&a, -1)))))
                    .child(kit::icon_button(("queue-down", i), Icon::ChevronDown, cx).on_click(cx.listener(move |this, _, _, cx| this.edit(cx, |q| q.move_item(&b, 1)))))
                    .child(kit::icon_button(("queue-del", i), Icon::Trash, cx).on_click(cx.listener(move |this, _, _, cx| this.edit(cx, |q| q.remove(&c))))),
            );
        }
        let paused = q.paused;
        let foot = kit::modal_foot(cx)
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(Space::SM)
                    .flex_1()
                    .child(kit::switch("queue-pause", !paused, true, cx).on_click(cx.listener(move |this, _, _, cx| this.edit(cx, |q| q.set_paused(!paused)))))
                    .child(kit::caption(t(cx, if paused { "queue.paused" } else { "queue.auto" }), cx)),
            )
            .child(
                kit::button("queue-fill", Some(Icon::Send), t(cx, "queue.fill"), ButtonKind::Primary, !q.items.is_empty(), cx)
                    .on_click(cx.listener(|this, _, _, cx| this.fill_now(cx))),
            );
        kit::modal(cx)
            .id("queue")
            .on_key_down(cx.listener(|this, ev: &KeyDownEvent, _, cx| match ev.keystroke.key.as_str() {
                "escape" => {
                    if !this.cancel_edit(cx) {
                        cx.emit(Dismiss);
                    }
                }
                "enter" => this.add(cx),
                _ => {}
            }))
            .on_mouse_down(gpui::MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .w(Size::MODAL_SM)
            .child(kit::modal_head(Icon::Queue, t_args(cx, "queue.title", &[("title", self.title.clone())]), cx))
            .child(
                div()
                    .p(Space::XL)
                    .flex()
                    .flex_col()
                    .gap(Space::MD)
                    .child(kit::field_box(cx).child(div().flex_1().child(self.input.clone())))
                    .child(kit::caption(t_args(cx, "queue.limit", &[("count", q.items.len().to_string()), ("max", QUEUE_MAX_ITEMS.to_string())]), cx))
                    .child(list)
                    .child(kit::caption(t(cx, "queue.never"), cx)),
            )
            .child(foot)
    }
}
