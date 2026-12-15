use super::chat::chat_view;
use super::layout::{TabKind, ViewMode};
use super::pane::{TabInfo, header_left, mode_label, tab_info, tab_lead};
use super::view::{DraggedTab, SeamDrag, WorkspaceEvent, WorkspaceView};
use crate::ui::i18n::{t, t_args};
use crate::ui::icons::Icon;
use crate::ui::kit::{self, DraggedSession, Elevation};
use crate::ui::theme::theme;
use crate::ui::tokens::{Size, Space};
use gpui::{AnyElement, ClickEvent, Context, DragMoveEvent, EmptyView, IntoElement, Render, SharedString, Window, div, prelude::*};

impl WorkspaceView {
    fn pane_body(&mut self, g: usize, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let Some(tab) = self.layout.groups[g].active_tab().cloned() else { return div().into_any_element() };
        if let TabKind::Tool(tool) = &tab.kind {
            return self.tool_for(tab.id, tool, window, cx).into_any_element();
        }
        if let TabKind::Session(sid) = &tab.kind
            && tab.mode == ViewMode::Chat
        {
            let vm = self.vm.read(cx);
            return match vm.state_of(sid) {
                Some((_, state)) => chat_view(state, sid, cx).into_any_element(),
                None => kit::empty_state(Icon::Chat, t(cx, "ws.sessionGone"), SharedString::default(), cx).into_any_element(),
            };
        }
        match self.term_for(tab.id, &tab.kind, window, cx) {
            Some(term) => {
                let (failed, pending, unowned) = {
                    let v = term.read(cx);
                    (v.failed().map(str::to_owned), v.pending(), v.unowned())
                };
                match failed {
                    Some(err) => kit::empty_state(Icon::Error, t_args(cx, "term.failed", &[("error", err)]), SharedString::default(), cx).into_any_element(),
                    None if unowned => kit::empty_state(Icon::Terminal, t(cx, "term.notAttached.title"), t(cx, "term.notOwned.body"), cx).into_any_element(),
                    None if pending => kit::empty_state(Icon::Terminal, t(cx, "term.attaching"), SharedString::default(), cx).into_any_element(),
                    None => term.into_any_element(),
                }
            }
            None => kit::empty_state(Icon::Terminal, t(cx, "term.notAttached.title"), t(cx, "term.notAttached.body"), cx).into_any_element(),
        }
    }

