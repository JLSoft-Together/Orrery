use super::root::{Page, Root};
use crate::features::launch::RestoreChoice;
use crate::vm::channels;
use crate::vm::layouts::{SavedLayout, SavedTab};
use crate::vm::prefs_store;
use core_vm::workspace::restore::{RESTORE_MODE_KEY, RestoreMode, RunInfo, gone_dirs, show_picker, startup_plan};
use core_vm::workspace::store::LastProject;
use gpui::{Context, Window};
use std::collections::{BTreeMap, BTreeSet};

pub const LAST_NAME: &str = "last";

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RestoreDecision {
    Nothing,
    Auto,
    Picker { unclean: bool },
}

pub fn decide(run: RunInfo, mode: RestoreMode, has_last: bool, no_panes: bool) -> RestoreDecision {
    let Some(plan) = startup_plan(run, mode, has_last, no_panes) else { return RestoreDecision::Nothing };
    if plan.auto_restore {
        RestoreDecision::Auto
    } else if no_panes && show_picker(mode, has_last) {
        RestoreDecision::Picker { unclean: plan.unclean_flag }
    } else {
        RestoreDecision::Nothing
    }
}

fn tab_cwd(tab: &SavedTab, session_cwd: &BTreeMap<String, String>) -> Option<String> {
    match tab {
        SavedTab::Session { id } => session_cwd.get(id).cloned(),
        SavedTab::Shell { cwd, .. } => cwd.clone(),
        SavedTab::Changes { repo } => Some(repo.clone()),
        SavedTab::Files { root } => Some(root.clone()),
        SavedTab::Log { repo } => Some(repo.clone()),
        SavedTab::Unknown => None,
    }
}

pub fn last_projects(saved: &SavedLayout, session_cwd: &BTreeMap<String, String>) -> Vec<LastProject> {
    let mut out: Vec<LastProject> = Vec::new();
    for tab in saved.groups.iter().flat_map(|g| &g.tabs) {
        let cwd = tab_cwd(tab, session_cwd);
        let key = cwd.clone().unwrap_or_default();
        let at = match out.iter().position(|p| p.key == key) {
            Some(i) => i,
            None => {
                out.push(LastProject { key, cwd, sessions: 0 });
                out.len() - 1
            }
        };
        if matches!(tab, SavedTab::Session { .. } | SavedTab::Shell { .. }) {
            out[at].sessions += 1;
        }
    }
    out
}

pub fn layout_for(saved: &SavedLayout, choice: &RestoreChoice) -> SavedLayout {
    let mut out = saved.clone();
    for g in &mut out.groups {
        let active_tab = g.tabs.get(g.active).cloned();
        g.tabs.retain(|tab| match tab {
            SavedTab::Shell { cwd, .. } => match choice {
                RestoreChoice::LayoutOnly => false,
                RestoreChoice::Run(keys) => keys.is_empty() || keys.contains(cwd.as_deref().unwrap_or_default()),
            },
            _ => true,
        });
        g.active = active_tab.and_then(|a| g.tabs.iter().position(|t| *t == a)).unwrap_or(0);
    }
    out.sanitized()
}

impl Root {
    pub fn save_last_layout(&mut self, cx: &mut Context<Self>) {
        let saved = self.workspace.read(cx).save_layout(LAST_NAME);
        if saved.tab_count() == 0 {
            return;
        }
        prefs_store::update(cx, |p| {
            if p.last_layout.as_ref() != Some(&saved) {
                p.last_layout = Some(saved);
            }
        });
    }

    fn session_cwds(&self, saved: &SavedLayout, cx: &Context<Self>) -> BTreeMap<String, String> {
        let vm = self.vm.read(cx);
        saved
            .groups
            .iter()
            .flat_map(|g| &g.tabs)
            .filter_map(|t| match t {
                SavedTab::Session { id } => vm.state_of(id).and_then(|(_, s)| s.terminal(id)).and_then(|t| t.cwd.clone()).map(|c| (id.clone(), c)),
                _ => None,
            })
            .collect()
    }

    pub fn offer_restore(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(p) = prefs_store::try_get(cx) else { return };
        if p.start_layout.is_some() {
            return;
        }
        let Some(last) = p.last_layout.clone().filter(|l| l.tab_count() > 0) else { return };
        let mode = RestoreMode::read(p.ccm.get(RESTORE_MODE_KEY).map(String::as_str));
        if mode == RestoreMode::Off {
            return;
        }
        let cwds = self.session_cwds(&last, cx);
        let projects = last_projects(&last, &cwds);
        let dirs: Vec<String> = projects.iter().filter_map(|p| p.cwd.clone()).collect();
        let hub = channels::hub(cx);
        cx.spawn_in(window, async move |this, cx| {
            let work = cx.background_executor().spawn(async move {
                let reply = hub.call("ccm:run-state", &[]).ok()?;
                let run = RunInfo { first: reply.get("first").and_then(|v| v.as_bool()).unwrap_or(false), unclean: reply.get("unclean").and_then(|v| v.as_bool()).unwrap_or(false) };
                let exists: Vec<Option<bool>> = dirs.iter().map(|d| Some(std::path::Path::new(d).exists())).collect();
                Some((run, gone_dirs(&dirs, Some(&exists))))
            });
            let Some((run, gone)) = work.await else { return };
            let _ = this.update_in(cx, |r, window, cx| r.apply_restore(run, mode, last, projects, gone, window, cx));
        })
        .detach();
    }

    #[allow(clippy::too_many_arguments)]
    pub fn apply_restore(&mut self, run: RunInfo, mode: RestoreMode, last: SavedLayout, projects: Vec<LastProject>, gone: BTreeSet<String>, window: &mut Window, cx: &mut Context<Self>) {
        let no_panes = self.workspace.read(cx).layout().is_empty();
        match decide(run, mode, true, no_panes) {
            RestoreDecision::Nothing => {}
            RestoreDecision::Auto => {
                self.show_page(Page::Workspace, window, cx);
                self.workspace.update(cx, |w, cx| w.restore_layout(&layout_for(&last, &RestoreChoice::Run(BTreeSet::new())), window, cx));
            }
            RestoreDecision::Picker { unclean } => {
                self.open_restore_picker(
                    projects,
                    unclean,
                    &gone,
                    move |root, choice, window, cx| {
                        root.show_page(Page::Workspace, window, cx);
                        let l = layout_for(&last, &choice);
                        root.workspace.update(cx, |w, cx| w.restore_layout(&l, window, cx));
                    },
                    window,
                    cx,
                );
            }
        }
    }
}
