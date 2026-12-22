use super::commands::ToolCmd;
use super::root::{Overlay, Page, Root};
use crate::features::resources::ResourcesView;
use crate::ui::kit::Dismiss;
use gpui::{AppContext, Context, Entity, EventEmitter, Focusable, Render, Window};

impl Root {
    pub(super) fn ensure_tool_page(&mut self, page: Page, window: &mut Window, cx: &mut Context<Self>) {
        if let Some((_, v)) = self.tool_pages.iter().find(|(p, _)| *p == page) {
            if let Ok(run) = v.clone().downcast::<crate::features::run::RunView>() {
                let cwd = self.workspace.read(cx).active_cwd(cx);
                run.update(cx, |r, cx| r.set_root(cwd, cx));
            }
            if let Ok(history) = v.clone().downcast::<crate::features::history::HistoryView>() {
                history.update(cx, |h, cx| h.appeared(cx));
            }
            return;
        }
        let view: Option<gpui::AnyView> = match page {
            Page::History => {
                let v = cx.new(|cx| crate::features::history::HistoryView::new(self.vm.clone(), cx));
                let sub = cx.subscribe_in(&v, window, |this, _, ev: &crate::features::history::HistoryEvent, window, cx| match ev {
                    crate::features::history::HistoryEvent::OpenSession(id) => this.open_session(id, window, cx),
                    crate::features::history::HistoryEvent::OpenRecap => this.open_recap(window, cx),
                    crate::features::history::HistoryEvent::Resume(req) => this.resume_session(req, window, cx),
                });
                self.keep(sub);
                Some(v.into())
            }
            Page::Run => {
                let cwd = self.workspace.read(cx).active_cwd(cx);
                let v = cx.new(|cx| crate::features::run::RunView::new(cwd, cx));
                let sub = cx.subscribe_in(&v, window, |this, _, ev: &crate::features::run::RunUiEvent, window, cx| match ev {
                    crate::features::run::RunUiEvent::FillAgent(text) => this.fill_active_agent(text.clone(), cx),
                    crate::features::run::RunUiEvent::Release => this.run_tool(ToolCmd::Release, window, cx),
                    crate::features::run::RunUiEvent::Emulators => this.show_page(Page::Devices, window, cx),
                    crate::features::run::RunUiEvent::Clean => this.run_tool(ToolCmd::DiskClean, window, cx),
                    crate::features::run::RunUiEvent::Tool(tool, root, config) => this.open_run_tool(*tool, root.clone(), config.clone(), window, cx),
                });
                self.keep(sub);
                Some(v.into())
            }
            Page::Devices => {
                let v = cx.new(crate::features::devices::DevicesView::new);
                let sub = cx.subscribe_in(&v, window, |this, _, ev: &crate::features::devices::DevicesEvent, window, cx| match ev {
                    crate::features::devices::DevicesEvent::Open(tool, serial, name) => this.open_device_tool(*tool, serial.clone(), name.clone(), window, cx),
                });
                self.keep(sub);
                Some(v.into())
            }
            Page::Disk => {
                let v = cx.new(crate::features::disk::DiskView::new);
                let sub = cx.subscribe_in(&v, window, |this, _, ev: &crate::features::disk::DiskEvent, window, cx| match ev {
                    crate::features::disk::DiskEvent::Open(tool) => this.open_disk_tool(*tool, window, cx),
                });
                self.keep(sub);
                Some(v.into())
            }
            _ => None,
        };
        if let Some(v) = view {
            self.tool_pages.push((page, v));
        }
    }

    pub(super) fn check_clashes(&mut self, active: bool, cx: &mut Context<Self>) {
        let now = crate::vm::clash::all_keys(&self.vm.read(cx).state);
        let prefs = crate::vm::prefs_store::try_get(cx).cloned().unwrap_or_default();
        let fresh = crate::vm::clash::fresh(&self.clash_seen, &now, &prefs.clash_ignored);
        let live: std::collections::HashSet<String> = self.vm.read(cx).state.terminals.iter().filter(|t| t.ended_at.is_none()).map(|t| t.id.clone()).collect();
        if prefs.clash_ignored.iter().any(|k| k.split('\u{1f}').next().is_some_and(|s| !live.contains(s))) && !live.is_empty() {
            crate::vm::prefs_store::update(cx, |p| {
                crate::vm::clash::prune_ignored(&mut p.clash_ignored, &|s| live.contains(s));
            });
        }
        self.clash_seen = now;
        if fresh.is_empty() || !prefs.clash_toast || !prefs.notifications || active {
            return;
        }
        let n = clash_notice(&fresh, cx);
        self.services.notifier.post(&n);
        self.posted.push(n);
    }

