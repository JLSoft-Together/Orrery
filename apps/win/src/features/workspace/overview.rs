use super::layout::TabId;
use super::pane::{tab_info, tab_lead};
use super::view::WorkspaceView;
use crate::ui::i18n::t;
use crate::ui::icons::Icon;
use crate::ui::kit::{self, Tone};
use crate::ui::theme::theme;
use crate::ui::tokens::{Radius, Size, Space, Type};
use gpui::{AnyElement, Context, FocusHandle, FontWeight, IntoElement, KeyDownEvent, ModifiersChangedEvent, MouseButton, SharedString, Window, div, prelude::*};

pub const OVERVIEW_COLS: usize = 3;

pub struct Overview {
    pub order: Vec<TabId>,
    pub sel: usize,
    pub hold: bool,
    focus: FocusHandle,
}

pub fn step(sel: usize, len: usize, delta: isize) -> usize {
    if len == 0 {
        return 0;
    }
    (sel as isize + delta).rem_euclid(len as isize) as usize
}

impl WorkspaceView {
    pub fn overview(&self) -> Option<(&[TabId], usize)> {
        self.overview.as_ref().map(|o| (o.order.as_slice(), o.sel))
    }

    pub fn open_overview(&mut self, hold: bool, window: &mut Window, cx: &mut Context<Self>) {
        if self.overview.is_some() {
            self.overview_step(1, cx);
            return;
        }
        self.touch_mru();
        let order = self.mru.clone();
        if order.is_empty() {
            return;
        }
        let sel = usize::from(order.len() > 1);
        let focus = cx.focus_handle();
        window.focus(&focus, cx);
        self.overview = Some(Overview { order, sel, hold, focus });
        cx.notify();
    }

    pub fn overview_step(&mut self, delta: isize, cx: &mut Context<Self>) {
        if let Some(o) = self.overview.as_mut() {
            o.sel = step(o.sel, o.order.len(), delta);
            cx.notify();
        }
    }

    pub fn overview_commit(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(o) = self.overview.take() else { return };
        if let Some(id) = o.order.get(o.sel) {
            self.layout.activate(*id);
        }
        self.after_change(window, cx);
    }

    pub fn overview_pick(&mut self, ix: usize, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(o) = self.overview.as_mut() {
            o.sel = ix.min(o.order.len().saturating_sub(1));
        }
        self.overview_commit(window, cx);
    }

    pub fn overview_close(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.overview.take().is_some() {
            self.focus_active(window, cx);
            cx.notify();
        }
    }

    fn overview_key(&mut self, ev: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        let cols = OVERVIEW_COLS as isize;
        match ev.keystroke.key.as_str() {
            "tab" if ev.keystroke.modifiers.shift => self.overview_step(-1, cx),
            "tab" | "right" => self.overview_step(1, cx),
            "left" => self.overview_step(-1, cx),
            "down" => self.overview_step(cols, cx),
            "up" => self.overview_step(-cols, cx),
            "enter" => self.overview_commit(window, cx),
            "escape" => self.overview_close(window, cx),
            _ => return,
        }
        cx.stop_propagation();
    }

    fn overview_card(&self, ix: usize, id: TabId, sel: bool, cx: &mut Context<Self>) -> Option<AnyElement> {
        let tab = self.layout.tab(id)?;
        let info = {
            let vm = self.vm.read(cx);
            tab_info(tab, vm, cx)
        };
        let th = theme(cx);
        let hover = th.hover;
        let place = [info.project.clone(), info.branch.clone()].into_iter().flatten().collect::<Vec<_>>().join(" / ");
        let mut card = div()
            .id(("overview", ix))
            .w(Size::OVERVIEW_W)
            .h(Size::OVERVIEW_H)
            .flex()
            .flex_col()
            .justify_between()
            .p(Space::LG)
            .rounded(Radius::CARD)
            .border_1()
            .cursor_pointer()
            .on_click(cx.listener(move |this, _, window, cx| this.overview_pick(ix, window, cx)))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(Space::SM)
                    .min_w_0()
                    .child(tab_lead(&info, cx))
                    .child(kit::truncate(info.label.clone()).text_color(th.ink).font_weight(FontWeight::MEDIUM)),
            )
            .child(kit::caption(SharedString::from(place), cx).truncate());
        card = match info.status {
            Some(st) => card.child(kit::status_badge(st, cx)),
            None => card.child(kit::text(t(cx, "ws.overview.tool"), Type::SM, Tone::Tertiary, cx)),
        };
        card = if sel { card.border_color(th.focus).bg(th.fill_strong) } else { card.border_color(th.line).bg(th.surface).hover(move |s| s.bg(hover)) };
        Some(card.into_any_element())
    }

    pub(super) fn overview_layer(&mut self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let (order, sel, hold, focus) = {
            let o = self.overview.as_ref()?;
            (o.order.clone(), o.sel, o.hold, o.focus.clone())
        };
        let mut grid = div().flex().flex_wrap().gap(Space::MD).max_w(Size::OVERVIEW_W * OVERVIEW_COLS as f32 + Space::MD * (OVERVIEW_COLS as f32 - 1.0));
        for (ix, id) in order.iter().enumerate() {
            grid = grid.children(self.overview_card(ix, *id, ix == sel, cx));
        }
        let head = div()
            .flex()
            .items_center()
            .gap(Space::MD)
            .child(kit::icon(Icon::Grid, Tone::Secondary, cx))
            .child(kit::heading(t(cx, "ws.overview.title"), cx))
            .child(div().flex_1())
            .child(kit::kbd("Ctrl+Tab", cx))
            .child(kit::caption(t(cx, "ws.overview.hint"), cx));
        let panel = kit::popover(cx)
            .p(Space::XL)
            .gap(Space::LG)
            .track_focus(&focus)
            .key_context("Overview")
            .on_key_down(cx.listener(|this, ev: &KeyDownEvent, window, cx| this.overview_key(ev, window, cx)))
            .on_modifiers_changed(cx.listener(move |this, ev: &ModifiersChangedEvent, window, cx| {
                if hold && !ev.modifiers.control && !ev.modifiers.platform {
                    this.overview_commit(window, cx);
                }
            }))
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .child(head)
            .child(grid);
        let layer =
            kit::scrim(cx).flex().items_center().justify_center().on_mouse_down(MouseButton::Left, cx.listener(|this, _, window, cx| this.overview_close(window, cx))).child(panel);
        Some(layer.into_any_element())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn step_wraps_both_ways() {
        assert_eq!(step(0, 4, -1), 3);
        assert_eq!(step(3, 4, 1), 0);
        assert_eq!(step(1, 4, 3), 0);
        assert_eq!(step(0, 0, 1), 0);
    }
}
