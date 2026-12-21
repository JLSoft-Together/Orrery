use super::root::Root;
use crate::features::launch::agent_choice::{Resolve, choices_from, resolve};
use crate::features::launch::extras::Extras;
use crate::features::launch::{QuickAction, resume};
use crate::features::workspace::layout::ToolTab;
use crate::features::launch::switcher::{Switcher, current_project, entries_from, entries_ordered};
use crate::vm::launch::LaunchRequest;
use crate::vm::launch_prefs::{self, mru_key};
use crate::features::launch::{AgentChoiceEvent, AgentChoiceView, LayoutsDialogView, LayoutsEvent, ProjectSwitcherView, RestoreChoice, RestoreEvent, RestorePickerView, SwitcherEvent};
use crate::vm::machines::LOCAL_ID;
use crate::vm::prefs_store;
use core_vm::workspace::store::LastProject;
use gpui::{AppContext, Context, Entity, Window};
use std::collections::BTreeSet;

pub const PREFILL_TRIES: usize = 32;
pub const PREFILL_STEP: std::time::Duration = std::time::Duration::from_millis(250);
pub const SWITCHER_ID: &str = "switcher";
pub const LAYOUTS_ID: &str = "layouts";
pub const AGENT_CHOICE_ID: &str = "agent-choice";
pub const RESTORE_ID: &str = "restore";

pub fn pick_of(list: &serde_json::Value, provider: &str) -> Option<String> {
    list.get(provider)?.get("pick")?.as_str().map(str::to_owned)
}

pub fn pick_failed(reply: &crate::vm::channels::Reply) -> bool {
    match reply {
        Err(_) => true,
        Ok(v) => v.get("ok") == Some(&serde_json::Value::Bool(false)),
    }
}

pub const FILL_MAX: usize = 20_000;

pub fn fill_text(text: &str) -> String {
    let s: String = text.replace("\r\n", "\n").replace('\r', "\n").chars().filter(|c| *c == '\n' || *c == '\t' || !c.is_control()).take(FILL_MAX).collect();
    s.trim_matches('\n').to_owned()
}

impl Root {
    pub fn touch_project(&mut self, machine: &str, path: &str, cx: &mut Context<Self>) {
        let now = jiff::Timestamp::now().as_millisecond();
        let (m, p) = (machine.to_owned(), path.to_owned());
        prefs_store::update(cx, |prefs| prefs.project_mru = launch_prefs::touch(&prefs.project_mru, &m, &p, now));
    }

    pub(super) fn launch_extras(&self, cx: &Context<Self>) -> Extras {
        let prefs = prefs_store::try_get(cx).cloned().unwrap_or_default();
        let vm = self.vm.read(cx);
        let (resumes, live_sessions) = resume::collect(&vm.state, &self.workspace.read(cx).open_sessions());
        let repos = vm.worktrees.table.mains().iter().map(|m| core_vm::entities::dir_key(m)).collect();
        Extras { templates: prefs.launch_templates, defaults: prefs.project_defaults, mru: prefs.project_mru, full_at: self.full_at, now: jiff::Timestamp::now().as_second(), resumes, live_sessions, repos, ..Default::default() }
    }

    pub(super) fn launch_quick(&mut self, action: QuickAction, window: &mut Window, cx: &mut Context<Self>) {
        let tool = match action {
            QuickAction::Files { root } => root.or_else(|| dirs::home_dir().map(|h| h.to_string_lossy().into_owned())).map(|root| ToolTab::Files { root }),
            QuickAction::Changes { repo } => Some(ToolTab::Changes { repo }),
            QuickAction::Log { repo } => Some(ToolTab::Log { repo }),
        };
        let Some(tool) = tool else { return };
        self.show_page(super::root::Page::Workspace, window, cx);
        self.workspace.update(cx, |w, cx| w.open_tool(tool, window, cx));
    }

