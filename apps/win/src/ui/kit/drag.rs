use super::surface::{Elevation, shadow};
use super::text::{Tone, icon, truncate};
use crate::ui::icons::Icon;
use crate::ui::theme::theme;
use crate::ui::tokens::{Size, Space, Type};
use gpui::{App, Context, Div, ElementId, Entity, IntoElement, Pixels, Point, Render, SharedString, Stateful, Window, div, prelude::*};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DraggedSession(pub String);

pub struct DragGhost {
    label: SharedString,
    lead: Icon,
}

impl Render for DragGhost {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let th = theme(cx);
        div()
            .h(Size::CONTROL)
            .max_w(Size::TAB_MAX)
            .flex()
            .items_center()
            .gap(Space::SM)
            .px(Space::LG)
            .rounded_full()
            .border_1()
            .border_color(crate::ui::chrome::hairline(th))
            .bg(th.raised)
            .text_color(th.ink)
            .text_size(Type::SM)
            .shadow(shadow(Elevation::Floating, cx))
            .child(icon(self.lead, Tone::Secondary, cx))
            .child(truncate(self.label.clone()))
    }
}

pub fn drag_ghost(label: SharedString, lead: Icon, cx: &mut App) -> Entity<DragGhost> {
    cx.new(|_| DragGhost { label, lead })
}

pub fn drag_ghost_at<T>(label: SharedString, lead: Icon) -> impl Fn(&T, Point<Pixels>, &mut Window, &mut App) -> Entity<DragGhost> + 'static {
    move |_, _, _, cx| drag_ghost(label.clone(), lead, cx)
}

pub fn seam_hit(id: impl Into<ElementId>, cx: &App) -> Stateful<Div> {
    let focus = theme(cx).focus;
    div().id(id).absolute().top_0().bottom_0().left(-(Size::SEAM_HIT / 2.0)).w(Size::SEAM_HIT).cursor_col_resize().hover(move |s| s.bg(focus.opacity(0.25)))
}

pub fn seam(hit: Stateful<Div>, cx: &App) -> Div {
    div().relative().w(Size::HAIRLINE).h_full().flex_none().bg(theme(cx).line).child(hit)
}

pub fn drop_edge(id: impl Into<ElementId>, right: bool, cx: &App) -> Stateful<Div> {
    let th = theme(cx);
    let d = div().id(id).absolute().top_0().bottom_0().w(Size::DROP_EDGE).border_color(th.line_strong).bg(th.focus.opacity(0.06));
    if right { d.right_0().border_l_2() } else { d.left_0().border_r_2() }
}
