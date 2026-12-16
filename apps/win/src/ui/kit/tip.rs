use crate::ui::theme::theme;
use crate::ui::shape::{self, Corner};
use crate::ui::tokens::{Space, Type};
use gpui::{AnyView, App, Context, IntoElement, Render, SharedString, Window, div, prelude::*};

struct Tip(SharedString);

impl Render for Tip {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let th = theme(cx);
        div().px(Space::MD).py(Space::XS).rounded(shape::radius(Corner::Tag, cx)).border_1().border_color(th.line_strong).bg(th.control).text_color(th.ink).text_size(Type::SM).child(self.0.clone())
    }
}

pub fn tip(text: SharedString) -> impl Fn(&mut Window, &mut App) -> AnyView + 'static {
    move |_, cx| cx.new(|_| Tip(text.clone())).into()
}
