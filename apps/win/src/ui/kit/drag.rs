use super::surface::{Elevation, shadow};
use super::text::{Tone, icon, truncate};
use crate::ui::icons::Icon;
use crate::ui::theme::theme;
use crate::ui::tokens::shell::{Panes, Tabs};
use crate::ui::tokens::Space;
use gpui::{App, Context, Div, ElementId, Entity, IntoElement, Pixels, Point, Render, SharedString, Stateful, Window, div, prelude::*};

const SEAM_GROUP: &str = "orrery-seam";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DraggedSession(pub String);

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DraggedPath {
    pub path: String,
    pub is_dir: bool,
}

pub struct DragGhost {
    label: SharedString,
    lead: Icon,
}

impl Render for DragGhost {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let th = theme(cx);
        div()
            .h(Tabs::H)
            .min_w(Tabs::MIN)
            .max_w(Tabs::MAX)
            .flex()
            .items_center()
            .gap(Space::SM)
            .px(Tabs::PAD_X)
            .rounded(Tabs::RADIUS)
            .border_1()
            .border_color(crate::ui::chrome::hairline(th))
            .bg(th.raised)
            .text_color(th.ink)
            .text_size(Tabs::TEXT)
            .line_height(Tabs::LINE)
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
    seam_hit_with(id, None, cx)
}

pub fn seam_hit_delayed(id: impl Into<ElementId>, hot: bool, cx: &App) -> Stateful<Div> {
    seam_hit_with(id, Some(hot), cx)
}

fn seam_hit_with(id: impl Into<ElementId>, delayed: Option<bool>, cx: &App) -> Stateful<Div> {
    let th = theme(cx);
    let (hover, held, line) = (th.ink.opacity(Panes::SPLIT_HOVER_FILL), th.ink.opacity(Panes::SPLIT_DRAG_FILL), th.extra.seam_hover);
    let band = div()
        .id("seam-band")
        .absolute()
        .top_0()
        .bottom_0()
        .left((Panes::SPLIT_HIT - Panes::SPLIT_HOVER_W) / 2.0)
        .w(Panes::SPLIT_HOVER_W)
        .rounded(Panes::SPLIT_HOVER_RADIUS)
        .flex()
        .justify_center();
    let band = match delayed {
        None => band.invisible().group_hover(SEAM_GROUP, move |s| s.visible().bg(hover)),
        Some(true) => band.bg(hover),
        Some(false) => band.invisible(),
    };
    let band = band.group_active(SEAM_GROUP, move |s| s.visible().bg(held)).child(div().w(Panes::SPLIT_LINE).h_full().bg(line));
    div().id(id).group(SEAM_GROUP).absolute().top_0().bottom_0().left(-(Panes::SPLIT_HIT / 2.0)).w(Panes::SPLIT_HIT).cursor_col_resize().child(band)
}

pub fn seam(hit: Stateful<Div>, cx: &App) -> Div {
    div().relative().w(Panes::SPLIT_W).h_full().flex_none().bg(theme(cx).extra.seam).child(hit)
}

pub fn seam_row_hit(id: impl Into<ElementId>, cx: &App) -> Stateful<Div> {
    let th = theme(cx);
    let (hover, held, line) = (th.ink.opacity(Panes::SPLIT_HOVER_FILL), th.ink.opacity(Panes::SPLIT_DRAG_FILL), th.extra.seam_hover);
    let band = div()
        .id("seam-band")
        .absolute()
        .left_0()
        .right_0()
        .top((Panes::SPLIT_HIT - Panes::SPLIT_HOVER_W) / 2.0)
        .h(Panes::SPLIT_HOVER_W)
        .rounded(Panes::SPLIT_HOVER_RADIUS)
        .flex()
        .items_center()
        .invisible()
        .group_hover(SEAM_GROUP, move |s| s.visible().bg(hover))
        .group_active(SEAM_GROUP, move |s| s.visible().bg(held))
        .child(div().h(Panes::SPLIT_LINE).w_full().bg(line));
    div().id(id).group(SEAM_GROUP).absolute().left_0().right_0().top(-(Panes::SPLIT_HIT / 2.0)).h(Panes::SPLIT_HIT).cursor_row_resize().child(band)
}

pub fn seam_row(hit: Stateful<Div>, cx: &App) -> Div {
    div().relative().h(Panes::SPLIT_W).w_full().flex_none().bg(theme(cx).extra.seam).child(hit)
}
