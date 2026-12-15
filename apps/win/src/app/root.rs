use super::commands::{Command, catalog};
use super::keymap::{CloseTab, CycleTheme, NewShell, Quit, ROOT_CONTEXT, SplitRight, TogglePalette, ToggleView};
use crate::features::palette::{PaletteEvent, PaletteView};
use crate::features::rail::{RailEvent, RailView};
use crate::features::statusbar::statusbar;
use crate::features::workspace::{WorkspaceEvent, WorkspaceView};
use crate::ui::i18n::{set_locale, t_args};
use crate::ui::kit;
use crate::ui::theme::{ThemeId, set_theme, theme};
use crate::ui::tokens::Space;
use crate::vm::model::VmModel;
use crate::vm::tree::project_name;
use gpui::{App, Context, Entity, Focusable, IntoElement, Render, Subscription, Window, div, prelude::*};

pub struct Root {
    vm: Entity<VmModel>,
    rail: Entity<RailView>,
    workspace: Entity<WorkspaceView>,
    palette: Option<(Entity<PaletteView>, Vec<Command>, Subscription)>,
    title: String,
    _subs: Vec<Subscription>,
}

impl Root {
    pub fn new(vm: Entity<VmModel>, window: &mut Window, cx: &mut Context<Self>) -> Root {
        let rail = cx.new(|cx| RailView::new(vm.clone(), cx));
        let workspace = cx.new(|cx| WorkspaceView::new(vm.clone(), cx));
        let subs = vec![
            cx.subscribe_in(&rail, window, |this, _, ev: &RailEvent, window, cx| match ev {
                RailEvent::OpenSession(id) => this.workspace.update(cx, |w, cx| w.open_session(id, window, cx)),
                RailEvent::OpenPalette => this.open_palette(window, cx),
            }),
            cx.subscribe_in(&workspace, window, |this, _, ev: &WorkspaceEvent, _, cx| match ev {
                WorkspaceEvent::Focused(id) => this.rail.update(cx, |r, cx| r.select(id.clone(), cx)),
            }),
            cx.observe(&vm, |_, _, cx| cx.notify()),
        ];
        let h = workspace.focus_handle(cx);
        window.focus(&h, cx);
        Root { vm, rail, workspace, palette: None, title: String::new(), _subs: subs }
    }

    pub fn workspace(&self) -> &Entity<WorkspaceView> {
        &self.workspace
    }

    pub fn palette(&self) -> Option<&Entity<PaletteView>> {
        self.palette.as_ref().map(|(p, _, _)| p)
    }

    pub fn open_palette(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.palette.is_some() {
            self.close_palette(window, cx);
            return;
        }
        let tree = self.vm.read(cx).tree.clone();
        let (cmds, items): (Vec<Command>, Vec<_>) = catalog(&tree, cx).into_iter().unzip();
        let view = cx.new(|cx| PaletteView::new(items, cx));
        let sub = cx.subscribe_in(&view, window, |this, _, ev: &PaletteEvent, window, cx| {
            let cmd = match ev {
                PaletteEvent::Pick(ix) => this.palette.as_ref().and_then(|(_, c, _)| c.get(*ix).cloned()),
                PaletteEvent::Dismiss => None,
            };
            this.close_palette(window, cx);
            if let Some(cmd) = cmd {
                this.run(cmd, window, cx);
            }
        });
        let h = view.focus_handle(cx);
        window.focus(&h, cx);
        self.palette = Some((view, cmds, sub));
        cx.notify();
    }

    fn close_palette(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.palette = None;
        self.workspace.update(cx, |w, cx| w.focus_active(window, cx));
        cx.notify();
    }

    pub fn run(&mut self, cmd: Command, window: &mut Window, cx: &mut Context<Self>) {
        match cmd {
            Command::NewShell => self.workspace.update(cx, |w, cx| w.new_shell(window, cx)),
            Command::SplitRight => self.workspace.update(cx, |w, cx| w.split_right(window, cx)),
            Command::ToggleView => self.workspace.update(cx, |w, cx| w.toggle_view(window, cx)),
            Command::CloseTab => self.workspace.update(cx, |w, cx| w.close_active(window, cx)),
            Command::Theme(id) => set_theme(id, cx),
            Command::Locale(l) => set_locale(l, cx),
            Command::OpenSession(id) => self.workspace.update(cx, |w, cx| w.open_session(&id, window, cx)),
        }
    }

    fn update_title(&mut self, window: &mut Window, cx: &App) {
        let ws = self.workspace.read(cx);
        let vm = self.vm.read(cx);
        let place = ws.active_session().and_then(|id| vm.state.terminal(&id).cloned()).map(|t| {
            let p = t.cwd.as_deref().map(project_name).unwrap_or_default();
            match t.git_branch {
                Some(b) => format!("{p} / {b}"),
                None => p,
            }
        });
        let title = match place {
            Some(p) => t_args(cx, "window.title", &[("where", p)]).to_string(),
            None => "Orrery".to_owned(),
        };
        if title != self.title {
            window.set_window_title(&title);
            self.title = title;
        }
    }
}

impl Render for Root {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.update_title(window, cx);
        let theme_id = theme(cx).id;
        let shells = self.workspace.read(cx).shell_count();
        let sbar = statusbar(self.vm.read(cx), shells, theme_id, cx.listener(|_, _, _, cx| cycle_theme(cx)), cx);
        let mut root = kit::canvas_fill(cx)
            .id("root")
            .key_context(ROOT_CONTEXT)
            .relative()
            .flex()
            .flex_col()
            .on_action(cx.listener(|this, _: &TogglePalette, window, cx| this.open_palette(window, cx)))
            .on_action(cx.listener(|this, _: &ToggleView, window, cx| this.run(Command::ToggleView, window, cx)))
            .on_action(cx.listener(|this, _: &NewShell, window, cx| this.run(Command::NewShell, window, cx)))
            .on_action(cx.listener(|this, _: &SplitRight, window, cx| this.run(Command::SplitRight, window, cx)))
            .on_action(cx.listener(|this, _: &CloseTab, window, cx| this.run(Command::CloseTab, window, cx)))
            .on_action(cx.listener(|_, _: &CycleTheme, _, cx| cycle_theme(cx)))
            .on_action(cx.listener(|_, _: &Quit, _, cx| cx.quit()))
            .child(div().flex_1().min_h_0().flex().child(self.rail.clone()).child(self.workspace.clone()))
            .child(sbar);
        if let Some((p, _, _)) = &self.palette {
            root = root.child(
                kit::scrim(cx)
                    .flex()
                    .justify_center()
                    .pt(Space::X4L * 4.0)
                    .child(p.clone())
                    .on_mouse_down(gpui::MouseButton::Left, cx.listener(|this, _, window, cx| this.close_palette(window, cx))),
            );
        }
        root
    }
}

pub fn next_theme(id: ThemeId) -> ThemeId {
    let all = ThemeId::ALL;
    let i = all.iter().position(|t| *t == id).unwrap_or(0);
    all[(i + 1) % all.len()]
}

fn cycle_theme(cx: &mut App) {
    let next = next_theme(theme(cx).id);
    set_theme(next, cx);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn theme_cycle_wraps() {
        assert_eq!(next_theme(ThemeId::OrreryLight), ThemeId::OrreryDark);
        assert_eq!(next_theme(ThemeId::Galaxy), ThemeId::OrreryLight);
    }
}
