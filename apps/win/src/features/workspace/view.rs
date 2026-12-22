use super::layout::{Layout, LocalLaunch, TabId, TabKind, ToolTab, ViewMode};
use super::tools::{NoToolPanes, ToolPanes, resolve_link};
use crate::term::{LocalFallback, PaneOpen, TermEvent, TerminalView, pane_host};
use crate::vm::launch::LaunchRequest;
use crate::vm::model::VmModel;
use gpui::{AnyView, App, AppContext, Context, Entity, EventEmitter, FocusHandle, Focusable, Subscription, Window};
use std::collections::HashMap;
use std::path::PathBuf;
use std::rc::Rc;

#[derive(Clone, Debug, PartialEq)]
pub enum WorkspaceEvent {
    Focused(Option<String>),
    FocusMode(bool),
    Weights(Vec<f32>),
    ViewDiff(String),
    Review(String),
    NewInRepo(String),
    Agent(super::agent_bar::AgentTool, String),
}

pub fn hub_agent(l: &LocalLaunch) -> Option<PaneOpen> {
    if l.review || l.command.is_none() {
        return None;
    }
    l.agent.program().map(|preset| PaneOpen::Agent { preset: preset.to_owned(), cwd: l.cwd.clone(), model: l.model.clone(), permission: l.permission.clone(), effort: l.effort.clone(), resume: l.resume.clone() })
}

#[derive(Clone, Debug)]
pub struct DraggedTab {
    pub id: TabId,
}

#[derive(Clone, Copy, Debug)]
pub struct SeamDrag(pub usize);

