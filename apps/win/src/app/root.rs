use super::commands::{Command, PaletteKind};
use super::keymap::{CycleRailMode, CycleTheme, FocusRail, Inbox, Jump, NewSession, OpenChanges, OpenOrbit, OpenUsage, Quit, ROOT_CONTEXT, ToggleCompact, ToggleView};
use super::notify_hub::NotifyHub;
use super::os_hub::OsHub;
use super::tools::AppToolPanes;
use crate::features::inbox::InboxView;
use crate::features::launch::NewSessionView;
use crate::features::orbit::OrbitView;
use crate::features::palette::PaletteView;
use crate::features::rail::{DraggedProject, RailEvent, RailView};
use crate::features::settings::{apply_locale, apply_theme};
use crate::features::statusbar::statusbar;
use crate::features::usage::UsageView;
use crate::features::workspace::{WorkspaceEvent, WorkspaceView};
use crate::ui::i18n::{t, t_args};
use crate::ui::kit;
use crate::ui::theme::{ThemeId, theme};
use crate::ui::tokens::Space;
use crate::vm::model::VmModel;
use crate::vm::notify::Notification;
use crate::vm::prefs_store;
use crate::vm::services::Services;
use crate::vm::tree::project_name;
use gpui::{AnyElement, App, Context, Entity, Focusable, IntoElement, Render, Subscription, Window, div, prelude::*};
use std::rc::Rc;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Page {
    Workspace,
    Inbox,
    Orbit,
    Usage,
    Run,
    Devices,
    Disk,
    History,
}

