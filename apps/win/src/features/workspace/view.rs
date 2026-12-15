use super::chat::chat_view;
use super::layout::{Layout, LocalLaunch, TabId, TabKind, ViewMode};
use super::pane::{TabInfo, header_left, mode_label, tab_info, tab_lead};
use crate::term::TerminalView;
use crate::ui::i18n::{t, t_args};
use crate::ui::icons::Icon;
use crate::ui::kit::{self, Elevation};
use crate::ui::theme::theme;
use crate::ui::tokens::{Size, Space};
use crate::vm::launch::LaunchRequest;
use crate::vm::model::VmModel;
use gpui::{
    AnyElement, App, ClickEvent, Context, DragMoveEvent, EmptyView, Entity, EventEmitter, FocusHandle, Focusable, IntoElement, Render, SharedString, Subscription, Window, div,
    prelude::*,
};
use std::collections::HashMap;
use std::path::PathBuf;

#[derive(Clone, Debug, PartialEq)]
pub enum WorkspaceEvent {
    Focused(Option<String>),
}

#[derive(Clone, Debug)]
pub struct DraggedTab {
    pub id: TabId,
}

#[derive(Clone, Copy, Debug)]
pub struct SeamDrag(pub usize);

pub struct WorkspaceView {
    vm: Entity<VmModel>,
    layout: Layout,
    terms: HashMap<TabId, Entity<TerminalView>>,
    focus: FocusHandle,
    _obs: Subscription,
}

impl EventEmitter<WorkspaceEvent> for WorkspaceView {}

impl Focusable for WorkspaceView {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

impl WorkspaceView {
    pub fn new(vm: Entity<VmModel>, cx: &mut Context<Self>) -> WorkspaceView {
        let obs = cx.observe(&vm, |_, _, cx| cx.notify());
        WorkspaceView { vm, layout: Layout::default(), terms: HashMap::new(), focus: cx.focus_handle(), _obs: obs }
    }

    pub fn layout(&self) -> &Layout {
        &self.layout
    }

    pub fn shell_count(&self) -> usize {
        self.layout.groups.iter().flat_map(|g| &g.tabs).filter(|t| matches!(t.kind, TabKind::Local(_))).count()
    }

    pub fn active_session(&self) -> Option<String> {
        match &self.layout.active_tab()?.kind {
            TabKind::Session(id) => Some(id.clone()),
            TabKind::Local(_) => None,
        }
    }

    pub fn active_terminal(&self) -> Option<Entity<TerminalView>> {
        let tab = self.layout.active_tab()?;
        if tab.mode != ViewMode::Terminal {
            return None;
        }
        self.terms.get(&tab.id).cloned()
    }

    fn after_change(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let live: Vec<TabId> = self.layout.tab_ids().collect();
        self.terms.retain(|id, _| live.contains(id));
        self.focus_active(window, cx);
        cx.emit(WorkspaceEvent::Focused(self.active_session()));
        cx.notify();
    }

    pub fn focus_active(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(tab) = self.layout.active_tab().cloned() else {
            window.focus(&self.focus, cx);
            return;
        };
        if tab.mode == ViewMode::Terminal
            && let Some(term) = self.term_for(tab.id, &tab.kind, cx)
        {
            let h = term.focus_handle(cx);
            window.focus(&h, cx);
            return;
        }
        window.focus(&self.focus, cx);
    }

    fn term_for(&mut self, id: TabId, kind: &TabKind, cx: &mut Context<Self>) -> Option<Entity<TerminalView>> {
        if let Some(e) = self.terms.get(&id) {
            return Some(e.clone());
        }
        let view = match kind {
            TabKind::Local(l) => {
                let cwd = l.cwd.as_ref().map(PathBuf::from);
                let program = l.agent.program();
                cx.new(|cx| TerminalView::spawn(cwd, program, cx))
            }
            TabKind::Session(sid) => {
                let screen = self.vm.read(cx).screens.get(sid).cloned()?;
                cx.new(|cx| TerminalView::screen(&screen, cx))
            }
        };
        self.terms.insert(id, view.clone());
        Some(view)
    }

    pub fn open_session(&mut self, id: &str, window: &mut Window, cx: &mut Context<Self>) {
        self.layout.open_session(id);
        self.after_change(window, cx);
    }

    pub fn open_session_split(&mut self, id: &str, window: &mut Window, cx: &mut Context<Self>) {
        if self.layout.find_session(id).is_none() && self.layout.split_right(TabKind::Session(id.to_owned()), 1.0).is_some() {
            self.after_change(window, cx);
        } else {
            self.open_session(id, window, cx);
        }
    }

    pub fn new_shell(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.layout.new_shell();
        self.after_change(window, cx);
    }

    pub fn launch(&mut self, req: &LaunchRequest, window: &mut Window, cx: &mut Context<Self>) {
        self.layout.launch(LocalLaunch { agent: req.agent, cwd: req.cwd.clone() });
        self.after_change(window, cx);
    }

    pub fn split_right(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let kind = match self.layout.active_tab().map(|t| t.kind.clone()) {
            Some(TabKind::Local(l)) => TabKind::Local(LocalLaunch { agent: crate::vm::launch::LaunchAgent::Shell, cwd: l.cwd }),
            _ => TabKind::Local(LocalLaunch::shell()),
        };
        if self.layout.split_right(kind, 1.0).is_some() {
            self.after_change(window, cx);
        }
    }

