use super::commands::{Command, PaletteKind, catalog};
use super::keymap::{CloseTab, CycleTheme, Inbox, Jump, NewSession, NewShell, Quit, ROOT_CONTEXT, SplitRight, TogglePalette, ToggleView};
use crate::features::inbox::{InboxEvent, InboxView};
use crate::features::launch::model::{NewSession as NewSessionModel, machines_from};
use crate::features::launch::{LaunchEvent, NewSessionView};
use crate::features::palette::{PaletteEvent, PaletteView};
use crate::features::rail::{RailEvent, RailView};
use crate::features::statusbar::statusbar;
use crate::features::workspace::{WorkspaceEvent, WorkspaceView};
use crate::ui::i18n::{set_locale, t, t_args};
use crate::ui::kit;
use crate::ui::theme::{ThemeId, set_theme, theme};
use crate::ui::tokens::Space;
use crate::vm::launch::{LaunchAgent, LaunchRequest};
use crate::vm::model::VmModel;
use crate::vm::pane_input::PaneInput;
use crate::vm::tree::project_name;
use gpui::{AnyElement, App, Context, Entity, Focusable, IntoElement, Render, Subscription, Window, div, prelude::*};
use std::sync::Arc;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Page {
    Workspace,
    Inbox,
}

pub enum Overlay {
    Palette(Entity<PaletteView>, PaletteKind, Vec<Command>, Subscription),
    Launch(Entity<NewSessionView>, Subscription),
}

pub struct Root {
    vm: Entity<VmModel>,
    rail: Entity<RailView>,
    workspace: Entity<WorkspaceView>,
    inbox: Option<(Entity<InboxView>, Subscription)>,
    input: Arc<dyn PaneInput>,
    page: Page,
    overlay: Option<Overlay>,
    last_agent: LaunchAgent,
    title: String,
    _subs: Vec<Subscription>,
}

impl Root {
    pub fn new(vm: Entity<VmModel>, input: Arc<dyn PaneInput>, window: &mut Window, cx: &mut Context<Self>) -> Root {
        let rail = cx.new(|cx| RailView::new(vm.clone(), cx));
        let workspace = cx.new(|cx| WorkspaceView::new(vm.clone(), cx));
        let subs = vec![
            cx.subscribe_in(&rail, window, |this, _, ev: &RailEvent, window, cx| match ev {
                RailEvent::OpenSession(id) => this.open_session(id, window, cx),
                RailEvent::OpenPalette => this.open_palette(PaletteKind::Commands, window, cx),
                RailEvent::OpenInbox => this.show_page(Page::Inbox, window, cx),
            }),
            cx.subscribe_in(&workspace, window, |this, _, ev: &WorkspaceEvent, _, cx| match ev {
                WorkspaceEvent::Focused(id) => this.rail.update(cx, |r, cx| r.select(id.clone(), cx)),
            }),
            cx.observe(&vm, |_, _, cx| cx.notify()),
        ];
        let h = workspace.focus_handle(cx);
        window.focus(&h, cx);
        Root { vm, rail, workspace, inbox: None, input, page: Page::Workspace, overlay: None, last_agent: LaunchAgent::Claude, title: String::new(), _subs: subs }
    }

    pub fn workspace(&self) -> &Entity<WorkspaceView> {
        &self.workspace
    }

    pub fn page(&self) -> Page {
        self.page
    }

    pub fn inbox(&self) -> Option<&Entity<InboxView>> {
        self.inbox.as_ref().map(|(i, _)| i)
    }

    pub fn palette(&self) -> Option<&Entity<PaletteView>> {
        match &self.overlay {
            Some(Overlay::Palette(p, ..)) => Some(p),
            _ => None,
        }
    }

    pub fn palette_kind(&self) -> Option<PaletteKind> {
        match &self.overlay {
            Some(Overlay::Palette(_, k, ..)) => Some(*k),
            _ => None,
        }
    }