pub enum Overlay {
    Palette(Entity<PaletteView>, PaletteKind, Vec<Command>, Subscription),
    Launch(Entity<NewSessionView>, Subscription),
    Confirm(super::confirm::ConfirmClose),
    SaveLayout(Entity<crate::ui::kit::TextInput>, Subscription),
    DeleteLayout(String),
    Dialog(gpui::AnyView, &'static str, Vec<Subscription>),
}

pub struct Root {
    pub(super) vm: Entity<VmModel>,
    pub(super) rail: Entity<RailView>,
    pub(super) workspace: Entity<WorkspaceView>,
    pub(super) inbox: Option<(Entity<InboxView>, Subscription)>,
    pub(super) orbit: Option<(Entity<OrbitView>, Subscription)>,
    pub(super) usage: Option<Entity<UsageView>>,
    pub(super) tool_pages: Vec<(Page, gpui::AnyView)>,
    pub(super) clash_seen: std::collections::BTreeSet<String>,
    pub(super) last_status: std::collections::HashMap<String, String>,
    pub(super) quota: crate::vm::quota::QuotaForecast,
    pub(super) full_at: [Option<i64>; 2],
    pub(super) services: Services,
    pub(super) page: Page,
    pub(super) overlay: Option<Overlay>,
    pub(super) hub: NotifyHub,
    pub(super) posted: Vec<Notification>,
    pub(super) os: Option<OsHub>,
    pub(super) compact: bool,
    pub(super) away: crate::vm::away::AwayTracker,
    pub(super) away_summary: Option<crate::vm::away::AwaySummary>,
    pub(super) dismissed_conflicts: std::collections::HashSet<String>,
    pub(super) agent: super::root_agent::AgentState,
    pub(super) host_sent: super::root_host::HostSent,
    pub(super) toasts: Vec<super::toasts::ToastRow>,
    pub(super) note_timer: crate::ui::kit::Timer,
    pub(super) confirm_focus: gpui::FocusHandle,
    title: String,
    _subs: Vec<Subscription>,
}

impl Root {
    pub fn new(vm: Entity<VmModel>, services: Services, window: &mut Window, cx: &mut Context<Self>) -> Root {
        let rail = cx.new(|cx| RailView::new(vm.clone(), cx));
        let workspace = cx.new(|cx| WorkspaceView::new(vm.clone(), cx));
        let weights = prefs_store::try_get(cx).map(|p| p.group_weights.clone()).unwrap_or_default();
        let panes = Rc::new(AppToolPanes { services: services.clone(), vm: vm.downgrade() });
        workspace.update(cx, |w, cx| {
            w.set_tool_panes(panes);
            w.set_saved_weights(weights, cx);
        });
        let git = services.git.clone();
        let pins = prefs_store::try_get(cx).map(|p| p.pinned.clone()).unwrap_or_default();
        let notes = prefs_store::try_get(cx).map(|p| p.notes.clone()).unwrap_or_default();
        let order = prefs_store::try_get(cx).map(|p| p.project_order.clone()).unwrap_or_default();
        vm.update(cx, |m, cx| {
            m.set_git(git, cx);
            m.set_pinned(pins, cx);
            m.set_local_notes(notes, cx);
            m.set_project_order(order, cx);
        });
        let subs = vec![
            cx.subscribe_in(&rail, window, |this, _, ev: &RailEvent, window, cx| match ev {
                RailEvent::OpenSession(id) => this.open_session(id, window, cx),
                RailEvent::OpenPalette => this.open_palette(PaletteKind::Commands, window, cx),
                RailEvent::OpenProject { machine, path } => this.open_project(machine, path, window, cx),
                RailEvent::OpenInbox => this.show_page(Page::Inbox, window, cx),
                RailEvent::OpenOrbit => this.show_page(Page::Orbit, window, cx),
                RailEvent::ViewDiff(id) => this.view_diff(id, window, cx),
                RailEvent::CloseSession(id) => this.request_close(id, window, cx),
                RailEvent::CloseMany(ids) => this.request_close_many(ids, window, cx),
                RailEvent::ShowInOrbit(id) => this.show_in_orbit(id, window, cx),
                RailEvent::OpenSettings => this.run(Command::Settings, window, cx),
                RailEvent::Regroup(op) => this.regroup(op, window, cx),
                RailEvent::Agent(tool, id) => this.rail_agent(*tool, id, window, cx),
            }),
            cx.subscribe_in(&workspace, window, |this, _, ev: &WorkspaceEvent, window, cx| match ev {
                WorkspaceEvent::ViewDiff(id) => this.view_diff(id, window, cx),
                WorkspaceEvent::Focused(id) => {
                    let shape = this.rail_shape(cx);
                    this.rail.update(cx, |r, cx| {
                        r.select(id.clone(), cx);
                        r.set_shape(shape, cx);
                    });
                }
                WorkspaceEvent::FocusMode(_) => cx.notify(),
                WorkspaceEvent::NewInRepo(cwd) => this.open_launcher_in(Some(cwd.clone()), window, cx),
                WorkspaceEvent::Agent(tool, sid) => this.agent_tool(*tool, sid.clone(), window, cx),
                WorkspaceEvent::Weights(w) => {
                    let w = w.clone();
                    prefs_store::update(cx, |p| p.group_weights = w);
                }
            }),
            cx.observe(&workspace, |this, _, cx| {
                this.sync_host(cx);
                this.save_last_layout(cx);
            }),
            cx.observe_in(&vm, window, |this, vm, window, cx| {
                let active = window.is_window_active();
                let out = this.hub.observe(vm.read(cx), active, cx);
                if let Some(o) = this.os.as_mut() {
                    o.sync_waiting(vm.read(cx), cx);
                }
                this.posted.extend(out);
                this.check_clashes(active, cx);
                this.auto_fill_queues(cx);
                this.check_context(active, cx);
                this.sample_quota(cx);
                this.sync_host(cx);
                cx.notify();
            }),
            cx.observe_window_activation(window, |this, window, cx| {
                let now = jiff::Timestamp::now();
                if window.is_window_active() {
                    this.vm.update(cx, |m, cx| m.refresh_worktrees(cx));
                    this.away_back_at(now, cx);
                } else {
                    this.away_left_at(now, cx);
                }
            }),
        ];
        let h = workspace.focus_handle(cx);
        window.focus(&h, cx);
        let hub = NotifyHub::new(services.notifier.clone());
        Root {
            vm,
            rail,
            workspace,
            inbox: None,
            orbit: None,
            usage: None,
            tool_pages: Vec::new(),
            clash_seen: Default::default(),
            last_status: Default::default(),
            quota: Default::default(),
            full_at: [None, None],
            services,
            page: Page::Workspace,
            overlay: None,
            hub,
            posted: Vec::new(),
            os: None,
            compact: false,
            away: Default::default(),
            away_summary: None,
            dismissed_conflicts: Default::default(),
            agent: Default::default(),
            host_sent: Default::default(),
            toasts: Vec::new(),
            note_timer: Default::default(),
            confirm_focus: cx.focus_handle(),
            title: String::new(),
            _subs: subs,
        }
    }

