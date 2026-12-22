use super::model::{LaunchBlock, LaunchMachine, NewSession, WorktreeMode};
use super::view::NewSessionView;
use crate::ui::i18n::{os_name, t, t_args};
use crate::ui::icons::Icon;
use crate::ui::kit::{self, OptionSpec};
use crate::ui::tokens::Space;
use crate::vm::launch::{DEFAULT_MODEL, LaunchAgent};
use crate::vm::machines::MachineLink;
use gpui::{App, Context, IntoElement, SharedString, div, prelude::*};

fn compact(title: SharedString, selected: bool, disabled: bool) -> OptionSpec {
    OptionSpec { title, subtitle: None, selected, disabled, compact: true }
}

pub fn model_label(m: &str, cx: &App) -> SharedString {
    if m == DEFAULT_MODEL { t(cx, "launch.model.default") } else { SharedString::from(m.to_owned()) }
}

impl NewSessionView {
    fn subtitle(m: &LaunchMachine, cx: &App) -> SharedString {
        let n = m.session_count.to_string();
        if let Some(LaunchBlock::Offline) = NewSession::block_for(m) {
            return t(cx, "launch.sub.offline");
        }
        let key = match m.info.link {
            MachineLink::Local => "launch.sub.local",
            MachineLink::Lan => "launch.sub.lan",
            MachineLink::Relay => "launch.sub.relay",
        };
        t_args(cx, key, &[("count", n)])
    }

    fn machine_tag(m: &LaunchMachine, cx: &App) -> SharedString {
        match (NewSession::block_for(m), m.info.role) {
            (Some(LaunchBlock::Offline), _) => t(cx, "reach.offline"),
            (_, Some(r)) => t_args(cx, "inbox.role", &[("role", t(cx, r.key()).to_string())]),
            (_, None) => t(cx, "launch.local"),
        }
    }

    pub(super) fn machines(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let mut col = div().flex().flex_col().gap(Space::SM);
        for m in &self.model.machines {
            let title = if m.info.is_local() { t_args(cx, "pane.local", &[("os", os_name().into())]) } else { SharedString::from(crate::vm::share::name(cx, &m.info.name)) };
            let spec = OptionSpec { title, subtitle: Some(Self::subtitle(m, cx)), selected: m.info.id == self.model.machine_id, disabled: !m.selectable(), compact: false };
            let id = m.info.id.clone();
            let tag = kit::tag(Self::machine_tag(m, cx), cx).into_any_element();
            col = col.child(
                kit::option_card(SharedString::from(format!("launch-m-{id}")), spec, Some(Icon::Desktop), Some(tag), cx)
                    .on_click(cx.listener(move |this, _, _, cx| this.select_machine(&id, cx))),
            );
        }
        kit::field_group(t(cx, "launch.machine"), col, cx)
    }

    pub(super) fn projects(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let mut row = div().flex().flex_wrap().gap(Space::SM);
        for p in self.model.projects() {
            let spec = compact(SharedString::from(crate::vm::share::name(cx, &p.name)), self.model.project.as_deref() == Some(p.path.as_str()), false);
            let path = p.path.clone();
            row = row.child(kit::option_card(SharedString::from(format!("launch-p-{path}")), spec, Some(Icon::Folder), None, cx).on_click(cx.listener(move |this, _, _, cx| {
                this.pick_project(&path, cx);
            })));
        }
        if self.model.projects().is_empty() {
            row = row.child(kit::caption(t(cx, "launch.noProject"), cx));
        }
        kit::field_group(t(cx, "launch.project"), row, cx)
    }

