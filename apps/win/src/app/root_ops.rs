use super::commands::{Command, PaletteKind, catalog};
use super::root::{Overlay, Page, Root, cycle_theme, set_locale_saved};
use crate::features::inbox::{InboxEvent, InboxView};
use crate::features::launch::model::{NewSession as NewSessionModel, machines_from};
use crate::features::launch::{LaunchEvent, NewSessionView};
use crate::features::orbit::{OrbitEvent, OrbitView};
use crate::features::palette::{PaletteEvent, PaletteView};
use crate::features::rail::{DraggedProject, RailAgent, RailNav, RailShape, RegroupOp};
use crate::features::settings::apply_theme;
use crate::features::usage::UsageView;
use crate::features::workspace::AgentTool;
use crate::features::workspace::layout::{LocalLaunch, ToolTab};
use crate::ui::i18n::t;
use crate::vm::launch::LaunchAgent;
use crate::vm::machines::{LOCAL_ID, SessionRef};
use crate::vm::prefs_store;
use gpui::{App, AppContext, Context, Focusable, Window};

impl Root {
    pub fn show_page(&mut self, page: Page, window: &mut Window, cx: &mut Context<Self>) {
        let page = super::root::page_allowed(page, self.orbit_enabled(), self.compact);
        if page == Page::Inbox && self.page != Page::Inbox {
            self.tips_pointer(core_vm::update::tips::TipAction::Attention, window, cx);
        }
        if page == Page::Settings && self.settings.is_none() {
            let remembered = crate::features::settings::SettingsView::remembered_page(cx);
            self.open_settings_page(remembered, window, cx);
            return;
        }
        if page != Page::Settings {
            self.settings = None;
        }
        if page == Page::Inbox && self.inbox.is_none() {
            let view = cx.new(|cx| InboxView::new(self.vm.clone(), self.services.input.clone(), cx));
            let sub = cx.subscribe_in(&view, window, |this, _, ev: &InboxEvent, window, cx| match ev {
                InboxEvent::OpenSession(r) => this.open_session_ref(r, window, cx),
                InboxEvent::ViewDiff(r) => this.view_diff_ref(r, window, cx),
                InboxEvent::Review(id) => this.review(id, window, cx),
                InboxEvent::Close => this.show_page(Page::Workspace, window, cx),
                InboxEvent::Adopt(id) => this.ask_adopt(id.clone(), window, cx),
            });
            let ext = self.adopt.external().clone();
            view.update(cx, |v, cx| v.set_external(ext, cx));
            self.inbox = Some((view, sub));
        }
        if page == Page::Orbit && self.orbit.is_none() {
            let view = cx.new(|cx| OrbitView::new(self.vm.clone(), cx));
            let sub = cx.subscribe_in(&view, window, |this, _, ev: &OrbitEvent, window, cx| match ev {
                OrbitEvent::OpenSession(r) => this.open_session_ref(r, window, cx),
                OrbitEvent::ViewDiff(r) => this.view_diff_ref(r, window, cx),
                OrbitEvent::TurnReview { session, root, before, after } => this.turn_review_pair(session, root.clone(), before.clone(), after.clone(), window, cx),
                OrbitEvent::ExitCompact => this.set_compact(false, window, cx),
                OrbitEvent::OpenWorkspace => this.show_page(Page::Workspace, window, cx),
            });
            self.orbit = Some((view, sub));
        }
        if page == Page::Usage && self.usage.is_none() {
            self.usage = Some(cx.new(|cx| UsageView::new(self.vm.clone(), cx)));
        }
        if page == Page::Usage {
            self.sync_usage_query(cx);
        }
        self.ensure_tool_page(page, window, cx);
        if let Some(view) = self.tool_page(Page::Devices).cloned().and_then(|v| v.downcast::<crate::features::devices::DevicesView>().ok()) {
            view.update(cx, |v, cx| v.set_shown(page == Page::Devices, cx));
        }
        self.page = page;
        let nav = match page {
            Page::Inbox => RailNav::Inbox,
            Page::Orbit => RailNav::Orbit,
            _ => RailNav::None,
        };
        self.rail.update(cx, |r, cx| r.set_nav(nav, cx));
        self.refocus_page(window, cx);
        cx.notify();
    }

    pub(super) fn refocus_page(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        match self.page {
            Page::Orbit => {
                if let Some((o, _)) = &self.orbit {
                    let h = o.focus_handle(cx);
                    window.focus(&h, cx);
                }
            }
            Page::Inbox => {
                if let Some((v, _)) = &self.inbox {
                    let h = v.focus_handle(cx);
                    window.focus(&h, cx);
                }
            }
            Page::Workspace => self.workspace.update(cx, |w, cx| w.focus_active(window, cx)),
            Page::Settings => {
                if let Some((v, _)) = &self.settings {
                    let h = v.focus_handle(cx);
                    window.focus(&h, cx);
                }
            }
            _ => {}
        }
    }

