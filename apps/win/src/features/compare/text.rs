use super::diff::{DiffList, Shown};
use crate::ui::i18n::{t, t_args};
use crate::ui::icons::Icon;
use crate::ui::kit::{self, ButtonKind, Dismiss, TextArea, TextAreaEvent, Tone};
use crate::ui::tokens::{Size, Space};
use crate::vm::status::Status;
use crate::vm::text_compare::{MAX_BYTES, MAX_LINES, TextResult, Which, compare, too_large};
use gpui::{AnyElement, App, AppContext, Context, Entity, EventEmitter, FocusHandle, Focusable, IntoElement, KeyDownEvent, Render, SharedString, Subscription, Window, div, prelude::*};
use std::sync::Arc;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TextState {
    Idle,
    Working,
    Identical,
    Differs,
    TooLarge(Which),
}

pub struct TextCompareView {
    focus: FocusHandle,
    left: Entity<TextArea>,
    right: Entity<TextArea>,
    state: TextState,
    diff: DiffList,
    seq: u64,
    _subs: Vec<Subscription>,
}

impl EventEmitter<Dismiss> for TextCompareView {}

impl Focusable for TextCompareView {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

impl TextCompareView {
    pub fn new(cx: &mut Context<Self>) -> TextCompareView {
        let left = cx.new(|cx| TextArea::new("x5-left", t(cx, "x5.text.leftHint"), cx));
        let right = cx.new(|cx| TextArea::new("x5-right", t(cx, "x5.text.rightHint"), cx));
        let watch = |area: &Entity<TextArea>, cx: &mut Context<Self>| {
            cx.subscribe(area, |this, _, ev: &TextAreaEvent, cx| match ev {
                TextAreaEvent::Changed(_) => this.invalidate(cx),
                TextAreaEvent::Submit => this.run(cx),
            })
        };
        let subs = vec![watch(&left, cx), watch(&right, cx)];
        TextCompareView { focus: cx.focus_handle(), left, right, state: TextState::Idle, diff: DiffList::default(), seq: 0, _subs: subs }
    }

    pub fn area(&self, side: Which) -> &Entity<TextArea> {
        match side {
            Which::Left => &self.left,
            Which::Right => &self.right,
        }
    }

    pub fn state(&self) -> TextState {
        self.state
    }

    pub fn shown(&self) -> Option<&Arc<Shown>> {
        self.diff.shown()
    }

    fn invalidate(&mut self, cx: &mut Context<Self>) {
        self.seq += 1;
        self.state = TextState::Idle;
        self.diff.set(None);
        cx.notify();
    }

    pub fn put(&mut self, side: Which, text: &str, cx: &mut Context<Self>) {
        if too_large(text) {
            self.invalidate(cx);
            self.state = TextState::TooLarge(side);
            return;
        }
        self.area(side).clone().update(cx, |a, cx| a.set_text(text, cx));
    }

    pub fn paste(&mut self, side: Which, cx: &mut Context<Self>) {
        if let Some(text) = cx.read_from_clipboard().and_then(|c| c.text()) {
            self.put(side, &text.replace('\r', ""), cx);
        }
    }

    pub fn run(&mut self, cx: &mut Context<Self>) {
        let (a, b) = (self.left.read(cx).text().to_owned(), self.right.read(cx).text().to_owned());
        self.seq += 1;
        let mine = self.seq;
        self.state = TextState::Working;
        self.diff.set(None);
        let task = cx.background_spawn(async move {
            match compare(&a, &b) {
                TextResult::TooLarge(w) => (TextState::TooLarge(w), None),
                TextResult::Identical => (TextState::Identical, None),
                TextResult::Differs(file) => (TextState::Differs, Some(Shown::of(&file))),
            }
        });
        cx.spawn(async move |this, cx| {
            let (state, shown) = task.await;
            let _ = this.update(cx, |v, cx| {
                if v.seq == mine {
                    v.state = state;
                    v.diff.set(shown.map(Arc::new));
                    cx.notify();
                }
            });
        })
        .detach();
        cx.notify();
    }