    pub(super) fn launch_with_account(&mut self, req: LaunchRequest, window: &mut Window, cx: &mut Context<Self>) {
        let Some(account) = req.account.clone() else {
            self.start_launch(&req, window, cx);
            return;
        };
        let hub = crate::vm::channels::hub(cx);
        let provider = req.agent.id();
        let task = cx.background_spawn(async move {
            let fresh = hub.call("ccm:accounts-list", &[]).ok().and_then(|v| pick_of(&v, provider));
            if fresh.as_deref() == Some(account.as_str()) {
                return true;
            }
            !pick_failed(&hub.call("ccm:accounts-pick", &[serde_json::json!(provider), serde_json::json!(account)]))
        });
        cx.spawn_in(window, async move |this, cx| {
            let ok = task.await;
            let _ = this.update_in(cx, |this, window, cx| {
                if ok {
                    this.start_launch(&req, window, cx);
                } else {
                    this.note_toast(crate::ui::i18n::t(cx, "launch.accountFailed").to_string(), cx);
                }
            });
        })
        .detach();
    }

    fn start_launch(&mut self, req: &LaunchRequest, window: &mut Window, cx: &mut Context<Self>) {
        let (agent, model) = (req.agent, req.model.clone());
        prefs_store::update(cx, |p| {
            p.last_agent = Some(agent);
            if let Some(m) = &model {
                p.set_model(agent, m);
            }
        });
        if let Some(cwd) = req.project.as_deref().or(req.cwd.as_deref()) {
            self.touch_project(&req.machine, cwd, cx);
        }
        self.show_page(super::root::Page::Workspace, window, cx);
        self.workspace.update(cx, |w, cx| w.launch(req, window, cx));
        if let Some(term) = self.workspace.read(cx).active_terminal() {
            self.track_account(term.downgrade().into(), req, cx);
        }
        let Some(text) = req.prefill.clone() else { return };
        match self.workspace.read(cx).active_terminal() {
            Some(term) => self.prefill_when_ready(term, text, cx),
            None => self.note_toast(crate::ui::i18n::t(cx, "tpl.prefillLost").to_string(), cx),
        }
    }

    fn track_account(&mut self, pane: gpui::AnyWeakEntity, req: &LaunchRequest, cx: &mut Context<Self>) {
        let provider = req.agent.id();
        if !crate::vm::setup_accounts::providers().contains(&provider) {
            return;
        }
        if let Some(a) = req.account.clone() {
            crate::vm::setup_accounts::record_in_use(cx, pane, provider, &a);
            return;
        }
        let hub = crate::vm::channels::hub(cx);
        let task = cx.background_spawn(async move { hub.call(crate::vm::setup_accounts::LIST, &[]).ok().and_then(|v| pick_of(&v, provider)) });
        cx.spawn(async move |_, cx| {
            if let Some(a) = task.await {
                cx.update(|cx| crate::vm::setup_accounts::record_in_use(cx, pane, provider, &a));
            }
        })
        .detach();
    }

    fn prefill_when_ready(&mut self, term: Entity<crate::term::TerminalView>, text: String, cx: &mut Context<Self>) {
        cx.spawn(async move |this, cx| {
            for _ in 0..PREFILL_TRIES {
                if term.read_with(cx, |t, _| t.bracketed_paste()) {
                    term.update(cx, |t, cx| t.paste_text(&text, cx));
                    return;
                }
                cx.background_executor().timer(PREFILL_STEP).await;
            }
            let _ = this.update(cx, |this, cx| this.note_toast(crate::ui::i18n::t(cx, "tpl.prefillLost").to_string(), cx));
        })
        .detach();
    }