    pub fn show_in_orbit(&mut self, id: &str, window: &mut Window, cx: &mut Context<Self>) {
        if !self.orbit_enabled() {
            return;
        }
        self.show_page(Page::Orbit, window, cx);
        if let Some((o, _)) = &self.orbit {
            o.update(cx, |o, cx| o.select_id(id, cx));
        }
    }

    pub(super) fn peer_openable(&self, r: &SessionRef, cx: &Context<Self>) -> bool {
        let vm = self.vm.read(cx);
        r.is_local() || (vm.state_for(r).is_some() && vm.state.terminal(&r.id).is_none())
    }

    pub(super) fn open_session_ref(&mut self, r: &SessionRef, window: &mut Window, cx: &mut Context<Self>) {
        if !self.peer_openable(r, cx) {
            self.note_toast(t(cx, "card.remoteUnavailable").to_string(), cx);
            return;
        }
        if self.compact {
            self.set_compact(false, window, cx);
        }
        self.open_session(&r.id, window, cx);
    }

    pub(super) fn view_diff_ref(&mut self, r: &SessionRef, window: &mut Window, cx: &mut Context<Self>) {
        if !self.peer_openable(r, cx) {
            self.note_toast(t(cx, "card.remoteUnavailable").to_string(), cx);
            return;
        }
        if self.compact {
            self.set_compact(false, window, cx);
        }
        self.view_diff(&r.id, window, cx);
    }

    pub(super) fn open_session(&mut self, id: &str, window: &mut Window, cx: &mut Context<Self>) {
        self.show_page(Page::Workspace, window, cx);
        self.workspace.update(cx, |w, cx| w.open_session(id, window, cx));
    }

    pub fn open_pane_or_session(&mut self, id: &str, window: &mut Window, cx: &mut Context<Self>) {
        let known = self.vm.read(cx).state_of(id).is_some();
        if known || !self.workspace.read(cx).may_hold_pane(id) {
            self.open_session(id, window, cx);
            return;
        }
        self.show_page(Page::Workspace, window, cx);
        self.workspace.update(cx, |w, cx| w.focus_pane(id, window, cx));
    }

    pub(super) fn rail_shape(&self, cx: &App) -> RailShape {
        let ws = self.workspace.read(cx);
        RailShape::new(ws.shape(), ws.layout().max)
    }

    pub(super) fn regroup(&mut self, op: &RegroupOp, window: &mut Window, cx: &mut Context<Self>) {
        self.show_page(Page::Workspace, window, cx);
        self.workspace.update(cx, |w, cx| match op {
            RegroupOp::Merge(ids) => {
                w.merge_sessions(ids, window, cx);
            }
            RegroupOp::Split(ids) => {
                w.split_sessions(ids, window, cx);
            }
            RegroupOp::MergeInto { id, onto } => w.merge_onto(id, onto, window, cx),
            RegroupOp::MoveTo { id, group } => {
                w.move_session(id, *group, window, cx);
            }
            RegroupOp::Detach(id) => {
                w.detach_session(id, window, cx);
            }
            RegroupOp::Isolate(id) => w.drop_session_edge(id, true, window, cx),
            RegroupOp::SplitBeside(id) => {
                w.split_beside(id, window, cx);
            }
            RegroupOp::SplitBelow(id) => {
                w.split_below(id, window, cx);
            }
        });
    }

    pub(super) fn rail_agent(&mut self, tool: RailAgent, id: &str, window: &mut Window, cx: &mut Context<Self>) {
        let tool = match tool {
            RailAgent::Compact => AgentTool::Compact,
            RailAgent::CtxSources => AgentTool::CtxSources,
            RailAgent::TurnReview => AgentTool::TurnReview,
        };
        self.agent_tool(tool, id.to_owned(), window, cx);
    }

    pub(super) fn drop_project_on_canvas(&mut self, d: &DraggedProject, window: &mut Window, cx: &mut Context<Self>) {
        self.open_project(&d.machine, &d.path, window, cx);
    }

    fn local_cwd(&self, session: &str, cx: &Context<Self>) -> Option<(bool, Option<String>)> {
        let vm = self.vm.read(cx);
        let (m, state) = vm.state_of(session)?;
        Some((m.id == LOCAL_ID, state.terminal(session).and_then(|t| t.cwd.clone())))
    }

    pub fn view_diff(&mut self, session: &str, window: &mut Window, cx: &mut Context<Self>) {
        match self.local_cwd(session, cx) {
            Some((true, Some(cwd))) => {
                self.show_page(Page::Workspace, window, cx);
                self.workspace.update(cx, |w, cx| w.open_tool(ToolTab::Changes { repo: cwd }, window, cx));
            }
            _ => self.open_session(session, window, cx),
        }
    }

