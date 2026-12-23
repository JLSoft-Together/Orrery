use crate::ui::i18n::t;
use crate::ui::icons::Icon;
use crate::ui::kit::{self, ButtonKind};
use crate::ui::tokens::Space;
use crate::vm::status::Status;
use gpui::{App, ClickEvent, Div, SharedString, Window, div, prelude::*};

#[derive(Clone, Debug, PartialEq)]
pub struct Note {
    pub text: SharedString,
    pub error: bool,
}

impl Note {
    pub fn good(text: SharedString) -> Note {
        Note { text, error: false }
    }

    pub fn bad(text: SharedString) -> Note {
        Note { text, error: true }
    }
}

fn wrap_text(text: SharedString) -> Div {
    div().flex_1().min_w_0().child(text)
}

pub(super) fn note_box(n: &Note, cx: &App) -> Div {
    let (ic, st) = if n.error { (Icon::Error, Status::Error) } else { (Icon::Done, Status::Done) };
    kit::banner(ic, st, cx).child(wrap_text(n.text.clone()))
}

pub(super) fn warn_box(text: SharedString, cx: &App) -> Div {
    kit::banner(Icon::Waiting, Status::Waiting, cx).child(wrap_text(text))
}

pub(super) fn failed_box(id: &'static str, message: SharedString, retry: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static, cx: &App) -> Div {
    div()
        .flex()
        .flex_col()
        .gap(Space::SM)
        .child(kit::banner(Icon::Error, Status::Error, cx).child(wrap_text(message)))
        .child(div().flex().child(kit::button(id, Some(Icon::Refresh), t(cx, "disk.x3.retry"), ButtonKind::Secondary, true, cx).on_click(retry)))
}

pub(super) fn line() -> Div {
    div().flex().flex_wrap().items_center().gap(Space::MD)
}

pub(super) fn column() -> Div {
    div().flex().flex_col().gap(Space::MD)
}