    pub fn open_project_switcher(&mut self, back: bool, window: &mut Window, cx: &mut Context<Self>) {
        if self.dialog_id() == Some(SWITCHER_ID)
            && let Some(view) = self.dialog().and_then(|v| v.clone().downcast::<ProjectSwitcherView>().ok())
        {
            view.update(cx, |v, cx| v.step(back, cx));
            return;
        }
        let open = self.workspace.read(cx).open_sessions();
        let plain = entries_from(&self.vm.read(cx).tree, &open);
        let current = self.workspace.read(cx).active_cwd(cx).and_then(|cwd| current_project(&plain, LOCAL_ID, &cwd));
        let mru = prefs_store::try_get(cx).map(|p| p.project_mru.clone()).unwrap_or_default();
        let entries = entries_ordered(&self.vm.read(cx).tree, &open, &mru, current.as_ref().map(|(m, p)| (m.as_str(), p.as_str())));
        let first_is_current = current.as_ref().is_some_and(|(m, p)| entries.first().is_some_and(|e| mru_key(&e.machine, &e.path) == mru_key(m, p)));
        let view = cx.new(|cx| ProjectSwitcherView::with_model(Switcher::after_current(entries, first_is_current), cx));
        let sub = cx.subscribe_in(&view, window, |this, _, ev: &SwitcherEvent, window, cx| {
            let SwitcherEvent::Open { machine, path, new_tab } = ev;
            this.close_overlay(window, cx);
            this.touch_project(machine, path, cx);
            if *new_tab && machine == LOCAL_ID {
                this.workspace.update(cx, |w, cx| w.new_shell_in(path, window, cx));
            } else {
                this.open_project(machine, path, window, cx);
            }
        });
        self.open_dialog(SWITCHER_ID, view, window, cx);
        self.attach_dialog_sub(sub);
        if back && let Some(v) = self.dialog().and_then(|v| v.clone().downcast::<ProjectSwitcherView>().ok()) {
            v.update(cx, |v, cx| v.step(true, cx));
        }
    }

    pub fn open_layouts_dialog(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let (layouts, start) = prefs_store::try_get(cx).map(|p| (p.layouts.clone(), p.start_layout.clone())).unwrap_or_default();
        let view = cx.new(|cx| LayoutsDialogView::new(layouts, start, cx));
        let sub = cx.subscribe_in(&view, window, |this, _, ev: &LayoutsEvent, window, cx| match ev {
            LayoutsEvent::Open(name) => {
                this.close_overlay(window, cx);
                this.open_layout(name, window, cx);
            }
            LayoutsEvent::Changed { layouts, start } => {
                let (layouts, start) = (layouts.clone(), start.clone());
                prefs_store::update(cx, |p| {
                    p.layouts = layouts;
                    p.start_layout = start;
                });
            }
        });
        self.open_dialog(LAYOUTS_ID, view, window, cx);
        self.attach_dialog_sub(sub);
    }

    pub fn choose_agent(&mut self, text: String, window: &mut Window, cx: &mut Context<Self>) -> bool {
        let text = fill_text(&text);
        if text.is_empty() {
            return false;
        }
        let ws = self.workspace.read(cx);
        let list = choices_from(&self.vm.read(cx).tree, &ws.open_sessions());
        match resolve(list.clone(), ws.active_session().as_deref()) {
            Resolve::NoAgent => false,
            Resolve::One(id) => {
                self.fill_session(&id, text, cx);
                true
            }
            Resolve::Ask(list) => {
                let view = cx.new(|cx| AgentChoiceView::new(list, cx));
                let sub = cx.subscribe_in(&view, window, move |this, _, ev: &AgentChoiceEvent, window, cx| {
                    let AgentChoiceEvent::Pick(id) = ev;
                    this.close_overlay(window, cx);
                    this.fill_session(id, text.clone(), cx);
                });
                self.open_dialog(AGENT_CHOICE_ID, view, window, cx);
                self.attach_dialog_sub(sub);
                true
            }
        }
    }

    pub fn open_restore_picker(
        &mut self,
        projects: Vec<LastProject>,
        unclean: bool,
        gone_dirs: &BTreeSet<String>,
        on_choose: impl Fn(&mut Root, RestoreChoice, &mut Window, &mut Context<Root>) + 'static,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Entity<RestorePickerView> {
        let view = cx.new(|cx| RestorePickerView::new(projects, unclean, gone_dirs, cx));
        let sub = cx.subscribe_in(&view, window, move |this, _, ev: &RestoreEvent, window, cx| {
            let RestoreEvent::Choose(c) = ev;
            on_choose(this, c.clone(), window, cx);
        });
        self.open_dialog(RESTORE_ID, view.clone(), window, cx);
        self.attach_dialog_sub(sub);
        view
    }
}
