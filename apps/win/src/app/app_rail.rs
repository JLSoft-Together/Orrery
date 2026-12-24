use super::commands::Command;
use super::root::{Page, Root};
use crate::ui::i18n::{t, t_args};
use crate::ui::icons::{Icon, sized};
use crate::ui::kit;
use crate::ui::shape::{self, Corner};
use crate::ui::theme::theme;
use crate::ui::tokens::parts::{Button, Tip};
use crate::ui::tokens::shell::{AppRail, SideRight};
use crate::ui::tokens::{Size, Space};
use gpui::{AnyElement, App, BoxShadow, Context, IntoElement, MouseButton, Role, SharedString, Stateful, div, point, prelude::*};

pub struct Stop {
    pub id: &'static str,
    pub page: Page,
    pub icon: Icon,
    pub key: &'static str,
}

const fn stop(id: &'static str, page: Page, icon: Icon, key: &'static str) -> Stop {
    Stop { id, page, icon, key }
}

pub const STOPS: [Stop; 8] = [
    stop("app-rail.workspace", Page::Workspace, Icon::Layout, "set.page.workspace"),
    stop("app-rail.inbox", Page::Inbox, Icon::Inbox, "rail.inbox"),
    stop("app-rail.orbit", Page::Orbit, Icon::Orbit, "rail.orbit"),
    stop("app-rail.usage", Page::Usage, Icon::Chart, "usage.title"),
    stop("app-rail.run", Page::Run, Icon::Play, "run.title"),
    stop("app-rail.devices", Page::Devices, Icon::Device, "devices.title"),
    stop("app-rail.disk", Page::Disk, Icon::Disk, "disk.title"),
    stop("app-rail.history", Page::History, Icon::History, "history.title"),
];

pub fn visible_stops(orbit_on: bool) -> impl Iterator<Item = &'static Stop> {
    STOPS.iter().filter(move |s| orbit_on || s.page != Page::Orbit)
}

fn rail_button(id: &'static str, icon: Icon, label: SharedString, on: bool, cx: &App) -> Stateful<gpui::Div> {
    let th = theme(cx);
    let (ink, hover) = (if on { th.ink } else { th.ink_muted }, th.ink.opacity(AppRail::HOVER));
    let ring = vec![BoxShadow { color: th.focus, offset: point(Size::NONE, Size::NONE), blur_radius: Size::NONE, spread_radius: Button::RING, inset: false }];
    let glyph = div().when(!on, |d| d.opacity(AppRail::IDLE).group_hover(id, |s| s.opacity(1.0))).child(sized(icon, ink, AppRail::ICON));
    div()
        .id(id)
        .debug_selector(|| id.into())
        .group(id)
        .role(Role::Button)
        .aria_label(label.clone())
        .aria_selected(on)
        .tab_index(0)
        .relative()
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .size(AppRail::BTN)
        .rounded(shape::radius(Corner::Control, cx))
        .cursor_pointer()
        .tooltip_show_delay(Tip::DELAY)
        .children(kit::mark(kit::e2e_id("button", id), "button").label(label.clone()))
        .tooltip(kit::tip(label))
        .map(|d| if on { d.bg(th.ink.opacity(AppRail::ACTIVE)) } else { d.hover(move |s| s.bg(hover)) })
        .focus_visible(move |s| s.shadow(ring))
        .on_mouse_down(MouseButton::Left, |_, window, _| window.prevent_default())
        .child(glyph)
}

fn unread_dot(cx: &App) -> AnyElement {
    let th = theme(cx);
    div()
        .debug_selector(|| "app-rail.unread".into())
        .absolute()
        .top(Space::XS - Size::HAIRLINE)
        .right(Space::XS - Size::HAIRLINE)
        .size(SideRight::DOT + Space::XS)
        .rounded_full()
        .border_2()
        .border_color(th.chrome)
        .bg(th.extra.unread)
        .into_any_element()
}

impl Root {
    pub(super) fn app_rail(&self, divider: bool, cx: &mut Context<Self>) -> AnyElement {
        let waiting = self.vm.read(cx).tree.waiting;
        let group = || div().flex().flex_none().flex_col().items_center().gap(AppRail::GAP);
        let mut top = group();
        for s in visible_stops(self.orbit_enabled()) {
            let page = s.page;
            let alert = page == Page::Inbox && waiting > 0;
            let label = if alert { t_args(cx, "rail.inboxCount", &[("count", waiting.to_string())]) } else { t(cx, s.key) };
            top = top.child(rail_button(s.id, s.icon, label, self.page == page, cx).when(alert, |d| d.child(unread_dot(cx))).on_click(cx.listener(move |this, _, window, cx| this.show_page(page, window, cx))));
        }
        let gear = rail_button("app-rail.settings", Icon::Gear, t(cx, "rail.settings"), self.page == Page::Settings, cx).on_click(cx.listener(|this, _, window, cx| this.run(Command::Settings, window, cx)));
        let th = theme(cx);
        let line = div().debug_selector(|| "app-rail.line".into()).absolute().top(AppRail::LINE_INSET).bottom(AppRail::LINE_INSET).right_0().w(Size::HAIRLINE).bg(th.line);
        div()
            .id("app-rail")
            .debug_selector(|| "app-rail".into())
            .relative()
            .flex()
            .flex_none()
            .flex_col()
            .items_center()
            .justify_between()
            .w(AppRail::W)
            .h_full()
            .pt(AppRail::PAD_TOP)
            .pb(AppRail::PAD_BOTTOM)
            .overflow_hidden()
            .bg(th.chrome)
            .child(top)
            .child(group().child(gear))
            .when(divider, |d| d.child(line))
            .into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_page_has_one_stop_with_its_own_icon_and_label() {
        let pages = [Page::Workspace, Page::Inbox, Page::Orbit, Page::Usage, Page::Run, Page::Devices, Page::Disk, Page::History];
        for p in pages {
            assert_eq!(STOPS.iter().filter(|s| s.page == p).count(), 1, "{p:?}");
        }
        for (i, a) in STOPS.iter().enumerate() {
            assert!(STOPS[i + 1..].iter().all(|b| a.icon != b.icon && a.key != b.key && a.id != b.id));
        }
    }

    #[test]
    fn orbit_stop_hides_unless_enabled() {
        assert!(visible_stops(true).any(|s| s.page == Page::Orbit));
        assert!(visible_stops(false).all(|s| s.page != Page::Orbit));
        assert_eq!(visible_stops(false).count(), STOPS.len() - 1);
    }
}
