use super::list::own_radius;
use super::mark::MIN_CONTRAST;
use super::view::{RailEvent, RailNav, RailView};
use crate::ui::i18n::{t, t_args};
use crate::ui::icons::{Icon, sized};
use crate::ui::kit::{self, Tone};
use crate::ui::shape::{self, Corner};
use crate::ui::theme::{Theme, mix, readable, theme};
use crate::ui::tokens::parts::Tip;
use crate::ui::tokens::shell::SideTree;
use crate::ui::tokens::{Size, Space, Type};
use crate::vm::orbit::StatusFilter;
use crate::vm::prefs::RailMode;
use gpui::{AnyElement, App, Context, Div, FontWeight, Hsla, IntoElement, MouseButton, SharedString, Stateful, div, prelude::*};

const QUERY_SHOW_MAX: usize = 40;
const SEARCH_FILL: f32 = 0.05;

fn clip_query(q: &str) -> String {
    if q.chars().count() <= QUERY_SHOW_MAX {
        return q.to_owned();
    }
    let head: String = q.chars().take(QUERY_SHOW_MAX).collect();
    format!("{head}...")
}

fn soft(ink: Hsla, share: f32, th: &Theme) -> Hsla {
    readable(mix(th.chrome, ink, share), th.chrome, MIN_CONTRAST)
}

fn nav_shell(id: &'static str, on: bool, cx: &App) -> Stateful<Div> {
    let th = theme(cx);
    let hover = th.ink.opacity(SideTree::NAV_HOVER);
    let d = div()
        .id(id)
        .debug_selector(|| id.into())
        .flex()
        .flex_none()
        .items_center()
        .gap(SideTree::NAV_GAP)
        .px(SideTree::NAV_PAD_X)
        .py(SideTree::NAV_PAD_Y)
        .rounded(own_radius(SideTree::HOST_RADIUS, Corner::Control, cx))
        .text_size(Type::BASE)
        .line_height(Type::BASE_LINE)
        .font_weight(FontWeight::MEDIUM)
        .whitespace_nowrap()
        .cursor_pointer()
        .tooltip_show_delay(Tip::DELAY);
    if on { d.bg(th.fill).text_color(th.ink) } else { d.text_color(soft(th.ink, SideTree::NAV_IDLE, th)).hover(move |s| s.bg(hover)) }
}

fn nav_icon(icon: Icon, on: bool, cx: &App) -> AnyElement {
    let th = theme(cx);
    sized(icon, if on { th.ink } else { soft(th.ink, SideTree::NAV_IDLE, th) }, SideTree::NAV_ICON).into_any_element()
}

impl RailView {
    fn nav_row(&self, id: &'static str, icon: Icon, key: &str, nav: RailNav, cx: &mut Context<Self>) -> Stateful<Div> {
        let on = self.nav == nav && nav != RailNav::None;
        let row = nav_shell(id, on, cx).child(nav_icon(icon, on, cx));
        if self.mode == RailMode::Icons {
            return row.justify_center().px(Size::NONE).tooltip(kit::tip(t(cx, key)));
        }
        row.child(kit::truncate(t(cx, key)))
    }

    fn mode_button(&self, cx: &mut Context<Self>) -> Stateful<Div> {
        kit::icon_button("rail-mode", Icon::Sidebar, cx).tooltip(kit::tip(t_args(cx, "rail.mode.tip", &[("mode", t(cx, self.mode.next().key()).to_string())]))).on_click(
            cx.listener(|this, _, _, cx| {
                cx.stop_propagation();
                this.cycle_mode(cx);
            }),
        )
    }

    fn search_row(&self, icons: bool, cx: &mut Context<Self>) -> Stateful<Div> {
        let fill = theme(cx).ink.opacity(SEARCH_FILL);
        let row = nav_shell("rail-search", false, cx).bg(fill).child(nav_icon(Icon::Search, false, cx)).on_click(cx.listener(|_, _, _, cx| cx.emit(RailEvent::OpenPalette)));
        if icons {
            return row.justify_center().px(Size::NONE).tooltip(kit::tip(t(cx, "rail.search")));
        }
        let keys = div().flex_none().invisible().group_hover("rail-search", |s| s.visible()).child(kit::kbd_compact("Ctrl+K", cx));
        row.group("rail-search").py(Space::XS).child(kit::truncate(t(cx, "rail.search"))).child(keys).child(self.mode_button(cx))
    }

