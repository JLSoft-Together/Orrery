use super::layout::{Layout, LocalLaunch, MAX_GROUPS, TabId, TabKind};
use super::layout_rows::{Side, side_at};
use super::view::{DraggedTab, RowDrag, WorkspaceView};
use crate::ui::kit::{self, DraggedSession};
use crate::ui::theme::theme;
use crate::vm::prefs_store;
use gpui::{AnyElement, App, Bounds, ClickEvent, Context, Div, DragMoveEvent, EmptyView, Pixels, Point, Stateful, Window, div, prelude::*, relative};
use std::ops::Range;

pub type DropSpot = (usize, Option<Side>);

fn pane_limit(cx: &App) -> usize {
    prefs_store::try_get(cx).map_or(MAX_GROUPS, |p| p.count("maxPanes") as usize)
}

pub(super) fn empty_layout(cx: &App) -> Layout {
    Layout { max: pane_limit(cx), ..Layout::default() }
}

impl WorkspaceView {
    pub(super) fn sync_max(&mut self, cx: &mut Context<Self>) {
        let max = pane_limit(cx);
        if self.layout.max != max {
            self.layout.max = max;
            self.announce(cx);
        }
    }

    fn aim_drop(&mut self, g: usize, id: Option<TabId>, area: Bounds<Pixels>, at: Point<Pixels>, cx: &mut Context<Self>) {
        let inside = area.contains(&at) && area.size.width > Pixels::ZERO && area.size.height > Pixels::ZERO;
        let side = side_at((at.x - area.origin.x) / area.size.width, (at.y - area.origin.y) / area.size.height).filter(|_| !self.in_focus_mode());
        let next = if inside { self.layout.aim(id, g, side).map(|s| (g, s)) } else { None };
        if (next.is_some() || self.hover.drop.is_some_and(|d| d.0 == g)) && self.hover.drop != next {
            self.hover.drop = next;
            cx.notify();
        }
    }

    pub(super) fn drop_zone(&self, body: Stateful<Div>, g: usize, cx: &mut Context<Self>) -> Stateful<Div> {
        let spot = self.hover.drop.filter(|d| d.0 == g && cx.has_active_drag());
        let mark = spot.map(|(_, side)| self.drop_mark(side, cx));
        body.relative()
            .on_drag_move(cx.listener(move |this, ev: &DragMoveEvent<DraggedTab>, _, cx| {
                let id = ev.drag(cx).id;
                this.aim_drop(g, Some(id), ev.bounds, ev.event.position, cx);
            }))
            .on_drag_move(cx.listener(move |this, ev: &DragMoveEvent<DraggedSession>, _, cx| {
                let id = this.layout.find_session(&ev.drag(cx).0).map(|(g, i)| this.layout.groups[g].tabs[i].id);
                this.aim_drop(g, id, ev.bounds, ev.event.position, cx);
            }))
            .on_drop(cx.listener(move |this, d: &DraggedTab, window, cx| this.drop_tab_on(d.id, g, window, cx)))
            .on_drop(cx.listener(move |this, d: &DraggedSession, window, cx| this.drop_session_on(&d.0, g, window, cx)))
            .children(mark)
    }

    fn drop_mark(&self, side: Option<Side>, cx: &Context<Self>) -> Div {
        let focus = theme(cx).focus;
        let mark = div().debug_selector(|| "ws-drop".into()).absolute().bg(focus.opacity(0.18)).border_2().border_color(focus);
        match side {
            None => mark.inset_0(),
            Some(Side::Left) => mark.top_0().bottom_0().left_0().w(relative(0.5)),
            Some(Side::Right) => mark.top_0().bottom_0().right_0().w(relative(0.5)),
            Some(Side::Top) => mark.left_0().right_0().top_0().h(relative(0.5)),
            Some(Side::Bottom) => mark.left_0().right_0().bottom_0().h(relative(0.5)),
        }
    }

    fn drop_tab_on(&mut self, id: TabId, g: usize, window: &mut Window, cx: &mut Context<Self>) {
        let Some((_, side)) = self.hover.drop.take().filter(|d| d.0 == g) else { return cx.notify() };
        let end = self.layout.groups[g].tabs.len();
        let done = match side {
            Some(side) => self.layout.dock(id, g, side),
            None => self.layout.move_tab(id, g, end),
        };
        if done {
            self.after_change(window, cx);
        }
        cx.notify();
    }

    fn drop_session_on(&mut self, session: &str, g: usize, window: &mut Window, cx: &mut Context<Self>) {
        match self.hover.drop.take() {
            Some((at, Some(side))) if at == g => {
                if self.layout.dock_session(session, g, side).is_some() {
                    self.after_change(window, cx);
                }
            }
            _ => self.drop_session(session, g, window, cx),
        }
    }

    fn row_seam(&self, g: usize, cx: &mut Context<Self>) -> Div {
        let hit = kit::seam_row_hit(("seam-row", g), cx).on_drag(RowDrag(g), |_, _, _, cx| cx.new(|_| EmptyView)).on_click(cx.listener(move |this, ev: &ClickEvent, _, cx| {
            if ev.click_count() >= 2 {
                this.layout.reset_row(g);
                cx.notify();
            }
        }));
        kit::seam_row(hit, cx).debug_selector(move || format!("ws.seam.row.{g}"))
    }

    pub(super) fn render_column(&mut self, col: Range<usize>, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let start = col.start;
        let mut out = div()
            .id(("ws-col", start))
            .flex_grow(self.layout.groups[start].weight)
            .flex_basis(Pixels::ZERO)
            .min_w_0()
            .h_full()
            .flex()
            .flex_col()
            .on_drag_move(cx.listener(move |this, ev: &DragMoveEvent<RowDrag>, _, cx| {
                let (g, h) = (ev.drag(cx).0, ev.bounds.size.height);
                if h > Pixels::ZERO && this.layout.column_of(g).start == start && this.layout.resize_row(g, (ev.event.position.y - ev.bounds.origin.y) / h) {
                    cx.notify();
                }
            }));
        for g in col {
            if g > start {
                out = out.child(self.row_seam(g, cx));
            }
            out = out.child(self.render_group(g, window, cx));
        }
        out.into_any_element()
    }

    fn split_kind(&self) -> TabKind {
        match self.layout.active_tab().map(|t| t.kind.clone()) {
            Some(TabKind::Local(l)) => TabKind::Local(LocalLaunch::shell_in(l.cwd)),
            _ => TabKind::Local(LocalLaunch::shell()),
        }
    }

    pub fn split_right(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let kind = self.split_kind();
        if self.layout.split_right(kind, 1.0).is_some() {
            self.after_change(window, cx);
        }
    }

    pub fn split_down(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let kind = self.split_kind();
        if self.layout.is_empty() {
            return self.new_shell(window, cx);
        }
        if self.layout.split_down(kind).is_some() {
            self.after_change(window, cx);
        }
    }

    pub fn split_below(&mut self, id: &str, window: &mut Window, cx: &mut Context<Self>) -> bool {
        let cwd = self.vm.read(cx).state_of(id).and_then(|(_, s)| s.terminal(id)).and_then(|t| t.cwd.clone());
        let done = self.layout.split_below(id, TabKind::Local(LocalLaunch::shell_in(cwd))).is_some();
        if done {
            self.after_change(window, cx);
        }
        done
    }
}