    pub fn close_active(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(id) = self.layout.active_tab().map(|t| t.id) {
            self.layout.close(id);
            self.after_change(window, cx);
        }
    }

    pub fn toggle_view(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if matches!(self.layout.active_tab().map(|t| &t.kind), Some(TabKind::Session(_))) {
            self.layout.toggle_mode();
            self.after_change(window, cx);
        }
    }

    pub fn find(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(term) = self.active_terminal() {
            term.update(cx, |t, cx| t.open_find(window, cx));
        }
    }

    pub fn move_tab(&mut self, id: TabId, group: usize, index: usize, window: &mut Window, cx: &mut Context<Self>) {
        if self.layout.move_tab(id, group, index) {
            self.after_change(window, cx);
        }
    }

    fn set_mode(&mut self, id: TabId, mode: ViewMode, window: &mut Window, cx: &mut Context<Self>) {
        self.layout.activate(id);
        self.layout.set_mode(id, mode);
        self.after_change(window, cx);
    }

    fn pane_body(&mut self, g: usize, cx: &mut Context<Self>) -> AnyElement {
        let Some(tab) = self.layout.groups[g].active_tab().cloned() else { return div().into_any_element() };
        if let TabKind::Session(sid) = &tab.kind
            && tab.mode == ViewMode::Chat
        {
            let vm = self.vm.read(cx);
            return match vm.state_of(sid) {
                Some((_, state)) => chat_view(state, sid, cx).into_any_element(),
                None => kit::empty_state(Icon::Chat, t(cx, "ws.sessionGone"), SharedString::default(), cx).into_any_element(),
            };
        }
        match self.term_for(tab.id, &tab.kind, cx) {
            Some(term) => match term.read(cx).failed().map(str::to_owned) {
                Some(err) => kit::empty_state(Icon::Error, t_args(cx, "term.failed", &[("error", err)]), SharedString::default(), cx).into_any_element(),
                None => term.into_any_element(),
            },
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
                this.layout.close(id);
                this.after_change(window, cx);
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
    }

    fn render_group(&mut self, g: usize, cx: &mut Context<Self>) -> AnyElement {
        let group = self.layout.groups[g].clone();
        let infos: Vec<TabInfo> = {
            let vm = self.vm.read(cx);
            group.tabs.iter().map(|tab| tab_info(tab, vm, cx)).collect()
        };
        let strip = self.render_strip(g, &infos, cx);
        let mut header = kit::pane_header(cx);
        if let (Some(tab), Some(info)) = (group.active_tab(), infos.get(group.active)) {
            header = header.child(header_left(info, cx)).child(div().flex_1());
            if let (TabKind::Session(_), Some(status)) = (&tab.kind, info.status) {
                let (term_l, chat_l, chat_on) = mode_label(tab.mode, cx);
                let id = tab.id;
                header = header
                    .child(kit::status_badge(status, cx))
                    .child(
                        kit::segmented(cx)
                            .child(kit::segment(("seg-term", id.0), term_l, !chat_on, cx).on_click(cx.listener(move |this, _, w, cx| this.set_mode(id, ViewMode::Terminal, w, cx))))
                            .child(kit::segment(("seg-chat", id.0), chat_l, chat_on, cx).on_click(cx.listener(move |this, _, w, cx| this.set_mode(id, ViewMode::Chat, w, cx)))),
                    )
                    .child(kit::kbd("Ctrl+.", cx));
            }
        }
        let body = self.pane_body(g, cx);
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
            .child(div().flex_1().min_h_0().child(body))
            .into_any_element()
    }

    fn seam(&self, g: usize, cx: &mut Context<Self>) -> gpui::Div {
        let hit = kit::seam_hit(("seam", g), cx).on_drag(SeamDrag(g), |_, _, _, cx| cx.new(|_| EmptyView)).on_click(cx.listener(move |this, ev: &ClickEvent, _, cx| {
            if ev.click_count() >= 2 {
                this.layout.reset_seam(g);
                cx.notify();
            }
        }));
        kit::seam(hit, cx)
    }
}

impl Render for WorkspaceView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let root = div().id("workspace").key_context("Workspace").track_focus(&self.focus).flex_1().min_w_0().h_full().p(Space::MD).flex().flex_col();
        if self.layout.is_empty() {
            return root.child(kit::panel(Elevation::Hairline, cx).flex_1().child(kit::empty_state(Icon::Split, t(cx, "ws.empty.title"), t(cx, "ws.empty.body"), cx)));
        }
        let mut shell =
            kit::panel(Elevation::Raised, cx).id("ws-shell").flex_1().min_h_0().flex().overflow_hidden().on_drag_move(cx.listener(|this, ev: &DragMoveEvent<SeamDrag>, _, cx| {
                let w = f32::from(ev.bounds.size.width);
                if w > 0.0 {
                    let frac = f32::from(ev.event.position.x - ev.bounds.origin.x) / w;
                    if this.layout.resize_seam(ev.drag(cx).0, frac) {
                        cx.notify();
                    }
                }
            }));
        for g in 0..self.layout.groups.len() {
            if g > 0 {
                shell = shell.child(self.seam(g - 1, cx));
            }
            shell = shell.child(self.render_group(g, cx));
        }
        root.child(shell)
    }
}