    pub fn resume_session(&mut self, req: &crate::vm::launch::LaunchRequest, window: &mut Window, cx: &mut Context<Self>) {
        self.show_page(Page::Workspace, window, cx);
        self.workspace.update(cx, |w, cx| {
            if !req.command().is_some_and(|c| w.focus_command(&c, window, cx)) {
                w.launch(req, window, cx);
            }
        });
    }

    pub fn fill_active_agent(&mut self, text: String, cx: &mut Context<Self>) {
        let Some(id) = self.workspace.read(cx).active_session() else { return };
        let target = crate::vm::machines::SessionRef { machine: crate::vm::machines::LOCAL_ID.to_owned(), id };
        let input = self.services.input.clone();
        cx.background_spawn(async move { input.insert(&target, &text) }).detach();
    }

    pub fn tool_page(&self, page: Page) -> Option<&gpui::AnyView> {
        self.tool_pages.iter().find(|(p, _)| *p == page).map(|(_, v)| v)
    }

    pub fn dialog_id(&self) -> Option<&'static str> {
        match &self.overlay {
            Some(Overlay::Dialog(_, id, _)) => Some(id),
            _ => None,
        }
    }

    pub fn dialog(&self) -> Option<&gpui::AnyView> {
        match &self.overlay {
            Some(Overlay::Dialog(v, ..)) => Some(v),
            _ => None,
        }
    }

    pub fn open_dialog<V: Render + EventEmitter<Dismiss> + Focusable>(&mut self, id: &'static str, view: Entity<V>, window: &mut Window, cx: &mut Context<Self>) {
        let sub = cx.subscribe_in(&view, window, |this, _, _: &Dismiss, window, cx| this.close_overlay(window, cx));
        let h = view.focus_handle(cx);
        window.focus(&h, cx);
        self.overlay = Some(Overlay::Dialog(view.into(), id, vec![sub]));
        cx.notify();
    }

    pub(super) fn attach_dialog_sub(&mut self, sub: gpui::Subscription) {
        if let Some(Overlay::Dialog(_, _, subs)) = &mut self.overlay {
            subs.push(sub);
        }
    }

    fn toggle_page(&mut self, page: Page, window: &mut Window, cx: &mut Context<Self>) {
        let target = if self.page == page { Page::Workspace } else { page };
        self.show_page(target, window, cx);
    }

    pub fn run_tool(&mut self, tool: ToolCmd, window: &mut Window, cx: &mut Context<Self>) {
        match tool {
            ToolCmd::Run => self.toggle_page(Page::Run, window, cx),
            ToolCmd::Devices => self.toggle_page(Page::Devices, window, cx),
            ToolCmd::Disk => self.toggle_page(Page::Disk, window, cx),
            ToolCmd::History => self.toggle_page(Page::History, window, cx),
            ToolCmd::Resources => {
                let vm = self.vm.clone();
                let view = cx.new(|cx| ResourcesView::new(vm, cx));
                let sub = cx.subscribe_in(&view, window, |this, _, _: &crate::features::resources::ResourcesEvent, window, cx| this.run_tool(ToolCmd::Processes, window, cx));
                self.keep(sub);
                self.open_dialog("resources", view, window, cx);
            }
            ToolCmd::DevTools => {
                let view = cx.new(crate::features::devtools::DevToolsView::new);
                self.open_dialog("devtools", view, window, cx);
            }
            ToolCmd::PlanBoard => {
                let cwd = self.workspace.read(cx).active_cwd(cx);
                let view = cx.new(|cx| crate::features::agent::PlanBoardView::new(cwd, cx));
                self.open_dialog("plan", view, window, cx);
            }
            ToolCmd::CompareText => {
                let view = cx.new(crate::features::compare::TextCompareView::new);
                self.open_dialog("compare-text", view, window, cx);
            }
            ToolCmd::CompareTrees => {
                let repo = self.workspace.read(cx).active_cwd(cx).unwrap_or_default();
                let agents = self.agents_at(cx);
                let view = cx.new(|cx| crate::features::compare::WtCompareView::new(repo, agents, cx));
                self.open_dialog("compare-trees", view, window, cx);
            }
            ToolCmd::Prompts => {
                let vars = self.active_vars(cx);
                let view = cx.new(|cx| crate::features::agent::PromptPickerView::new(vars, cx));
                let sub = cx.subscribe_in(&view, window, |this, _, ev: &crate::features::agent::PickerEvent, window, cx| match ev {
                    crate::features::agent::PickerEvent::Insert(text) => this.fill_active_agent(text.clone(), cx),
                    crate::features::agent::PickerEvent::New => this.open_settings_page(crate::features::settings::SettingsPage::Workspace, window, cx),
                });
                self.keep(sub);
                self.open_dialog("prompts", view, window, cx);
            }
            other @ (ToolCmd::Release
            | ToolCmd::PairPhone
            | ToolCmd::DiskClean
            | ToolCmd::DiskDupes
            | ToolCmd::DiskApps
            | ToolCmd::DiskMove
            | ToolCmd::DiskSnap
            | ToolCmd::Processes) => self.run_sheet_tool(other, window, cx),
            ToolCmd::Queue => {
                if let Some(id) = self.workspace.read(cx).active_session() {
                    self.open_queue(id, window, cx);
                }
            }
        }
    }

    fn agents_at(&self, cx: &gpui::App) -> Vec<crate::vm::wt_compare::AgentAt> {
        self.vm
            .read(cx)
            .state
            .terminals
            .iter()
            .filter(|t| t.ended_at.is_none())
            .filter_map(|t| {
                let provider = t.provider.clone()?;
                let name = t.alias.clone().unwrap_or_else(|| t.title.clone());
                Some(crate::vm::wt_compare::AgentAt { cwd: t.cwd.clone()?, label: core_vm::text::mask_text(&format!("{provider}: {name}")) })
            })
            .collect()
    }

    fn active_vars(&self, cx: &gpui::App) -> crate::vm::prompts::VarContext {
        let vm = self.vm.read(cx);
        let term = self.workspace.read(cx).active_session().and_then(|id| vm.state.terminal(&id).cloned());
        let cwd = term.as_ref().and_then(|t| t.cwd.clone()).or_else(|| self.workspace.read(cx).active_cwd(cx));
        crate::vm::prompts::VarContext { branch: term.as_ref().and_then(|t| t.git_branch.clone()), project: cwd.as_deref().map(crate::vm::tree::project_name), cwd }
    }

    pub(super) fn sample_quota(&mut self, cx: &mut Context<Self>) {
        let now = jiff::Timestamp::now().as_second();
        let vm = self.vm.read(cx);
        let (a, b) = (vm.state.limits.clone(), vm.state.codex_limits.clone());
        self.full_at = [crate::vm::quota::observe(&mut self.quota, "claude", a.as_ref(), now), crate::vm::quota::observe(&mut self.quota, "codex", b.as_ref(), now)];
    }

    pub(super) fn auto_fill_queues(&mut self, cx: &mut Context<Self>) {
        let statuses: Vec<(String, String)> = self.vm.read(cx).state.terminals.iter().map(|t| (t.id.clone(), t.status.clone())).collect();
        let auto = crate::vm::prefs_store::try_get(cx).is_some_and(|p| p.queue_auto);
        let mut fills = Vec::new();
        for (id, st) in &statuses {
            let prev = self.last_status.insert(id.clone(), st.clone());
            let ready = crate::vm::prefs_store::try_get(cx).and_then(|p| p.queues.get(id)).is_some_and(|q| crate::vm::prompt_queue::should_auto_fill(q, prev.as_deref(), Some(st)));
            if auto && ready {
                fills.push(id.clone());
            }
        }
        for id in fills {
            let mut next = None;
            crate::vm::prefs_store::update(cx, |p| next = p.queues.get_mut(&id).and_then(|q| q.take_next()));
            if let Some(it) = next {
                let target = crate::vm::machines::SessionRef { machine: crate::vm::machines::LOCAL_ID.to_owned(), id };
                let input = self.services.input.clone();
                cx.background_spawn(async move { input.insert(&target, &it.text) }).detach();
            }
        }
    }
}

