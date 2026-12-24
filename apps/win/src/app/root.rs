use super::commands::{Command, PaletteKind};
use super::notify_hub::NotifyHub;
use super::os_hub::OsHub;
use super::tools::AppToolPanes;
use crate::features::inbox::InboxView;
use crate::features::launch::NewSessionView;
use crate::features::orbit::OrbitView;
use crate::features::palette::PaletteView;
use crate::features::rail::{RailEvent, RailView};
use crate::features::settings::{SettingsView, apply_locale, apply_theme};
use crate::features::usage::UsageView;
use crate::features::workspace::{WorkspaceEvent, WorkspaceView};
use crate::ui::theme::{ThemeId, theme};
use crate::vm::model::VmModel;
use crate::vm::notify::Notification;
use crate::vm::prefs_store;
use crate::vm::services::Services;
use gpui::{App, AppContext, Context, Entity, Focusable, Subscription, Window};
use std::rc::Rc;

pub const ORBIT_ENABLED: bool = false;

pub fn page_allowed(page: Page, orbit_on: bool, compact: bool) -> Page {
    if page == Page::Orbit && !orbit_on && !compact { Page::Workspace } else { page }
}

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
    Settings,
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
    pub(super) side_right: Entity<crate::features::workspace::SideRightView>,
    pub(super) inbox: Option<(Entity<InboxView>, Subscription)>,
    pub(super) orbit: Option<(Entity<OrbitView>, Subscription)>,
    pub(super) usage: Option<Entity<UsageView>>,
    pub(super) cli: Entity<crate::features::statusbar::cli::CliFeed>,
    pub(super) tool_pages: Vec<(Page, gpui::AnyView)>,
    pub(super) settings: Option<(Entity<SettingsView>, Subscription)>,
    pub(super) settings_back: Page,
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
    pub(super) title: String,
    pub(super) drafts_found: usize,
    pub(super) picking_folder: bool,
    pub(super) adopt: crate::vm::adopt::AdoptState,
    _subs: Vec<Subscription>,
}

impl Root {
    pub fn new(vm: Entity<VmModel>, services: Services, window: &mut Window, cx: &mut Context<Self>) -> Root {
        crate::vm::share::install(services.share.clone(), cx);
        let rail = cx.new(|cx| RailView::new(vm.clone(), cx));
        let orbit_on = ORBIT_ENABLED || services.orbit_forced;
        rail.update(cx, |r, cx| r.set_orbit_menu(orbit_on, cx));
        let workspace = cx.new(|cx| WorkspaceView::new(vm.clone(), cx));
        let side_right = cx.new(|cx| crate::features::workspace::SideRightView::new(workspace.clone(), cx));
        let weights = prefs_store::try_get(cx).map(|p| p.group_weights.clone()).unwrap_or_default();
        let panes = Rc::new(AppToolPanes { services: services.clone(), vm: vm.downgrade() });
        workspace.update(cx, |w, cx| {
            w.set_tool_panes(panes);
            w.set_input(services.input.clone());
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
        let cli = cx.new(|_| crate::features::statusbar::cli::CliFeed::default());
        let mut subs = vec![
            cx.observe(&cli, |_, _, cx| cx.notify()),
            cx.subscribe_in(&rail, window, |this, _, ev: &RailEvent, window, cx| match ev {
                RailEvent::AddProject => this.add_project(window, cx),
                RailEvent::HomeShell => this.home_shell(window, cx),
                RailEvent::Folder(op, path) => this.folder_op(*op, path, window, cx),
                RailEvent::OpenSession(id) => this.open_session(id, window, cx),
                RailEvent::OpenPalette => this.open_palette(PaletteKind::Commands, window, cx),
                RailEvent::OpenProject { machine, path } => this.open_project(machine, path, window, cx),
                RailEvent::ViewDiff(id) => this.view_diff(id, window, cx),
                RailEvent::CloseSession(id) => this.request_close(id, window, cx),
                RailEvent::CloseMany(ids) => this.request_close_many(ids, window, cx),
                RailEvent::ShowInOrbit(id) => this.show_in_orbit(id, window, cx),
                RailEvent::Regroup(op) => this.regroup(op, window, cx),
                RailEvent::Agent(tool, id) => this.rail_agent(*tool, id, window, cx),
                RailEvent::Adopt(id) => this.ask_adopt(id.clone(), window, cx),
            }),
            cx.subscribe_in(&workspace, window, |this, _, ev: &WorkspaceEvent, window, cx| match ev {
                WorkspaceEvent::ViewDiff(id) => this.view_diff(id, window, cx),
                WorkspaceEvent::Review(id) => this.review(id, window, cx),
                WorkspaceEvent::Focused(id) => {
                    let shape = this.rail_shape(cx);
                    this.rail.update(cx, |r, cx| {
                        r.select(id.clone(), cx);
                        r.set_shape(shape, cx);
                    });
                }
                WorkspaceEvent::FocusMode(_) => cx.notify(),
                WorkspaceEvent::Note(key) => {
                    let text = crate::ui::i18n::t(cx, key).to_string();
                    this.note_toast(text, cx);
                }
                WorkspaceEvent::NewInRepo(cwd) => this.open_launcher_in(Some(cwd.clone()), window, cx),
                WorkspaceEvent::Agent(tool, sid) => this.agent_tool(*tool, sid.clone(), window, cx),
                WorkspaceEvent::Weights(w) => {
                    let w = w.clone();
                    prefs_store::update(cx, |p| p.group_weights = w);
                }
            }),
            cx.observe_in(&workspace, window, |this, _, window, cx| {
                this.tips_layout(window, cx);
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
        subs.push(Root::adopt_subscribe(window, cx));
        let h = workspace.focus_handle(cx);
        window.focus(&h, cx);
        let hub = NotifyHub::new(services.notifier.clone());
        super::settings_win::bind_route(window, cx);
        Root {
            vm,
            rail,
            workspace,
            side_right,
            inbox: None,
            orbit: None,
            usage: None,
            cli,
            tool_pages: Vec::new(),
            settings: None,
            settings_back: Page::Workspace,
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
            drafts_found: 0,
            picking_folder: false,
            adopt: Default::default(),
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

    pub fn orbit_enabled(&self) -> bool {
        ORBIT_ENABLED || self.services.orbit_forced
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

    pub fn settings(&self) -> Option<&Entity<SettingsView>> {
        self.settings.as_ref().map(|(v, _)| v)
    }

    pub fn cli_feed(&self) -> &Entity<crate::features::statusbar::cli::CliFeed> {
        &self.cli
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

    #[test]
    fn orbit_page_is_blocked_unless_enabled_or_compact() {
        assert_eq!(page_allowed(Page::Orbit, false, false), Page::Workspace);
        assert_eq!(page_allowed(Page::Orbit, true, false), Page::Orbit);
        assert_eq!(page_allowed(Page::Orbit, false, true), Page::Orbit);
        assert_eq!(page_allowed(Page::Inbox, false, false), Page::Inbox);
    }
}