    pub(super) fn worktree(&mut self, cx: &mut Context<Self>) -> impl IntoElement {
        let mut modes = div().flex().gap(Space::SM);
        for mode in WorktreeMode::ALL {
            let icon = match mode {
                WorktreeMode::New => Icon::Plus,
                WorktreeMode::Existing => Icon::Branch,
                WorktreeMode::Root => Icon::Folder,
            };
            let spec = compact(t(cx, mode.key()), self.model.mode == mode, false);
            modes = modes.child(
                kit::option_card(SharedString::from(format!("launch-wt-{}", mode.key())), spec, Some(icon), None, cx)
                    .flex_1()
                    .on_click(cx.listener(move |this, _, window, cx| this.set_mode(mode, window, cx))),
            );
        }
        let detail = match self.model.mode {
            WorktreeMode::New => {
                let input = self.branch_input(cx);
                let base = crate::vm::share::name(cx, &self.model.project_info().map(|p| p.name.clone()).unwrap_or_default());
                let target = self.model.new_worktree_path().map(|p| kit::caption(t_args(cx, "launch.wt.path", &[("path", crate::vm::share::name(cx, &p))]), cx).truncate());
                let field = kit::field_box(cx).child(div().flex_1().min_w_0().child(input)).child(kit::caption(t_args(cx, "launch.wt.from", &[("base", base)]), cx));
                Some(div().flex().flex_col().gap(Space::XS).child(field).children(target).into_any_element())
            }
            WorktreeMode::Existing => {
                let mut row = div().flex().flex_wrap().gap(Space::SM);
                for w in self.model.worktrees() {
                    let label = w.branch.clone().unwrap_or_else(|| crate::vm::tree::project_name(&w.path));
                    let spec = compact(SharedString::from(crate::vm::share::name(cx, &label)), self.model.existing.as_deref() == Some(w.path.as_str()), false);
                    let path = w.path.clone();
                    row = row.child(kit::option_card(SharedString::from(format!("launch-wte-{path}")), spec, Some(Icon::Branch), None, cx).on_click(cx.listener(
                        move |this, _, _, cx| {
                            this.model.select_existing(&path);
                            cx.notify();
                        },
                    )));
                }
                if self.model.worktrees().is_empty() {
                    row = row.child(kit::caption(t(cx, "launch.wt.none"), cx));
                }
                Some(row.into_any_element())
            }
            WorktreeMode::Root => None,
        };
        kit::field_group(t(cx, "launch.worktree"), div().flex().flex_col().gap(Space::SM).child(modes).when_some(detail, |d, x| d.child(x)), cx)
    }

    pub(super) fn agents(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let mut row = div().flex().gap(Space::SM);
        for a in LaunchAgent::ALL {
            let icon = match a {
                LaunchAgent::Claude => Icon::Claude,
                LaunchAgent::Codex => Icon::Codex,
                LaunchAgent::Shell => Icon::Terminal,
            };
            let spec = compact(t(cx, a.key()), self.model.agent == a, false);
            row = row.child(
                kit::option_card(SharedString::from(format!("launch-a-{}", a.key())), spec, Some(icon), None, cx)
                    .flex_1()
                    .on_click(cx.listener(move |this, _, _, cx| this.set_agent(a, cx))),
            );
        }
        kit::field_group(t(cx, "launch.agent"), row, cx).flex_1()
    }

    pub(super) fn models(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let mut row = div().flex().flex_wrap().items_center().gap(Space::SM);
        let list = self.model.agent.models();
        for m in list {
            let on = self.model.model.as_deref() == Some(*m);
            let id = (*m).to_owned();
            row = row.child(
                kit::filter_chip(SharedString::from(format!("launch-model-{m}")), None, model_label(m, cx), None, on, cx)
                    .on_click(cx.listener(move |this, _, _, cx| this.set_model(&id, cx))),
            );
        }
        if list.is_empty() {
            row = row.child(kit::caption(t(cx, "launch.model.none"), cx));
        } else {
            row = row.child(kit::kbd(if cfg!(target_os = "macos") { "Opt+M" } else { "Alt+M" }, cx));
        }
        kit::field_group(t(cx, "launch.model"), row, cx).flex_1()
    }
}
