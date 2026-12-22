use super::chat::chat_view;
use super::hover::divider_visible;
use super::layout::{TabKind, ViewMode};
use super::look::{body_opacity, takes_term_bg};
use super::pane::{TabInfo, tab_info, tab_lead};
use super::view::{DraggedTab, SeamDrag, WorkspaceView};
use crate::ui::i18n::{t, t_args};
use crate::ui::icons::Icon;
use crate::ui::kit::{self, DraggedSession};
use crate::ui::theme::theme;
use crate::ui::tokens::Size;
use crate::ui::tokens::shell::Tabs;
use gpui::{AnyElement, App, ClickEvent, Context, DragMoveEvent, EmptyView, Hsla, IntoElement, Render, SharedString, Window, div, prelude::*};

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
                Some((_, state)) => chat_view(state, sid, window.viewport_size().width, cx).into_any_element(),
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

    pub fn strip_in_titlebar(&self) -> bool {
        self.title_host && self.layout.groups.len() == 1
    }

    pub fn title_strip(&mut self, host: bool, cx: &mut Context<Self>) -> Option<(AnyElement, Hsla)> {
        self.title_host = host;
        if !self.strip_in_titlebar() {
            return None;
        }
        let (infos, bg, _) = self.group_look(0, cx);
        let fill = bg.unwrap_or(theme(cx).extra.app_canvas);
        let strip = self.render_strip(0, &infos, bg, true, cx).flex_1().min_w_0();
        Some((strip.into_any_element(), fill))
    }

    fn group_look(&self, g: usize, cx: &App) -> (Vec<TabInfo>, Option<Hsla>, bool) {
        let group = &self.layout.groups[g];
        let infos: Vec<TabInfo> = {
            let vm = self.vm.read(cx);
            group.tabs.iter().map(|tab| tab_info(tab, vm, cx)).collect()
        };
        let terminal = group.active_tab().is_some_and(|t| t.mode == ViewMode::Terminal && !matches!(t.kind, TabKind::Tool(_)));
        let term_bg = crate::term::surface(cx);
        let bg = (terminal && takes_term_bg(term_bg, theme(cx).canvas)).then_some(term_bg);
        (infos, bg, terminal)
    }

    fn render_strip(&mut self, g: usize, infos: &[TabInfo], bg: Option<Hsla>, lift: bool, cx: &mut Context<Self>) -> gpui::Stateful<gpui::Div> {
        let group = self.layout.groups[g].clone();
        let focus = theme(cx).focus;
        let group_focused = g == self.layout.focused || self.layout.groups.len() < 2;
        let len = group.tabs.len();
        let mut tabs = div().id(("strip-tabs", g)).flex().items_center().gap(Tabs::STRIP_GAP).min_w_0().h_full().overflow_x_scroll();
        for (i, (tab, info)) in group.tabs.iter().zip(infos).enumerate() {
            let id = tab.id;
            let close =
                kit::icon_button(("tab-close", id.0), Icon::Close, cx).debug_selector(move || format!("ws.tab.{g}.{i}.close")).on_click(cx.listener(move |this, _, window, cx| {
                    cx.stop_propagation();
                    this.close_tab(id, window, cx);
                }));
            let lead = if info.status.is_some() { Icon::Terminal } else { info.lead };
            let divider = divider_visible(group.active, len, g, i, self.hover.tab);
            let pill = kit::tab(("tab", id.0), tab_lead(info, cx), info.label.clone(), (i == group.active, group_focused, divider), close, cx)
                .debug_selector(move || format!("ws.tab.{g}.{i}"))
                .on_hover(cx.listener(move |this, hovered: &bool, _, cx| this.tab_hover(g, i, *hovered, cx)))
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.layout.activate(id);
                    this.after_change(window, cx);
                }))
                .on_drag(DraggedTab { id }, kit::drag_ghost_at(info.label.clone(), lead))
                .drag_over::<DraggedTab>(move |s, _, _, _| s.border_l(Tabs::DROP_W).border_color(focus))
                .on_drop(cx.listener(move |this, d: &DraggedTab, window, cx| this.move_tab(d.id, g, i, window, cx)));
            tabs = tabs.child(if lift { pill.occlude() } else { pill });
        }
        let end = group.tabs.len();
        let add =
            kit::icon_button(("tab-new", g), Icon::Plus, cx).size(Tabs::ADD).debug_selector(move || format!("ws.add.{g}")).on_click(cx.listener(move |this, _, window, cx| {
                this.layout.focused = g;
                this.new_shell(window, cx);
            }));
        let add = if lift { add.occlude() } else { add };
        let mut strip = kit::tab_strip(cx).id(("strip", g)).debug_selector(move || format!("ws.strip.{g}"));
        if let Some(bg) = bg {
            strip = strip.bg(bg);
        }
        strip
            .child(tabs)
            .child(add)
            .child(div().flex_1().h_full())
            .on_drop(cx.listener(move |this, d: &DraggedTab, window, cx| this.move_tab(d.id, g, end, window, cx)))
            .drag_over::<DraggedSession>(move |s, _, _, _| s.border_color(focus))
            .on_drop(cx.listener(move |this, d: &DraggedSession, window, cx| this.drop_session(&d.0, g, window, cx)))
    }

    fn render_group(&mut self, g: usize, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let group = self.layout.groups[g].clone();
        let (infos, bg, terminal) = self.group_look(g, cx);
        let strip = (!self.strip_in_titlebar()).then(|| self.render_strip(g, &infos, bg, false, cx));
        let header = self.render_head(g, &group, &infos, bg, cx);
        let body = self.pane_body(g, window, cx);
        let dim = body_opacity(g, self.layout.focused, self.layout.groups.len(), terminal);
        let canvas = theme(cx).canvas;
        div()
            .bg(canvas)
            .flex_grow(group.weight)
            .flex_basis(Size::NONE)
            .min_w_0()
            .h_full()
            .flex()
            .flex_col()
            .children(strip)
            .child(header)
            .child(
                div()
                    .id(("pane-drop", g))
                    .debug_selector(move || format!("ws.body.{g}"))
                    .flex_1()
                    .min_h_0()
                    .opacity(dim)
                    .on_drop(cx.listener(move |this, d: &DraggedSession, window, cx| this.drop_session(&d.0, g, window, cx)))
                    .child(body),
            )
            .into_any_element()
    }

    fn seam(&self, g: usize, cx: &mut Context<Self>) -> gpui::Div {
        let hot = self.hover.seam_hot == Some(g);
        let hit = kit::seam_hit_delayed(("seam", g), hot, cx)
            .on_hover(cx.listener(move |this, hovered: &bool, _, cx| this.seam_hover(g, *hovered, cx)))
            .when(hot, |d| d.debug_selector(move || format!("ws.seam.{g}.hot")))
            .on_drag(SeamDrag(g), |_, _, _, cx| cx.new(|_| EmptyView))
            .on_click(cx.listener(move |this, ev: &ClickEvent, _, cx| {
                if ev.click_count() >= 2 {
                    this.layout.reset_seam(g);
                    this.weights_changed(cx);
                }
            }));
        kit::seam(hit, cx).debug_selector(move || format!("ws.seam.{g}"))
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
        let root = div().id("workspace").key_context("Workspace").track_focus(&self.focus).debug_selector(|| "workspace".into()).flex_1().min_w_0().h_full().flex().flex_col();
        if self.layout.is_empty() {
            let focus = theme(cx).focus;
            let empty = div()
                .id("ws-empty")
                .bg(theme(cx).canvas)
                .flex()
                .border_1()
                .border_color(gpui::transparent_black())
                .flex_1()
                .drag_over::<DraggedSession>(move |s, _, _, _| s.border_color(focus))
                .on_drop(cx.listener(|this, d: &DraggedSession, window, cx| this.drop_session(&d.0, 0, window, cx)))
                .child(kit::empty_state(Icon::Split, t(cx, "ws.empty.title"), t(cx, "ws.empty.body"), cx));
            return root.child(empty);
        }
        let layout = &self.layout;
        self.head_fit.retain(|id, _| layout.tab(*id).is_some());
        let mut shell = div().id("ws-shell").debug_selector(|| "ws-shell".into()).relative().flex_1().min_h_0().flex().overflow_hidden().on_drag_move(cx.listener(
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
        let jobs = self.jobs_layer(cx);
        root.relative().child(shell).children(clash).children(jobs).children(overlay)
    }
}