    pub fn open_source(&mut self, root: &str, path: &str, line: Option<u32>, window: &mut Window, cx: &mut Context<Self>) {
        self.show_page(Page::Workspace, window, cx);
        self.workspace.update(cx, |w, cx| w.open_file(root, path, line, window, cx));
    }

    pub fn review(&mut self, session: &str, window: &mut Window, cx: &mut Context<Self>) {
        if let Some((true, Some(cwd))) = self.local_cwd(session, cx) {
            self.review_repo(cwd, window, cx);
        }
    }

    pub fn review_repo(&mut self, cwd: String, window: &mut Window, cx: &mut Context<Self>) {
        self.show_page(Page::Workspace, window, cx);
        self.workspace.update(cx, |w, cx| w.launch_local(LocalLaunch::review(cwd), window, cx));
    }

    pub fn open_palette(&mut self, kind: PaletteKind, window: &mut Window, cx: &mut Context<Self>) {
        if self.palette_kind() == Some(kind) {
            self.close_overlay(window, cx);
            return;
        }
        let tree = self.vm.read(cx).tree.clone();
        let orbit_on = self.orbit_enabled();
        let (cmds, items): (Vec<Command>, Vec<_>) = catalog(kind, &tree, cx).into_iter().filter(|(c, _)| orbit_on || *c != Command::Orbit).unzip();
        let placeholder = t(
            cx,
            match kind {
                PaletteKind::Jump => "palette.jump",
                PaletteKind::Projects => "palette.projectSearch",
                PaletteKind::Commands => "palette.placeholder",
            },
        );
        let root = self.workspace.read(cx).active_cwd(cx);
        let view = cx.new(|cx| PaletteView::new(items, placeholder, cx).with_root(root).with_wide(kind == PaletteKind::Jump));
        let sub = cx.subscribe_in(&view, window, |this, _, ev: &PaletteEvent, window, cx| {
            let cmd = match (ev, &this.overlay) {
                (PaletteEvent::Pick(ix), Some(Overlay::Palette(_, _, c, _))) => c.get(*ix).cloned(),
                _ => None,
            };
            this.close_overlay(window, cx);
            if let PaletteEvent::OpenFile(path) = ev {
                let path = path.clone();
                this.workspace.update(cx, |w, cx| w.open_file_link(&path, None, None, window, cx));
            }
            if *ev == PaletteEvent::Prompts {
                this.run_tool(super::commands::ToolCmd::Prompts, window, cx);
            }
            if let Some(cmd) = cmd {
                this.run(cmd, window, cx);
            }
        });
        let h = view.focus_handle(cx);
        window.focus(&h, cx);
        self.overlay = Some(Overlay::Palette(view, kind, cmds, sub));
        cx.notify();
    }

    pub fn open_launcher(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.open_launcher_in(None, window, cx);
    }

    pub fn open_launcher_in(&mut self, repo: Option<String>, window: &mut Window, cx: &mut Context<Self>) {
        let vm = self.vm.read(cx);
        let preferred = repo.clone().or_else(|| self.workspace.read(cx).active_session().and_then(|id| vm.state_of(&id).and_then(|(_, s)| s.terminal(&id)).and_then(|t| t.cwd.clone())));
        let (agent, saved) = prefs_store::try_get(cx).map(|p| (p.launch_agent(), p.models.clone())).unwrap_or((LaunchAgent::Claude, Default::default()));
        let model = NewSessionModel::new(machines_from(&vm.tree, &vm.worktrees.table), preferred.as_deref(), agent, saved);
        let model = model.with_extras(self.launch_extras(cx));
        let model = match repo.as_deref() {
            Some(folder) => model.with_folder(folder),
            None => model,
        };
        let git = self.services.git.clone();
        let view = cx.new(|cx| NewSessionView::new(model, git, cx));
        let sub = cx.subscribe_in(&view, window, |this, view, ev: &LaunchEvent, window, cx| {
            let models = view.read(cx).model().saved_models().clone();
            prefs_store::update(cx, |p| p.models.extend(models));
            let req = match ev {
                LaunchEvent::Templates(list) => {
                    let list = list.clone();
                    prefs_store::update(cx, |p| p.launch_templates = list);
                    return;
                }
                LaunchEvent::Quick(action) => {
                    let action = action.clone();
                    this.close_overlay(window, cx);
                    this.launch_quick(action, window, cx);
                    return;
                }
                LaunchEvent::Create(r) => {
                    if r.resume.as_deref().is_some_and(|id| crate::features::launch::resume::is_live(&this.vm.read(cx).state, id)) {
                        view.update(cx, |v, cx| v.refuse_resume(cx));
                        return;
                    }
                    if let Some(next) = view.read(cx).model().remembered(&prefs_store::try_get(cx).map(|p| p.project_defaults.clone()).unwrap_or_default()) {
                        prefs_store::update(cx, |p| p.project_defaults = next);
                    }
                    Some((**r).clone())
                }
                LaunchEvent::Dismiss => None,
            };
            this.close_overlay(window, cx);
            if let Some(r) = req {
                this.launch_with_account(r, window, cx);
            }
        });
        let h = view.focus_handle(cx);
        window.focus(&h, cx);
        self.overlay = Some(Overlay::Launch(view, sub));
        cx.notify();
    }

