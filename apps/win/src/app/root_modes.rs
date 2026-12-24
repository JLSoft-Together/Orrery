use super::commands::Command;
use super::root::{Overlay, Page, Root};
use crate::ui::i18n::{t, t_args};
use crate::ui::kit::{FieldSize, InputEvent, TextInput};
use crate::vm::layouts::{clean_name, upsert};
use crate::vm::machines::{LOCAL_ID, SessionRef};
use crate::vm::prefs_store;
use crate::vm::state::MonitorState;
use gpui::{AppContext, Context, Focusable, Window};
use std::time::Duration;

pub const START_WAIT_STEPS: usize = 20;
pub const START_WAIT_STEP: Duration = Duration::from_millis(250);

pub fn toggle_start(current: Option<String>, name: &str) -> Option<String> {
    if current.as_deref() == Some(name) { None } else { Some(name.to_owned()) }
}

impl Root {
    pub fn toggle_share(&mut self, cx: &mut Context<Self>) {
        let on = crate::vm::share::toggle(cx);
        let vm = self.vm.clone();
        if let Some(o) = self.os.as_mut() {
            o.sync_waiting(vm.read(cx), cx);
        }
        self.note_toast(t(cx, if on { "share.toast.on" } else { "share.toast.off" }).to_string(), cx);
        self.workspace.update(cx, |_, cx| cx.notify());
        cx.notify();
    }

    pub(super) fn run_r6(&mut self, cmd: Command, window: &mut Window, cx: &mut Context<Self>) {
        match cmd {
            Command::ReopenClosed => {
                self.show_page(Page::Workspace, window, cx);
                self.workspace.update(cx, |w, cx| w.reopen_closed(window, cx));
            }
            Command::Overview => {
                self.show_page(Page::Workspace, window, cx);
                self.workspace.update(cx, |w, cx| w.open_overview(true, window, cx));
            }
            Command::FocusMode => {
                self.show_page(Page::Workspace, window, cx);
                self.workspace.update(cx, |w, cx| w.toggle_focus_mode(window, cx));
                cx.notify();
            }
            Command::Compact => self.set_compact(!self.compact, window, cx),
            Command::RailMode => self.rail.update(cx, |r, cx| r.cycle_mode(cx)),
            Command::SideRight => self.toggle_side_right(window, cx),
            Command::SaveLayout => self.open_save_layout(window, cx),
            Command::OpenLayout(name) => self.open_layout(&name, window, cx),
            Command::DeleteLayout(name) => {
                self.overlay = Some(Overlay::DeleteLayout(name));
                cx.notify();
            }
            Command::OpenProject { machine, path } => self.open_project(&machine, &path, window, cx),
            Command::StartLayout(name) => prefs_store::update(cx, |p| p.start_layout = toggle_start(p.start_layout.take(), &name)),
            Command::Tool(t) => self.run_tool(t, window, cx),
            Command::ShareMode => self.toggle_share(cx),
            _ => {}
        }
    }

    pub fn restore_start_layout(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(saved) = prefs_store::try_get(cx).and_then(|p| p.start_layout.as_ref().and_then(|n| p.layouts.iter().find(|l| &l.name == n)).cloned()) else { return };
        cx.spawn_in(window, async move |this, cx| {
            for _ in 0..START_WAIT_STEPS {
                let ready = this.update(cx, |r, cx| r.vm.read(cx).received).unwrap_or(true);
                if ready {
                    break;
                }
                cx.background_executor().timer(START_WAIT_STEP).await;
            }
            let _ = this.update_in(cx, |r, window, cx| {
                let ws = r.workspace.clone();
                ws.update(cx, |w, cx| {
                    if w.layout().is_empty() {
                        w.restore_layout(&saved, window, cx);
                    }
                });
            });
        })
        .detach();
    }

    pub fn compact(&self) -> bool {
        self.compact
    }

    pub fn set_compact(&mut self, on: bool, window: &mut Window, cx: &mut Context<Self>) {
        self.compact = on;
        if on {
            self.show_page(Page::Orbit, window, cx);
        } else if self.page == Page::Orbit && !self.orbit_enabled() {
            self.show_page(Page::Workspace, window, cx);
        }
        if let Some(o) = self.orbit().cloned() {
            o.update(cx, |o, cx| o.set_compact(on, cx));
        }
        cx.notify();
    }

    pub fn away_summary(&self) -> Option<&crate::vm::away::AwaySummary> {
        self.away_summary.as_ref()
    }