fn clash_notice(keys: &[String], cx: &gpui::App) -> crate::vm::notify::Notification {
    let (session, path) = keys[0].split_once('\u{1f}').unwrap_or_default();
    let file = std::path::Path::new(path).file_name().map(|f| f.to_string_lossy().into_owned()).unwrap_or_default();
    crate::vm::notify::Notification {
        id: format!("clash:{session}:{path}"),
        thread: "clash".into(),
        title: crate::ui::i18n::t(cx, "agent.clash.toastTitle").to_string(),
        body: crate::ui::i18n::t_args(cx, "agent.clash.toastBody", &[("file", file), ("count", keys.len().to_string())]).to_string(),
        session: crate::vm::machines::SessionRef { machine: crate::vm::machines::LOCAL_ID.to_owned(), id: session.to_owned() },
        security: false,
        open_label: crate::ui::i18n::t(cx, "notify.open").to_string(),
        actions: Vec::new(),
        reply: None,
    }
}

impl Root {
    pub fn open_quick_open(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        use crate::features::quickopen::{ID, QuickEvent, QuickOpenView};
        if self.dialog_id() == Some(ID) {
            self.close_overlay(window, cx);
            return;
        }
        let root = self.workspace.read(cx).active_cwd(cx);
        let recent = root.as_deref().and_then(|r| crate::vm::prefs_store::try_get(cx).map(|p| crate::vm::quick_open::recent_for(&p.quick_recent, r))).unwrap_or_default();
        let src = self.services.find.clone();
        let view = cx.new(|cx| QuickOpenView::new(root, src, recent, cx));
        let sub = cx.subscribe_in(&view, window, |this, _, ev: &QuickEvent, window, cx| this.on_quick_open(ev, window, cx));
        self.open_dialog(ID, view, window, cx);
        self.attach_dialog_sub(sub);
    }