    fn render_strip(&mut self, g: usize, infos: &[TabInfo], cx: &mut Context<Self>) -> gpui::Stateful<gpui::Div> {
        let group = self.layout.groups[g].clone();
        let focus = theme(cx).focus;
        let mut strip = kit::tab_strip(cx).id(("strip", g));
        for (i, (tab, info)) in group.tabs.iter().zip(infos).enumerate() {
            let id = tab.id;
            let close = kit::icon_button(("tab-close", id.0), Icon::Close, cx).on_click(cx.listener(move |this, _, window, cx| {
                cx.stop_propagation();
                this.close_tab(id, window, cx);
            }));
            let lead = if info.status.is_some() { Icon::Terminal } else { info.lead };
            let pill = kit::tab(("tab", id.0), tab_lead(info, cx), info.label.clone(), i == group.active, close, cx)
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.layout.activate(id);
                    this.after_change(window, cx);
                }))
                .on_drag(DraggedTab { id }, kit::drag_ghost_at(info.label.clone(), lead))
                .drag_over::<DraggedTab>(move |s, _, _, _| s.border_color(focus))
                .on_drop(cx.listener(move |this, d: &DraggedTab, window, cx| this.move_tab(d.id, g, i, window, cx)));
            strip = strip.child(pill);
        }
        let end = group.tabs.len();
        strip
            .child(div().flex_1().h_full())
            .child(kit::icon_button(("tab-new", g), Icon::Plus, cx).on_click(cx.listener(move |this, _, window, cx| {
                this.layout.focused = g;
                this.new_shell(window, cx);
            })))
            .on_drop(cx.listener(move |this, d: &DraggedTab, window, cx| this.move_tab(d.id, g, end, window, cx)))
            .drag_over::<DraggedSession>(move |s, _, _, _| s.border_color(focus))
            .on_drop(cx.listener(move |this, d: &DraggedSession, window, cx| this.drop_session(&d.0, g, window, cx)))
    }

    fn render_group(&mut self, g: usize, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let group = self.layout.groups[g].clone();
        let infos: Vec<TabInfo> = {
            let vm = self.vm.read(cx);
            group.tabs.iter().map(|tab| tab_info(tab, vm, cx)).collect()
        };
        let strip = self.render_strip(g, &infos, cx);
        let mut header = kit::pane_header(cx);
        if let (Some(tab), Some(info)) = (group.active_tab(), infos.get(group.active)) {
            header = header.child(header_left(info, cx)).child(div().flex_1());
            if let (TabKind::Session(sid), Some(status)) = (&tab.kind, info.status) {
                let (term_l, chat_l, chat_on) = mode_label(tab.mode, cx);
                let id = tab.id;
                if let Some(n) = info.changes {
                    let sid = sid.clone();
                    header = header.child(
                        kit::chip(("pane-changes", id.0), Some(Icon::Diff), t_args(cx, "pane.viewChanges", &[("count", n.to_string())]), cx)
                            .cursor_pointer()
                            .on_click(cx.listener(move |_, _, _, cx| cx.emit(WorkspaceEvent::ViewDiff(sid.clone())))),
                    );
                }
                header = header.children(self.clash_chip(id, sid, cx));
                header = header
                    .child(kit::status_badge(status, cx))
                    .child(
                        kit::segmented(cx)
                            .child(kit::segment(("seg-term", id.0), term_l, !chat_on, cx).on_click(cx.listener(move |this, _, w, cx| this.set_mode(id, ViewMode::Terminal, w, cx))))
                            .child(kit::segment(("seg-chat", id.0), chat_l, chat_on, cx).on_click(cx.listener(move |this, _, w, cx| this.set_mode(id, ViewMode::Chat, w, cx)))),
                    )
                    .child(kit::kbd("Ctrl+Alt+V", cx));
            }
        }
        if self.in_focus_mode() && g == self.layout.focused {
            header = header.child(
                kit::chip(("focus-exit", g), Some(Icon::Focus), t(cx, "ws.focus.exit"), cx)
                    .cursor_pointer()
                    .on_click(cx.listener(|this, _, window, cx| this.toggle_focus_mode(window, cx))),
            );
        }
        let bar = match group.active_tab().map(|t| (t.id, t.kind.clone())) {
            Some((id, TabKind::Session(sid))) => self.agent_bar(id, &sid, cx),
            _ => None,
        };
        let body = self.pane_body(g, window, cx);
        kit::panel(Elevation::Hairline, cx)
            .rounded_none()
            .border_0()
            .flex_grow(group.weight)
            .flex_basis(Size::NONE)
            .min_w_0()
            .h_full()
            .flex()
            .flex_col()
            .child(strip)
            .child(header)
            .children(bar)
            .child(
                div().id(("pane-drop", g)).flex_1().min_h_0().on_drop(cx.listener(move |this, d: &DraggedSession, window, cx| this.drop_session(&d.0, g, window, cx))).child(body),
            )
            .into_any_element()
    }

    fn seam(&self, g: usize, cx: &mut Context<Self>) -> gpui::Div {
        let hit = kit::seam_hit(("seam", g), cx).on_drag(SeamDrag(g), |_, _, _, cx| cx.new(|_| EmptyView)).on_click(cx.listener(move |this, ev: &ClickEvent, _, cx| {
            if ev.click_count() >= 2 {
                this.layout.reset_seam(g);
                this.weights_changed(cx);
            }
        }));
        kit::seam(hit, cx)
    }

    fn edge(&self, right: bool, cx: &mut Context<Self>) -> gpui::Stateful<gpui::Div> {
        let focus = theme(cx).focus;
        kit::drop_edge(if right { "edge-right" } else { "edge-left" }, right, cx)
            .drag_over::<DraggedTab>(move |s, _, _, _| s.bg(focus.opacity(0.18)).border_color(focus))
            .on_drop(cx.listener(move |this, d: &DraggedTab, window, cx| this.drop_to_edge(d.id, right, window, cx)))
            .drag_over::<DraggedSession>(move |s, _, _, _| s.bg(focus.opacity(0.18)).border_color(focus))
            .on_drop(cx.listener(move |this, d: &DraggedSession, window, cx| this.drop_session_edge(&d.0, right, window, cx)))
    }
}

impl Render for WorkspaceView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let root = div().id("workspace").key_context("Workspace").track_focus(&self.focus).flex_1().min_w_0().h_full().p(Space::MD).flex().flex_col();
        if self.layout.is_empty() {
            let focus = theme(cx).focus;
            let empty = kit::panel(Elevation::Hairline, cx)
                .id("ws-empty")
                .flex_1()
                .drag_over::<DraggedSession>(move |s, _, _, _| s.border_color(focus))
                .on_drop(cx.listener(|this, d: &DraggedSession, window, cx| this.drop_session(&d.0, 0, window, cx)))
                .child(kit::empty_state(Icon::Split, t(cx, "ws.empty.title"), t(cx, "ws.empty.body"), cx));
            return root.child(empty);
        }
        let mut shell = kit::panel(Elevation::Raised, cx).id("ws-shell").relative().flex_1().min_h_0().flex().overflow_hidden().on_drag_move(cx.listener(
            |this, ev: &DragMoveEvent<SeamDrag>, _, cx| {
                let w = f32::from(ev.bounds.size.width);
                if w > 0.0 {
                    let frac = f32::from(ev.event.position.x - ev.bounds.origin.x) / w;
                    if this.layout.resize_seam(ev.drag(cx).0, frac) {
                        this.weights_changed(cx);
                    }
                }
            },
        ));
        let focus_mode = self.in_focus_mode();
        for g in 0..self.layout.groups.len() {
            if focus_mode && g != self.layout.focused {
                continue;
            }
            if g > 0 && !focus_mode {
                shell = shell.child(self.seam(g - 1, cx));
            }
            shell = shell.child(self.render_group(g, window, cx));
        }
        let dragging = !focus_mode && cx.has_active_drag() && self.layout.groups.len() < super::layout::MAX_GROUPS;
        if dragging {
            shell = shell.child(self.edge(false, cx)).child(self.edge(true, cx));
        }
        let overlay = self.overview_layer(cx);
        let clash = self.clash_layer(cx);
        root.relative().child(shell).children(clash).children(overlay)
    }
}