    fn with_states<R>(&self, cx: &Context<Self>, f: impl FnOnce(&[&MonitorState]) -> R) -> R {
        let vm = self.vm.read(cx);
        let states: Vec<&MonitorState> = std::iter::once(&vm.state).chain(vm.peers.iter().map(|p| &p.state)).collect();
        f(&states)
    }

    pub fn away_left_at(&mut self, now: jiff::Timestamp, cx: &mut Context<Self>) {
        let mut tracker = std::mem::take(&mut self.away);
        self.with_states(cx, |s| tracker.leave(s, now));
        self.away = tracker;
    }

    pub fn away_back_at(&mut self, now: jiff::Timestamp, cx: &mut Context<Self>) {
        let mut tracker = std::mem::take(&mut self.away);
        let sum = self.with_states(cx, |s| tracker.back(s, now));
        self.away = tracker;
        if sum.is_some() {
            self.away_summary = sum;
            cx.notify();
        }
    }

    pub fn dismiss_away(&mut self, cx: &mut Context<Self>) {
        self.away_summary = None;
        cx.notify();
    }

    pub fn open_save_layout(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let n = prefs_store::try_get(cx).map_or(0, |p| p.layouts.len()) + 1;
        let input = cx.new(|cx| TextInput::new(t(cx, "layout.nameHint"), None, cx).framed(FieldSize::Lg));
        let default = t_args(cx, "layout.defaultName", &[("n", n.to_string())]).to_string();
        input.update(cx, |i, cx| i.set_text(&default, cx));
        let sub = cx.subscribe_in(&input, window, |_, _, _: &InputEvent, _, _| {});
        let h = input.focus_handle(cx);
        window.focus(&h, cx);
        self.overlay = Some(Overlay::SaveLayout(input, sub));
        cx.notify();
    }

    pub fn save_layout_named(&mut self, raw: &str, window: &mut Window, cx: &mut Context<Self>) -> bool {
        let Some(name) = clean_name(raw) else { return false };
        let saved = self.workspace.read(cx).save_layout(&name);
        if saved.tab_count() == 0 {
            return false;
        }
        prefs_store::update(cx, |p| upsert(&mut p.layouts, saved));
        self.close_overlay(window, cx);
        true
    }

    pub fn commit_save_layout(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(Overlay::SaveLayout(input, _)) = &self.overlay else { return };
        let text = input.read(cx).text().to_owned();
        self.save_layout_named(&text, window, cx);
    }

    pub fn open_layout(&mut self, name: &str, window: &mut Window, cx: &mut Context<Self>) {
        let Some(saved) = prefs_store::try_get(cx).and_then(|p| p.layouts.iter().find(|l| l.name == name).cloned()) else { return };
        self.show_page(Page::Workspace, window, cx);
        self.workspace.update(cx, |w, cx| w.restore_layout(&saved, window, cx));
    }

    pub fn confirm_delete_layout(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(Overlay::DeleteLayout(name)) = self.overlay.take() else { return };
        prefs_store::update(cx, |p| {
            p.layouts.retain(|l| l.name != name);
            if p.start_layout.as_deref() == Some(name.as_str()) {
                p.start_layout = None;
            }
        });
        self.close_overlay(window, cx);
    }

    pub fn open_project(&mut self, machine: &str, path: &str, window: &mut Window, cx: &mut Context<Self>) {
        let first = {
            let tree = self.vm.read(cx).tree.clone();
            let project = tree.machines.iter().filter(|m| m.info.id == machine).flat_map(|m| &m.projects).find(|p| p.path == path).cloned();
            project.and_then(|p| {
                let mut all: Vec<_> = p.worktrees.into_iter().flat_map(|w| w.sessions).collect();
                all.sort_by_key(|s| (crate::vm::orbit::rank(s.status), s.id.clone()));
                all.into_iter().next().map(|s| s.id)
            })
        };
        let local = machine == LOCAL_ID;
        if !local && !first.as_ref().is_some_and(|id| self.peer_openable(&SessionRef::new(machine, id), cx)) {
            self.note_toast(t(cx, "card.remoteUnavailable").to_string(), cx);
            return;
        }
        if first.is_none() && !(local && !path.is_empty()) {
            return;
        }
        self.touch_project(machine, path, cx);
        self.show_page(Page::Workspace, window, cx);
        if local && self.workspace.update(cx, |w, cx| w.focus_project(path, window, cx)) {
            return;
        }
        match first {
            Some(id) => self.open_session(&id, window, cx),
            None => self.workspace.update(cx, |w, cx| w.new_shell_in(path, window, cx)),
        }
    }
}