    pub(super) fn close_overlay(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.overlay = None;
        self.refocus_page(window, cx);
        cx.notify();
    }

    fn open_tool_here(&mut self, files: bool, window: &mut Window, cx: &mut Context<Self>) {
        let Some(cwd) = self.workspace.read(cx).active_cwd(cx).or_else(|| dirs::home_dir().map(|h| h.to_string_lossy().into_owned())) else { return };
        let tool = if files { ToolTab::Files { root: cwd } } else { ToolTab::Changes { repo: cwd } };
        self.show_page(Page::Workspace, window, cx);
        self.workspace.update(cx, |w, cx| w.open_tool(tool, window, cx));
    }

    fn open_log_here(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(cwd) = self.workspace.read(cx).active_cwd(cx).or_else(|| dirs::home_dir().map(|h| h.to_string_lossy().into_owned())) else { return };
        self.open_log(&cwd, window, cx);
    }

    pub fn open_log_push(&mut self, repo: &str, window: &mut Window, cx: &mut Context<Self>) {
        crate::features::gitlog::want_push(repo, cx);
        self.close_overlay(window, cx);
        self.open_log(repo, window, cx);
    }

    pub fn open_log(&mut self, repo: &str, window: &mut Window, cx: &mut Context<Self>) {
        self.show_page(Page::Workspace, window, cx);
        self.workspace.update(cx, |w, cx| w.open_tool(ToolTab::Log { repo: repo.to_owned() }, window, cx));
    }

    pub fn run(&mut self, cmd: Command, window: &mut Window, cx: &mut Context<Self>) {
        match cmd {
            Command::NewSession => self.open_launcher(window, cx),
            Command::Inbox => self.show_page(if self.page == Page::Inbox { Page::Workspace } else { Page::Inbox }, window, cx),
            Command::NextAsked => {
                let prev = self.page;
                self.show_page(Page::Inbox, window, cx);
                let found = self.inbox.as_ref().map(|(v, _)| v.clone()).and_then(|v| v.update(cx, |v, cx| v.select_next_waiting(cx)));
                if found.is_none() {
                    self.show_page(prev, window, cx);
                    self.note_toast(t(cx, "inbox.noneAsked").to_string(), cx);
                }
            }
            Command::Orbit if !self.orbit_enabled() => {}
            Command::Orbit => self.show_page(if self.page == Page::Orbit { Page::Workspace } else { Page::Orbit }, window, cx),
            Command::Usage => self.show_page(if self.page == Page::Usage { Page::Workspace } else { Page::Usage }, window, cx),
            Command::Jump => self.open_palette(PaletteKind::Jump, window, cx),
            Command::Find => {
                self.show_page(Page::Workspace, window, cx);
                self.workspace.update(cx, |w, cx| w.find(window, cx));
            }
            Command::NewShell => {
                self.show_page(Page::Workspace, window, cx);
                self.workspace.update(cx, |w, cx| w.new_shell(window, cx));
            }
            Command::SplitRight => self.workspace.update(cx, |w, cx| w.split_right(window, cx)),
            Command::SplitDown => self.workspace.update(cx, |w, cx| w.split_down(window, cx)),
            Command::ToggleView => self.workspace.update(cx, |w, cx| w.toggle_view(window, cx)),
            Command::CloseTab => self.workspace.update(cx, |w, cx| w.close_active(window, cx)),
            Command::Theme(id) => apply_theme(id, cx),
            Command::Locale(l) => set_locale_saved(l, cx),
            Command::OpenSession(id) => self.open_session(&id, window, cx),
            Command::Changes => self.open_tool_here(false, window, cx),
            Command::Files => self.open_tool_here(true, window, cx),
            Command::GitLog => self.open_log_here(window, cx),
            Command::Settings => {
                let page = crate::features::settings::SettingsView::remembered_page(cx);
                self.open_settings_page(page, window, cx)
            }
            Command::CycleTheme => cycle_theme(cx),
            Command::Projects => self.open_project_switcher(false, window, cx),
            Command::Layouts => self.open_layouts_dialog(window, cx),
            other => self.run_r6(other, window, cx),
        }
    }
}