    pub fn launcher(&self) -> Option<&Entity<NewSessionView>> {
        match &self.overlay {
            Some(Overlay::Launch(v, _)) => Some(v),
            _ => None,
        }
    }

    pub fn show_page(&mut self, page: Page, window: &mut Window, cx: &mut Context<Self>) {
        if page == Page::Inbox && self.inbox.is_none() {
            let view = cx.new(|cx| InboxView::new(self.vm.clone(), self.input.clone(), cx));
            let sub = cx.subscribe_in(&view, window, |this, _, ev: &InboxEvent, window, cx| match ev {
                InboxEvent::OpenSession(id) => this.open_session(id, window, cx),
            });
            self.inbox = Some((view, sub));
        }
        self.page = page;
        self.rail.update(cx, |r, cx| r.set_inbox_active(page == Page::Inbox, cx));
        if page == Page::Workspace {
            self.workspace.update(cx, |w, cx| w.focus_active(window, cx));
        }
        cx.notify();
    }

    fn open_session(&mut self, id: &str, window: &mut Window, cx: &mut Context<Self>) {
        self.show_page(Page::Workspace, window, cx);
        self.workspace.update(cx, |w, cx| w.open_session(id, window, cx));
    }

    pub fn open_palette(&mut self, kind: PaletteKind, window: &mut Window, cx: &mut Context<Self>) {
        if self.palette_kind() == Some(kind) {
            self.close_overlay(window, cx);
            return;
        }
        let tree = self.vm.read(cx).tree.clone();
        let (cmds, items): (Vec<Command>, Vec<_>) = catalog(kind, &tree, cx).into_iter().unzip();
        let placeholder = t(cx, if kind == PaletteKind::Jump { "palette.jump" } else { "palette.placeholder" });
        let view = cx.new(|cx| PaletteView::new(items, placeholder, cx));
        let sub = cx.subscribe_in(&view, window, |this, _, ev: &PaletteEvent, window, cx| {
            let cmd = match (ev, &this.overlay) {
                (PaletteEvent::Pick(ix), Some(Overlay::Palette(_, _, c, _))) => c.get(*ix).cloned(),
                _ => None,
            };
            this.close_overlay(window, cx);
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
        let vm = self.vm.read(cx);
        let preferred = self.workspace.read(cx).active_session().and_then(|id| vm.state_of(&id).and_then(|(_, s)| s.terminal(&id)).and_then(|t| t.cwd.clone()));
        let model = NewSessionModel::new(machines_from(&vm.tree), preferred.as_deref(), self.last_agent);
        let view = cx.new(|cx| NewSessionView::new(model, cx));
        let sub = cx.subscribe_in(&view, window, |this, _, ev: &LaunchEvent, window, cx| {
            let req = match ev {
                LaunchEvent::Create(r) => Some(r.clone()),
                LaunchEvent::Dismiss => None,
            };
            this.close_overlay(window, cx);
            if let Some(r) = req {
                this.launch(&r, window, cx);
            }
        });
        let h = view.focus_handle(cx);
        window.focus(&h, cx);
        self.overlay = Some(Overlay::Launch(view, sub));
        cx.notify();
    }

    fn launch(&mut self, req: &LaunchRequest, window: &mut Window, cx: &mut Context<Self>) {
        self.last_agent = req.agent;
        self.show_page(Page::Workspace, window, cx);
        self.workspace.update(cx, |w, cx| w.launch(req, window, cx));
    }

    fn close_overlay(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.overlay = None;
        if self.page == Page::Workspace {
            self.workspace.update(cx, |w, cx| w.focus_active(window, cx));
        }
        cx.notify();
    }

    pub fn run(&mut self, cmd: Command, window: &mut Window, cx: &mut Context<Self>) {
        match cmd {
            Command::NewSession => self.open_launcher(window, cx),
            Command::Inbox => self.show_page(if self.page == Page::Inbox { Page::Workspace } else { Page::Inbox }, window, cx),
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
            Command::ToggleView => self.workspace.update(cx, |w, cx| w.toggle_view(window, cx)),
            Command::CloseTab => self.workspace.update(cx, |w, cx| w.close_active(window, cx)),
            Command::Theme(id) => set_theme(id, cx),
            Command::Locale(l) => set_locale(l, cx),
            Command::OpenSession(id) => self.open_session(&id, window, cx),
        }
    }

    fn update_title(&mut self, window: &mut Window, cx: &App) {
        let place = if self.page == Page::Inbox {
            Some(t(cx, "inbox.title").to_string())
        } else {
            let ws = self.workspace.read(cx);
            let vm = self.vm.read(cx);
            ws.active_session().and_then(|id| vm.state_of(&id).and_then(|(_, s)| s.terminal(&id)).cloned()).map(|t| {
                let p = t.cwd.as_deref().map(project_name).unwrap_or_default();
                match t.git_branch {
                    Some(b) => format!("{p} / {b}"),
                    None => p,
                }
            })
        };
        let title = match place {
            Some(p) => t_args(cx, "window.title", &[("where", p)]).to_string(),
            None => "Orrery".to_owned(),
        };
        if title != self.title {
            window.set_window_title(&title);
            self.title = title;
        }
    }

    fn overlay_layer(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let (child, top): (AnyElement, bool) = match self.overlay.as_ref()? {
            Overlay::Palette(p, ..) => (p.clone().into_any_element(), true),
            Overlay::Launch(v, _) => (v.clone().into_any_element(), false),
        };
        let layer = kit::scrim(cx).flex().justify_center().on_mouse_down(gpui::MouseButton::Left, cx.listener(|this, _, window, cx| this.close_overlay(window, cx)));
        let layer = if top { layer.pt(Space::X4L * 4.0) } else { layer.items_center() };
        Some(layer.child(child).into_any_element())
    }
}

impl Render for Root {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.update_title(window, cx);
        let theme_id = theme(cx).id;
        let shells = self.workspace.read(cx).shell_count();
        let sbar = statusbar(self.vm.read(cx), shells, theme_id, cx.listener(|_, _, _, cx| cycle_theme(cx)), cx);
        let main: AnyElement = match (&self.page, &self.inbox) {
            (Page::Inbox, Some((inbox, _))) => inbox.clone().into_any_element(),
            _ => self.workspace.clone().into_any_element(),
        };
        let overlay = self.overlay_layer(cx);
        kit::canvas_fill(cx)
            .id("root")
            .key_context(ROOT_CONTEXT)
            .relative()
            .flex()
            .flex_col()
            .on_action(cx.listener(|this, _: &TogglePalette, window, cx| this.open_palette(PaletteKind::Commands, window, cx)))
            .on_action(cx.listener(|this, _: &Jump, window, cx| this.open_palette(PaletteKind::Jump, window, cx)))
            .on_action(cx.listener(|this, _: &NewSession, window, cx| this.run(Command::NewSession, window, cx)))
            .on_action(cx.listener(|this, _: &Inbox, window, cx| this.run(Command::Inbox, window, cx)))
            .on_action(cx.listener(|this, _: &ToggleView, window, cx| this.run(Command::ToggleView, window, cx)))
            .on_action(cx.listener(|this, _: &NewShell, window, cx| this.run(Command::NewShell, window, cx)))
            .on_action(cx.listener(|this, _: &SplitRight, window, cx| this.run(Command::SplitRight, window, cx)))
            .on_action(cx.listener(|this, _: &CloseTab, window, cx| this.run(Command::CloseTab, window, cx)))
            .on_action(cx.listener(|_, _: &CycleTheme, _, cx| cycle_theme(cx)))
            .on_action(cx.listener(|_, _: &Quit, _, cx| cx.quit()))
            .child(div().flex_1().min_h_0().flex().child(self.rail.clone()).child(main))
            .child(sbar)
            .when_some(overlay, |d, o| d.child(o))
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
