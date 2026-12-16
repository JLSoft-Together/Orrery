use super::root::Root;
use crate::features::launch::agent_choice::{Resolve, choices_from, resolve};
use crate::features::launch::switcher::entries_from;
use crate::features::launch::{AgentChoiceEvent, AgentChoiceView, LayoutsDialogView, LayoutsEvent, ProjectSwitcherView, RestoreChoice, RestoreEvent, RestorePickerView, SwitcherEvent};
use crate::vm::machines::LOCAL_ID;
use crate::vm::prefs_store;
use core_vm::workspace::store::LastProject;
use gpui::{AppContext, Context, Entity, Window};
use std::collections::BTreeSet;

pub const SWITCHER_ID: &str = "switcher";
pub const LAYOUTS_ID: &str = "layouts";
pub const AGENT_CHOICE_ID: &str = "agent-choice";
pub const RESTORE_ID: &str = "restore";

pub fn single_line(text: &str) -> String {
    text.lines().map(str::trim).filter(|l| !l.is_empty()).collect::<Vec<_>>().join(" ")
}

impl Root {
    pub fn open_project_switcher(&mut self, back: bool, window: &mut Window, cx: &mut Context<Self>) {
        if self.dialog_id() == Some(SWITCHER_ID)
            && let Some(view) = self.dialog().and_then(|v| v.clone().downcast::<ProjectSwitcherView>().ok())
        {
            view.update(cx, |v, cx| v.step(back, cx));
            return;
        }
        let entries = entries_from(&self.vm.read(cx).tree, &self.workspace.read(cx).open_sessions());
        let view = cx.new(|cx| ProjectSwitcherView::new(entries, cx));
        let sub = cx.subscribe_in(&view, window, |this, _, ev: &SwitcherEvent, window, cx| {
            let SwitcherEvent::Open { machine, path, new_tab } = ev;
            this.close_overlay(window, cx);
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
        let text = single_line(&text);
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