pub struct WorkspaceView {
    pub(super) vm: Entity<VmModel>,
    pub(super) layout: Layout,
    pub(super) terms: HashMap<TabId, (Entity<TerminalView>, Subscription)>,
    pub(super) tools: HashMap<TabId, AnyView>,
    pub(super) panes: Rc<dyn ToolPanes>,
    pub(super) saved_weights: Vec<f32>,
    pub(super) restores: u32,
    pub(super) focus: FocusHandle,
    pub(super) closed: Vec<super::layout_ops::ClosedTab>,
    pub(super) mru: Vec<TabId>,
    pub(super) overview: Option<super::overview::Overview>,
    pub(super) clash_pop: Option<(String, gpui::Point<gpui::Pixels>)>,
    pub(super) jobs_pop: Option<(String, gpui::Point<gpui::Pixels>)>,
    pub(super) focus_tab: Option<TabId>,
    pub(super) was_focus_mode: bool,
    pub(super) head_fit: HashMap<TabId, super::head_fit::FitSlot>,
    pub(super) head_menu: Option<super::head_menu::HeadMenu>,
    pub(super) head_press: super::head_menu::HeadMenuPress,
    pub(super) title_host: bool,
    pub(super) hover: super::hover::Hover,
    pub(super) trail: core_vm::nav::Trail,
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
        WorkspaceView {
            vm,
            layout: Layout::default(),
            terms: HashMap::new(),
            tools: HashMap::new(),
            panes: Rc::new(NoToolPanes),
            saved_weights: Vec::new(),
            restores: 0,
            focus: cx.focus_handle(),
            closed: Vec::new(),
            mru: Vec::new(),
            overview: None,
            clash_pop: None,
            jobs_pop: None,
            focus_tab: None,
            was_focus_mode: false,
            head_fit: HashMap::new(),
            head_menu: None,
            head_press: Default::default(),
            title_host: false,
            hover: Default::default(),
            trail: super::trail::empty_trail(),
            _obs: obs,
        }
    }

    pub fn set_tool_panes(&mut self, panes: Rc<dyn ToolPanes>) {
        self.panes = panes;
    }

    pub fn tool_panes(&self) -> Rc<dyn ToolPanes> {
        self.panes.clone()
    }

    pub fn set_saved_weights(&mut self, w: Vec<f32>, cx: &mut Context<Self>) {
        self.saved_weights = w;
        if self.layout.apply_weights(&self.saved_weights) {
            cx.notify();
        }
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
            _ => None,
        }
    }

    pub fn active_terminal(&self) -> Option<Entity<TerminalView>> {
        let tab = self.layout.active_tab()?;
        if tab.mode != ViewMode::Terminal {
            return None;
        }
        self.terms.get(&tab.id).map(|(t, _)| t.clone())
    }

    pub fn active_tool(&self) -> Option<AnyView> {
        self.tools.get(&self.layout.active_tab()?.id).cloned()
    }

    pub(super) fn after_change(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let live: Vec<TabId> = self.layout.tab_ids().collect();
        self.terms.retain(|id, _| live.contains(id));
        self.tools.retain(|id, _| live.contains(id));
        self.layout.apply_weights(&self.saved_weights);
        self.touch_mru();
        self.hover.tab = None;
        self.focus_active(window, cx);
        cx.emit(WorkspaceEvent::Focused(self.active_session()));
        let fm = self.in_focus_mode();
        if fm != self.was_focus_mode {
            self.was_focus_mode = fm;
            cx.emit(WorkspaceEvent::FocusMode(fm));
        }
        cx.notify();
    }

    pub(super) fn weights_changed(&mut self, cx: &mut Context<Self>) {
        let w = self.layout.weights();
        if w.len() >= 2 && w != self.saved_weights {
            self.saved_weights = w.clone();
            cx.emit(WorkspaceEvent::Weights(w));
        }
        cx.notify();
    }

    pub fn focus_active(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(tab) = self.layout.active_tab().cloned() else {
            window.focus(&self.focus, cx);
            return;
        };
        if let TabKind::Tool(tool) = &tab.kind {
            let view = self.tool_for(tab.id, tool, window, cx);
            let panes = self.panes.clone();
            if !panes.focus(&view, window, cx) {
                window.focus(&self.focus, cx);
            }
            return;
        }
        if tab.mode == ViewMode::Terminal
            && let Some(term) = self.term_for(tab.id, &tab.kind, window, cx)
        {
            let h = term.focus_handle(cx);
            window.focus(&h, cx);
            return;
        }
        window.focus(&self.focus, cx);
    }

    pub(super) fn tool_for(&mut self, id: TabId, tool: &ToolTab, window: &mut Window, cx: &mut Context<Self>) -> AnyView {
        if let Some(v) = self.tools.get(&id) {
            return v.clone();
        }
        let v = self.panes.create(tool, window, cx);
        self.tools.insert(id, v.clone());
        v
    }

    pub fn active_cwd(&self, cx: &App) -> Option<String> {
        match &self.layout.active_tab()?.kind {
            TabKind::Tool(ToolTab::Changes { repo }) => Some(repo.clone()),
            TabKind::Tool(ToolTab::Files { root }) => Some(root.clone()),
            TabKind::Tool(ToolTab::Log { repo }) => Some(repo.clone()),
            kind => self.tab_cwd(kind, cx),
        }
    }

    fn tab_cwd(&self, kind: &TabKind, cx: &App) -> Option<String> {
        match kind {
            TabKind::Local(l) => l.cwd.clone().or_else(|| dirs::home_dir().map(|h| h.to_string_lossy().into_owned())),
            TabKind::Session(sid) => self.vm.read(cx).state_of(sid).and_then(|(_, s)| s.terminal(sid)).and_then(|t| t.cwd.clone()),
            TabKind::Tool(_) => None,
        }
    }

    pub(super) fn term_for(&mut self, id: TabId, kind: &TabKind, window: &mut Window, cx: &mut Context<Self>) -> Option<Entity<TerminalView>> {
        if let Some((e, _)) = self.terms.get(&id) {
            return Some(e.clone());
        }
        let view = match kind {
            TabKind::Local(l) => {
                let command = l.command.clone();
                match (pane_host(cx), hub_agent(l)) {
                    (Some(host), Some(open)) => {
                        let fallback = l.resume.is_none().then(|| LocalFallback { cwd: l.cwd.clone(), command });
                        cx.new(|cx| TerminalView::hub_agent(open, fallback, host, cx))
                    }
                    (Some(host), None) if command.is_none() => {
                        let cwd = l.cwd.clone();
                        cx.new(|cx| TerminalView::hub_shell(cwd, host, cx))
                    }
                    _ => {
                        let cwd = l.cwd.as_ref().map(PathBuf::from);
                        cx.new(|cx| TerminalView::spawn(cwd, command.as_deref(), cx))
                    }
                }
            }
            TabKind::Session(sid) => {
                let vm = self.vm.read(cx);
                match vm.screens.get(sid).cloned() {
                    Some(screen) => cx.new(|cx| TerminalView::screen(&screen, cx)),
                    None => {
                        let pids = vm.state.terminal(sid).map(|t| t.pids()).unwrap_or_default();
                        let host = pane_host(cx).filter(|_| !pids.is_empty())?;
                        cx.new(|cx| TerminalView::attach(pids, host, cx))
                    }
                }
            }
            TabKind::Tool(_) => return None,
        };
        let cwd = self.tab_cwd(kind, cx);
        crate::term::problem_scan::watch(&view, cwd.clone(), cx);
        let history = match kind {
            TabKind::Local(l) if super::cmd_target::is_shell(l) => Some(l.cwd.clone()),
            _ => None,
        };
        let sub = cx.subscribe_in(&view, window, move |this: &mut Self, term, ev: &TermEvent, window, cx| match ev {
            TermEvent::OpenFile { path, line } => this.open_file_link(path, *line, cwd.as_deref(), window, cx),
            TermEvent::Commands(done) => {
                if let Some(tab_cwd) = &history {
                    let at = tab_cwd.clone().or_else(|| term.read(cx).session().and_then(|s| s.marks().lock().cwd.clone()));
                    crate::vm::cmd_history::record(at.as_deref(), done.clone(), cx);
                }
            }
        });
        self.terms.insert(id, (view.clone(), sub));
        Some(view)
    }

    pub fn open_file_link(&mut self, path: &str, line: Option<u32>, cwd: Option<&str>, window: &mut Window, cx: &mut Context<Self>) {
        let Some((root, abs)) = resolve_link(path, cwd) else { return };
        self.open_file(&root, &abs, line, window, cx);
    }

    pub fn open_file(&mut self, root: &str, path: &str, line: Option<u32>, window: &mut Window, cx: &mut Context<Self>) {
        self.record_spot(root, path, line);
        self.reveal_file(root, path, line, window, cx);
    }

    pub(super) fn reveal_file(&mut self, root: &str, path: &str, line: Option<u32>, window: &mut Window, cx: &mut Context<Self>) {
        let tool = ToolTab::Files { root: root.to_owned() };
        let id = self.layout.open_tool(tool.clone());
        self.after_change(window, cx);
        let view = self.tool_for(id, &tool, window, cx);
        let panes = self.panes.clone();
        panes.reveal(&view, path, line, window, cx);
    }

    pub fn open_file_right(&mut self, root: &str, path: &str, line: Option<u32>, window: &mut Window, cx: &mut Context<Self>) {
        self.record_spot(root, path, line);
        let tool = ToolTab::Files { root: root.to_owned() };
        let id = self.layout.open_tool_right(tool.clone());
        self.after_change(window, cx);
        let view = self.tool_for(id, &tool, window, cx);
        let panes = self.panes.clone();
        panes.reveal(&view, path, line, window, cx);
    }

    pub fn open_tool(&mut self, tool: ToolTab, window: &mut Window, cx: &mut Context<Self>) {
        self.layout.open_tool(tool);
        self.after_change(window, cx);
    }

    pub fn open_session(&mut self, id: &str, window: &mut Window, cx: &mut Context<Self>) {
        self.layout.open_session(id);
        self.after_change(window, cx);
    }

    pub fn focus_command(&mut self, command: &str, window: &mut Window, cx: &mut Context<Self>) -> bool {
        let found = self.layout.focus_command(command);
        if found {
            self.after_change(window, cx);
        }
        found
    }

    pub fn open_sessions(&self) -> std::collections::HashSet<String> {
        self.layout
            .groups
            .iter()
            .flat_map(|g| &g.tabs)
            .filter_map(|t| match &t.kind {
                TabKind::Session(s) => Some(s.clone()),
                _ => None,
            })
            .collect()
    }

    pub fn has_session(&self, id: &str) -> bool {
        self.layout.find_session(id).is_some()
    }

    pub fn close_session(&mut self, id: &str, window: &mut Window, cx: &mut Context<Self>) -> bool {
        let mut closed = false;
        while let Some((g, i)) = self.layout.find_session(id) {
            let tab = self.layout.groups[g].tabs[i].id;
            self.remember(tab);
            if !self.layout.close(tab) {
                break;
            }
            closed = true;
        }
        if closed {
            self.after_change(window, cx);
        }
        closed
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
        self.layout.launch(LocalLaunch::from_request(req));
        self.after_change(window, cx);
    }

    pub fn launch_local(&mut self, l: LocalLaunch, window: &mut Window, cx: &mut Context<Self>) {
        self.layout.launch(l);
        self.after_change(window, cx);
    }

    pub fn split_right(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let kind = match self.layout.active_tab().map(|t| t.kind.clone()) {
            Some(TabKind::Local(l)) => TabKind::Local(LocalLaunch::shell_in(l.cwd)),
            _ => TabKind::Local(LocalLaunch::shell()),
        };
        if self.layout.split_right(kind, 1.0).is_some() {
            self.after_change(window, cx);
        }
    }

    pub fn close_active(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(id) = self.layout.active_tab().map(|t| t.id) {
            self.close_tab(id, window, cx);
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
}