    pub fn set_two(&mut self, two: bool, cx: &mut Context<Self>) {
        self.diff.set_two(two);
        cx.notify();
    }

    fn side(&self, side: Which, id: &'static str, clear: &'static str, label: &'static str, cx: &mut Context<Self>) -> impl IntoElement {
        let head = div()
            .flex()
            .items_center()
            .gap(Space::SM)
            .child(kit::strong(t(cx, label), Tone::Primary, cx).flex_1())
            .child(kit::button(id, Some(Icon::Copy), t(cx, "x5.text.paste"), ButtonKind::Ghost, true, cx).on_click(cx.listener(move |this, _, _, cx| this.paste(side, cx))))
            .child(kit::button(clear, None, t(cx, "x5.text.clear"), ButtonKind::Ghost, true, cx).on_click(cx.listener(move |this, _, _, cx| this.put(side, "", cx))));
        div().flex().flex_col().flex_1().min_w_0().gap(Space::XS).child(head).child(self.area(side).clone())
    }

    fn result(&self, cx: &App) -> AnyElement {
        let note = |ic: Icon, status: Status, text: SharedString, cx: &App| kit::banner(ic, status, cx).child(text).into_any_element();
        match self.state {
            TextState::Idle => kit::caption(t(cx, "x5.text.idle"), cx).p(Space::MD).into_any_element(),
            TextState::Working => kit::shimmer(5, cx).into_any_element(),
            TextState::Identical => note(Icon::Done, Status::Done, t(cx, "x5.text.identical"), cx),
            TextState::TooLarge(w) => {
                let side = t(cx, if w == Which::Left { "x5.text.left" } else { "x5.text.right" }).to_string();
                let args = [("side", side), ("kb", (MAX_BYTES / 1024).to_string()), ("lines", MAX_LINES.to_string())];
                note(Icon::Error, Status::Error, t_args(cx, "x5.text.tooLarge", &args), cx)
            }
            TextState::Differs => self.diff.element(cx),
        }
    }
}

impl Render for TextCompareView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let two = self.diff.two();
        let areas = div()
            .flex()
            .gap(Space::MD)
            .child(self.side(Which::Left, "x5-paste-left", "x5-clear-left", "x5.text.left", cx))
            .child(self.side(Which::Right, "x5-paste-right", "x5-clear-right", "x5.text.right", cx));
        let body = div().flex().flex_col().flex_1().min_h_0().gap(Space::MD).p(Space::XL).child(areas).child(div().flex_1().min_h_0().overflow_hidden().child(self.result(cx)));
        let foot = kit::modal_foot(cx)
            .child(kit::button("x5-one", None, t(cx, "x5.diff.one"), if two { ButtonKind::Ghost } else { ButtonKind::Secondary }, true, cx).on_click(cx.listener(|this, _, _, cx| this.set_two(false, cx))))
            .child(kit::button("x5-two", None, t(cx, "x5.diff.two"), if two { ButtonKind::Secondary } else { ButtonKind::Ghost }, true, cx).on_click(cx.listener(|this, _, _, cx| this.set_two(true, cx))))
            .child(div().flex_1())
            .child(kit::button("x5-close", None, t(cx, "res.close"), ButtonKind::Ghost, true, cx).on_click(cx.listener(|_, _, _, cx| cx.emit(Dismiss))))
            .child(kit::button("x5-run", Some(Icon::Diff), t(cx, "x5.text.run"), ButtonKind::Primary, true, cx).on_click(cx.listener(|this, _, _, cx| this.run(cx))));
        kit::modal(cx)
            .id("x5-text")
            .track_focus(&self.focus)
            .on_key_down(cx.listener(|_, ev: &KeyDownEvent, _, cx| {
                if ev.keystroke.key == "escape" {
                    cx.emit(Dismiss);
                }
            }))
            .on_mouse_down(gpui::MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .w(Size::MODAL_W * 1.3)
            .max_w_full()
            .h(Size::MODAL_H * 1.25)
            .max_h_full()
            .child(kit::modal_head(Icon::Diff, t(cx, "x5.text.title"), cx))
            .child(body)
            .child(foot)
    }
}