    fn on_quick_open(&mut self, ev: &crate::features::quickopen::QuickEvent, window: &mut Window, cx: &mut Context<Self>) {
        let crate::features::quickopen::QuickEvent::Open { root, rel, path, line, right } = ev;
        let (r, f, at) = (root.clone(), rel.clone(), jiff::Timestamp::now().as_millisecond() as f64);
        crate::vm::prefs_store::update(cx, |p| p.quick_recent = crate::vm::quick_open::remember(&p.quick_recent, &r, &f, at));
        if *right {
            self.show_page(Page::Workspace, window, cx);
            self.workspace.update(cx, |w, cx| w.open_file_right(root, path, *line, window, cx));
        } else {
            self.open_source(root, path, *line, window, cx);
        }
    }

    pub fn open_search_here(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(cwd) = self.workspace.read(cx).active_cwd(cx).or_else(|| dirs::home_dir().map(|h| h.to_string_lossy().into_owned())) else { return };
        let (src, root) = (self.services.find.clone(), cwd.clone());
        let task = cx.background_spawn(async move { src.is_repo(&root) });
        cx.spawn_in(window, async move |this, cx| {
            let repo = task.await;
            let _ = this.update_in(cx, |r, window, cx| {
                if repo {
                    r.show_search_tab(&cwd, window, cx);
                } else {
                    let text = crate::ui::i18n::t(cx, "files.search.noRepoToast").to_string();
                    r.note_toast(text, cx);
                }
            });
        })
        .detach();
    }

    pub fn show_search_tab(&mut self, cwd: &str, window: &mut Window, cx: &mut Context<Self>) {
        use crate::features::files::registry;
        use crate::vm::explorer_tabs::ExplorerTab;
        registry::want_search(cwd, cx);
        self.show_page(Page::Workspace, window, cx);
        self.workspace.update(cx, |w, cx| w.open_tool(crate::features::workspace::layout::ToolTab::Files { root: cwd.to_owned() }, window, cx));
        if let Some(view) = registry::for_root(cwd, cx)
            && registry::take_wanted(cwd, cx)
        {
            view.update(cx, |f, cx| f.set_tab(ExplorerTab::Search, cx));
            let h = view.read(cx).search_focus_handle(cx);
            window.focus(&h, cx);
        }
    }
}