    fn status_tabs(&self, cx: &mut Context<Self>) -> Div {
        let mut seg = kit::segmented(cx);
        for f in [StatusFilter::All, StatusFilter::Needs, StatusFilter::Running, StatusFilter::Done] {
            seg = seg.child(kit::segment(SharedString::from(format!("rail-filter-{}", f.key())), t(cx, f.key()), self.status_filter == f, cx).on_click(cx.listener(
                move |this, _, _, cx| {
                    cx.stop_propagation();
                    this.set_status_filter(f, cx);
                },
            )));
        }
        div().flex().child(seg)
    }

    pub(super) fn header(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let waiting = self.tree.waiting;
        let icons = self.mode == RailMode::Icons;
        let mut col = div().flex().flex_none().flex_col().gap(Space::XXS).px(if icons { Space::XS } else { SideTree::NAV_PAD_X }).pt(Space::MD).pb(Space::XS);
        if icons {
            col = col.child(div().flex().justify_center().child(self.mode_button(cx)));
        }
        col.child(self.search_row(icons, cx))
            .when(!icons, |c| c.child(self.status_tabs(cx)))
            .when(!icons && self.tree.session_count > 0, |c| c.child(div().on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation()).child(self.filter.clone())))
            .child(
                self.nav_row("rail-inbox", Icon::Inbox, "rail.inbox", RailNav::Inbox, cx)
                    .when(waiting > 0 && !icons, |r| r.child(kit::attention_badge(waiting, cx)))
                    .on_click(cx.listener(|_, _, _, cx| cx.emit(RailEvent::OpenInbox))),
            )
            .child(
                self.nav_row("rail-orbit", Icon::Orbit, "rail.orbit", RailNav::Orbit, cx)
                    .when(!icons, |r| r.child(kit::count(self.tree.session_count, cx)))
                    .on_click(cx.listener(|_, _, _, cx| cx.emit(RailEvent::OpenOrbit))),
            )
            .when(!icons, |c| c.child(self.nav_row("rail-tasks", Icon::Tasks, "rail.tasks", RailNav::None, cx)).child(self.group_label(cx)))
            .when(icons, |c| c.child(kit::rule(cx).my(Space::XS)))
    }

    fn group_label(&self, cx: &App) -> Div {
        let th = theme(cx);
        shape::label(&t(cx, "rail.projects"), cx)
            .debug_selector(|| "rail-tree.group".into())
            .h(SideTree::GROUP_H)
            .flex()
            .flex_none()
            .items_center()
            .px(SideTree::GROUP_PAD_X)
            .text_size(Type::SM)
            .line_height(Type::SM_LINE)
            .font_weight(FontWeight::SEMIBOLD)
            .text_color(soft(th.ink_muted, SideTree::GROUP_TEXT, th))
    }

    pub(super) fn footer(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let icons = self.mode == RailMode::Icons;
        let gear = self.nav_row("rail-settings", Icon::Gear, "rail.settings", RailNav::None, cx).on_click(cx.listener(|_, _, _, cx| cx.emit(RailEvent::OpenSettings)));
        let help = nav_shell("rail-help", false, cx).child(nav_icon(Icon::Help, false, cx)).tooltip(kit::tip(t(cx, "rail.help")));
        let foot = div()
            .debug_selector(|| "rail-tree.foot".into())
            .flex()
            .flex_none()
            .gap(Space::XXS)
            .px(if icons { Space::XS } else { SideTree::FOOT_PAD_X })
            .py(SideTree::FOOT_PAD_Y)
            .border_t_1()
            .border_color(theme(cx).extra.side_divider);
        if icons { foot.flex_col().child(gear).child(help.justify_center().px(Size::NONE)) } else { foot.items_center().child(gear.flex_1().min_w_0()).child(help) }
    }

    pub(super) fn no_match(&self, cx: &mut Context<Self>) -> AnyElement {
        let filtering = self.is_filtering();
        let title = if filtering { t_args(cx, "rail.filter.none", &[("query", clip_query(self.query.trim()))]) } else { t(cx, "rail.filter.noneStatus") };
        let mut col = div().flex().flex_col().items_center().gap(Space::SM).p(Space::LG).child(kit::icon(Icon::Search, Tone::Tertiary, cx)).child(kit::caption(title, cx));
        if filtering {
            col = col.child(
                kit::button("rail-filter-palette", Some(Icon::Search), t(cx, "rail.filter.palette"), kit::ButtonKind::Secondary, true, cx)
                    .on_click(cx.listener(|this, _, _, cx| this.open_palette_for_filter(cx))),
            );
        }
        col.into_any_element()
    }
}