    pub(super) fn keep(&mut self, sub: Subscription) {
        self._subs.push(sub);
    }

    pub fn subs_len(&self) -> usize {
        self._subs.len()
    }

    pub fn vm(&self) -> &Entity<VmModel> {
        &self.vm
    }

    pub fn posted(&self) -> &[Notification] {
        &self.posted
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

    pub fn orbit(&self) -> Option<&Entity<OrbitView>> {
        self.orbit.as_ref().map(|(o, _)| o)
    }

    pub fn usage(&self) -> Option<&Entity<UsageView>> {
        self.usage.as_ref()
    }

    pub fn rail(&self) -> &Entity<RailView> {
        &self.rail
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

    fn update_title(&mut self, window: &mut Window, cx: &App) {
        let fixed = match self.page {
            Page::Inbox => Some("inbox.title"),
            Page::Orbit => Some("orbit.title"),
            Page::Usage => Some("usage.title"),
            Page::Run => Some("run.title"),
            Page::Devices => Some("devices.title"),
            Page::Disk => Some("disk.title"),
            Page::History => Some("history.title"),
            Page::Workspace => None,
        };
        let place = if let Some(key) = fixed {
            Some(t(cx, key).to_string())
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
            Overlay::Confirm(c) => (super::confirm::render(c, self.confirm_focus.clone(), cx), false),
            Overlay::SaveLayout(input, _) => (super::banners::save_layout_dialog(input, cx), false),
            Overlay::DeleteLayout(name) => (super::banners::delete_layout_dialog(name, cx), false),
            Overlay::Dialog(v, ..) => (v.clone().into_any_element(), false),
        };
        let layer = kit::scrim(cx).flex().justify_center().on_mouse_down(gpui::MouseButton::Left, cx.listener(|this, _, window, cx| this.close_overlay(window, cx)));
        let layer = if top { layer.pt(Space::X4L * 4.0) } else { layer.items_center() };
        Some(layer.child(child).into_any_element())
    }
}

impl Render for Root {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        #[cfg(feature = "e2e")]
        crate::e2e::registry::begin_frame(window, cx);
        self.update_title(window, cx);
        let theme_id = theme(cx).id;
        let shells = self.workspace.read(cx).shell_count();
        let on_usage = cx.listener(|this, _, window, cx| this.run(Command::Usage, window, cx));
        let sbar = statusbar(self.vm.read(cx), shells, self.full_at, theme_id, cx.listener(|_, _, _, cx| cycle_theme(cx)), on_usage, cx);
        let page: Option<AnyElement> = match self.page {
            Page::Inbox => self.inbox.as_ref().map(|(v, _)| v.clone().into_any_element()),
            Page::Orbit => self.orbit.as_ref().map(|(v, _)| v.clone().into_any_element()),
            Page::Usage => self.usage.as_ref().map(|v| v.clone().into_any_element()),
            Page::Workspace => None,
            other => self.tool_pages.iter().find(|(p, _)| *p == other).map(|(_, v)| v.clone().into_any_element()),
        };
        let main = page.unwrap_or_else(|| self.workspace.clone().into_any_element());
        let banners = self.banners(cx);
        let (focus, drop_zone) = (theme(cx).focus, self.page == Page::Workspace);
        let main = div().id("main-area").flex_1().min_w_0().flex().flex_col().children(banners).child(main).when(drop_zone, |d| {
            d.drag_over::<DraggedProject>(move |s, _, _, _| s.bg(focus.opacity(0.06)))
                .on_drop(cx.listener(|this, d: &DraggedProject, window, cx| this.drop_project_on_canvas(d, window, cx)))
        });
        let overlay = self.overlay_layer(cx);
        let toasts = self.toast_layer(cx);
        let hide_rail = self.compact || (self.page == Page::Workspace && self.workspace.read(cx).in_focus_mode());
        let compact = self.compact;
        let frame = kit::canvas_fill(cx)
            .id("root")
            .key_context(ROOT_CONTEXT)
            .relative()
            .flex()
            .flex_col()
            .on_action(cx.listener(|this, _: &Jump, window, cx| this.open_palette(PaletteKind::Jump, window, cx)))
            .on_action(cx.listener(|this, _: &NewSession, window, cx| this.run(Command::NewSession, window, cx)))
            .on_action(cx.listener(|this, _: &Inbox, window, cx| this.run(Command::Inbox, window, cx)))
            .on_action(cx.listener(|this, _: &ToggleView, window, cx| this.run(Command::ToggleView, window, cx)))
            .on_action(cx.listener(|_, _: &CycleTheme, _, cx| cycle_theme(cx)))
            .on_action(cx.listener(|this, _: &OpenChanges, window, cx| this.run(Command::Changes, window, cx)))
            .on_action(cx.listener(|this, _: &OpenOrbit, window, cx| this.run(Command::Orbit, window, cx)))
            .on_action(cx.listener(|this, _: &OpenUsage, window, cx| this.run(Command::Usage, window, cx)))
            .on_action(cx.listener(|this, _: &ToggleCompact, window, cx| this.run(Command::Compact, window, cx)))
            .on_action(cx.listener(|this, _: &CycleRailMode, window, cx| this.run(Command::RailMode, window, cx)))
            .on_action(cx.listener(|this, _: &FocusRail, window, cx| {
                let rail = this.rail.clone();
                rail.update(cx, |r, cx| r.focus_rail(window, cx));
            }))
            .on_action(cx.listener(|_, _: &Quit, _, cx| cx.quit()))
            .on_key_down(cx.listener(|this, ev: &gpui::KeyDownEvent, _, cx| {
                if ev.keystroke.key == "escape" && this.overlay.is_none() && this.page != Page::Workspace {
                    this.close_top_toast(cx);
                }
            }));
        let frame = frame.on_drop(cx.listener(|this, paths: &gpui::ExternalPaths, window, cx| this.drop_files(paths.paths(), window, cx)));
        let sky = crate::ui::backdrop::sky_layer(crate::ui::backdrop::layers_for(crate::ui::theme::theme(cx)));
        super::keymap_cmd::attach(frame, cx)
            .child(sky)
            .child(div().flex_1().min_h_0().flex().when(!hide_rail, |d| d.child(self.rail.clone())).child(main))
            .when(!compact, |d| d.child(sbar))
            .when_some(toasts, |d, o| d.child(o))
            .when_some(overlay, |d, o| d.child(o))
    }
}

pub fn next_theme(id: ThemeId) -> ThemeId {
    let all = ThemeId::ALL;
    let i = all.iter().position(|t| *t == id).unwrap_or(0);
    all[(i + 1) % all.len()]
}

pub(super) fn cycle_theme(cx: &mut App) {
    let next = next_theme(theme(cx).id);
    apply_theme(next, cx);
}

pub(super) fn set_locale_saved(l: ui_base::i18n::Locale, cx: &mut App) {
    apply_locale(l, cx);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn theme_cycle_wraps() {
        let mut id = ThemeId::OrreryLight;
        for _ in 0..ThemeId::ALL.len() {
            let next = next_theme(id);
            assert_ne!(next, id);
            id = next;
        }
        assert_eq!(id, ThemeId::OrreryLight);
        assert_eq!(next_theme(ThemeId::ALL[ThemeId::ALL.len() - 1]), ThemeId::ALL[0]);
    }
}
