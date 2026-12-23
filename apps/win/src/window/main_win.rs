use crate::app::commands::PaletteKind;
use crate::app::root::{Page, Root};
use crate::boot::args::{SourceKind, StartOpts};
use crate::ui::fonts;
use crate::ui::i18n::{I18n, locale_from_env};
use crate::ui::icons::Assets;
use crate::ui::theme::{Theme, ThemeId};
use crate::vm::commands::{ChannelCommands, RecordingCommands, SessionCommands};
use crate::vm::dev_core::DevCoreSource;
use crate::vm::fixture::FixtureSource;
use crate::vm::fixture_orbit::LoadSource;
use crate::vm::fixture_peers;
use crate::vm::model::VmModel;
use crate::vm::prefs_store::{self, PrefsStore};
use crate::vm::services::Services;
use crate::vm::source::SessionSource;
use gpui::{App, AppContext, Context, Entity, Window, WindowAppearance, px};
use std::sync::Arc;
use ui_base::i18n::Locale;

fn source_for(kind: &SourceKind) -> (Box<dyn SessionSource>, Arc<dyn SessionCommands>) {
    let (commands, rx) = ChannelCommands::pair();
    let local: Arc<dyn SessionCommands> = Arc::new(RecordingCommands::default());
    match kind {
        SourceKind::Fixture => (Box::new(FixtureSource::new()), local),
        SourceKind::Load { sessions, agents } => (Box::new(LoadSource::new(*sessions, *agents)), local),
        SourceKind::DevCore(Some(addr)) => (Box::new(DevCoreSource::new(addr.clone()).with_commands(rx)), Arc::new(commands)),
        SourceKind::DevCore(None) | SourceKind::Core => (Box::new(DevCoreSource::from_env().with_commands(rx)), Arc::new(commands)),
    }
}

#[cfg(feature = "host")]
type Wiring = Option<super::core_boot::CoreWiring>;
#[cfg(not(feature = "host"))]
type Wiring = Option<()>;

#[cfg(feature = "host")]
fn wiring_slot(w: &Wiring) -> super::look::SlotRef {
    w.as_ref().map(|w| w.slot.clone())
}

#[cfg(not(feature = "host"))]
fn wiring_slot(_w: &Wiring) -> super::look::SlotRef {
    None
}

fn pick_source(kind: &SourceKind, _notifier: Arc<dyn crate::vm::notify::Notifier>, _cx: &mut App) -> (Box<dyn SessionSource>, Arc<dyn SessionCommands>, Wiring) {
    #[cfg(feature = "host")]
    if *kind == SourceKind::Core {
        let (s, c, w) = super::core_boot::core_source(_notifier, _cx);
        return (s, c, Some(w));
    }
    let (s, c) = source_for(kind);
    (s, c, None)
}

fn attach_wiring(_root: &Entity<Root>, _wiring: Wiring, _window: &mut Window, _cx: &mut App) {
    #[cfg(feature = "host")]
    match _wiring {
        Some(w) => {
            crate::boot::single::publish(&w.slot);
            _root.update(_cx, |r, cx| {
                r.attach_host(w.rx, w.flags, _window, cx);
                let link = Arc::new(crate::vm::pane_link_core::CorePaneLink(w.slot.clone()));
                r.workspace().clone().update(cx, |ws, cx| ws.link_panes(link, _window, cx));
                r.check_drafts(cx);
            });
        }
        None => crate::boot::single::publish_headless(),
    }
}

#[cfg(feature = "host")]
fn seed_legacy(store: &mut PrefsStore, opts: &StartOpts, os_dark: bool) {
    if opts.source == SourceKind::Core {
        store.seed_with(|p| crate::boot::first_run::seed_prefs_on_start(p, os_dark));
    }
}

#[cfg(not(feature = "host"))]
fn seed_legacy(_store: &mut PrefsStore, _opts: &StartOpts, _os_dark: bool) {}

pub fn install_globals(opts: &StartOpts, os_dark: bool, cx: &mut App) {
    fonts::register(cx);
    cx.set_global(crate::term::LocalPty(opts.pty));
    let mut store = if opts.prefs { PrefsStore::load(crate::vm::prefs::dir()) } else { PrefsStore::memory(Default::default()) };
    seed_legacy(&mut store, opts, os_dark);
    crate::ui::theme::set_inputs(crate::vm::custom_theme::inputs(&store.prefs));
    let saved_theme = store.prefs.theme.as_deref().and_then(ThemeId::parse);
    let saved_locale = store.prefs.locale.as_deref().and_then(Locale::parse);
    cx.set_global(store);
    fonts::apply_prefs(cx);
    crate::ui::motion::install_from_prefs(cx);
    cx.set_global(Theme::load(opts.theme.or(saved_theme).unwrap_or_else(|| ThemeId::for_os(os_dark))));
    cx.set_global(I18n::new(opts.locale.or(saved_locale).unwrap_or_else(locale_from_env)));
    crate::app::keymap::install(cx);
    crate::vm::channels::install_bus(cx);
    crate::vm::problem_store::install(cx);
    if matches!(opts.source, SourceKind::Fixture | SourceKind::Load { .. }) {
        cx.set_global(crate::vm::channels::ChannelHub(Arc::new(crate::vm::fixture_channels::sample())));
    }
}

fn apply_start_layout(root: &Entity<Root>, opts: &StartOpts, window: &mut Window, cx: &mut App) {
    let ws = root.read(cx).workspace().clone();
    ws.update(cx, |w, cx| {
        for (i, id) in opts.open.iter().enumerate() {
            if i == 0 {
                w.open_session(id, window, cx);
                if opts.shell {
                    w.new_shell(window, cx);
                    w.open_session(id, window, cx);
                }
                if opts.chat {
                    w.toggle_view(window, cx);
                }
            } else {
                w.open_session_split(id, window, cx);
            }
        }
        if opts.open.is_empty() && opts.shell {
            w.new_shell(window, cx);
        }
        let weights = prefs_store::get(cx).group_weights.clone();
        w.set_saved_weights(weights, cx);
    });
}

fn apply_start_tool(r: &mut Root, opts: &StartOpts, window: &mut Window, cx: &mut Context<Root>) {
    match opts.tool.as_deref() {
        Some("changes") => r.run(crate::app::commands::Command::Changes, window, cx),
        Some("files") => r.run(crate::app::commands::Command::Files, window, cx),
        Some("log") => r.run(crate::app::commands::Command::GitLog, window, cx),
        Some(spec) if spec.starts_with("diff:") => r.view_diff(&spec[5..], window, cx),
        Some(spec) if spec.starts_with("changes:") => {
            let ws = r.workspace().clone();
            ws.update(cx, |w, cx| w.open_tool(crate::features::workspace::layout::ToolTab::Changes { repo: spec[8..].to_owned() }, window, cx));
        }
        _ => {}
    }
    if let Some(spec) = &opts.reveal {
        let (path, line) = match spec.rsplit_once(':') {
            Some((p, l)) if l.parse::<u32>().is_ok() => (p.to_owned(), l.parse().ok()),
            _ => (spec.clone(), None),
        };
        let ws = r.workspace().clone();
        ws.update(cx, |w, cx| {
            let cwd = w.active_cwd(cx);
            w.open_file_link(&path, line, cwd.as_deref(), window, cx);
        });
    }
}

fn apply_start_ui(r: &mut Root, opts: &StartOpts, window: &mut Window, cx: &mut Context<Root>) {
    apply_start_tool(r, opts, window, cx);
    {
        match opts.page.as_deref() {
            Some("inbox") => r.show_page(Page::Inbox, window, cx),
            Some("orbit") => r.show_page(Page::Orbit, window, cx),
            Some("usage") => r.show_page(Page::Usage, window, cx),
            Some(p) => {
                if let Some(tc) = crate::app::commands::ToolCmd::parse(p) {
                    r.run_tool(tc, window, cx);
                }
            }
            _ => {}
        }
        if opts.disk_map
            && let Some(d) = r.tool_page(Page::Disk).cloned().and_then(|v| v.downcast::<crate::features::disk::DiskView>().ok())
        {
            d.update(cx, |d, cx| d.set_mode(crate::features::disk::DiskMode::Map, cx));
        }
        if let Some((tool, sid)) = opts.agent.as_deref().and_then(|a| a.split_once(':')).and_then(|(t, s)| Some((crate::features::workspace::AgentTool::parse(t)?, s.to_owned()))) {
            r.agent_tool(tool, sid, window, cx);
        }
        if let Some(id) = &opts.select {
            r.show_in_orbit(id, window, cx);
        }
        if let (Some(q), Some(o)) = (&opts.query, r.orbit().cloned()) {
            o.update(cx, |o, cx| o.set_query(q, cx));
        }
        apply_round6(r, opts, window, cx);
        match opts.overlay.as_deref() {
            Some("new") => r.open_launcher(window, cx),
            Some("projects") => r.open_project_switcher(false, window, cx),
            Some("layout") => r.open_save_layout(window, cx),
            Some("overview") => r.run(crate::app::commands::Command::Overview, window, cx),
            Some("jump") => r.open_palette(PaletteKind::Jump, window, cx),
            Some("palette") => r.open_palette(PaletteKind::Commands, window, cx),
            Some(o) => {
                if let Some(tc) = o.strip_prefix("tool:").and_then(crate::app::commands::ToolCmd::parse) {
                    r.run_tool(tc, window, cx);
                }
            }
            _ => {}
        }
        if let (Some(q), Some("overview")) = (&opts.query, opts.overlay.as_deref()) {
            let ws = r.workspace().clone();
            ws.update(cx, |w, cx| w.set_overview_query(q, cx));
        }
        if let (Some(q), Some(p)) = (&opts.query, r.palette().cloned()) {
            p.update(cx, |p, cx| p.set_query(q, cx));
        }
        if let Some(q) = &opts.find {
            let ws = r.workspace().clone();
            ws.update(cx, |w, cx| w.find(window, cx));
            if let Some(term) = ws.read(cx).active_terminal() {
                term.update(cx, |t, cx| t.set_find_query(q, cx));
            }
        }
    }
}

fn apply_round6(r: &mut Root, opts: &StartOpts, window: &mut Window, cx: &mut Context<Root>) {
    let mode = match opts.rail.as_deref() {
        Some("icons") => Some(crate::vm::prefs::RailMode::Icons),
        Some("compact") => Some(crate::vm::prefs::RailMode::Compact),
        Some("full") => Some(crate::vm::prefs::RailMode::Full),
        _ => None,
    };
    let rail = r.rail().clone();
    rail.update(cx, |rv, cx| {
        if let Some(m) = mode {
            rv.set_mode(m, cx);
        }
        for id in &opts.multi {
            rv.toggle_multi(id, cx);
        }
        if let Some(id) = &opts.peek {
            rv.show_peek(id, cx);
        }
    });
    if opts.board
        && let Some(o) = r.orbit().cloned()
    {
        o.update(cx, |o, cx| o.set_board_mode(true, cx));
    }
    if opts.compact {
        r.set_compact(true, window, cx);
    }
    if let Some(sid) = &opts.clash {
        let ws = r.workspace().clone();
        let at = gpui::point(px(opts.size.0 * 0.55), px(64.0));
        ws.update(cx, |w, cx| w.open_clash(sid, at, cx));
    }
    if opts.focus {
        let ws = r.workspace().clone();
        ws.update(cx, |w, cx| w.toggle_focus_mode(window, cx));
    }
    if opts.away {
        let now = jiff::Timestamp::now();
        r.away_left_at(now.checked_sub(jiff::SignedDuration::from_secs(600)).unwrap_or(now), cx);
        let vm = r.vm().clone();
        vm.update(cx, |m, cx| {
            let mut snap = m.state.to_snapshot();
            snap.resources = Some(crate::vm::dto::Resources { totals: None, conflicts: m.state.conflicts.clone() });
            if let Some(t) = snap.terminals.iter_mut().find(|t| t.id == "t-rail") {
                t.status = "idle".into();
            }
            m.apply_batch(vec![crate::vm::source::SourceMsg::Events(vec![crate::vm::dto::Event::Snapshot(Box::new(snap))])], cx);
        });
        r.away_back_at(now, cx);
    }
}

fn shot(_handle: gpui::AnyWindowHandle, _cx: &mut App) {
    #[cfg(feature = "qa-shot")]
    super::qa_shot::schedule(_handle, _cx);
}

pub fn run(opts: StartOpts) {
    gpui_kit::application().with_assets(Assets).with_quit_mode(gpui::QuitMode::Explicit).run(move |cx| {
        let os_dark = matches!(cx.window_appearance(), WindowAppearance::Dark | WindowAppearance::VibrantDark);
        install_globals(&opts, os_dark, cx);
        let fixture = matches!(opts.source, SourceKind::Fixture | SourceKind::Load { .. });
        let persist = opts.cache && !fixture;
        let notifier: Arc<dyn crate::vm::notify::Notifier> = if fixture { Arc::new(crate::vm::notify::LogNotifier) } else { crate::os::notifier(crate::app::os_hub::aumid()) };
        #[cfg(feature = "e2e")]
        let notifier = crate::e2e::probe::wrap_notifier(notifier);
        cx.set_global(crate::vm::notify::NotifySink(notifier.clone()));
        let (src, commands, wiring) = pick_source(&opts.source, notifier.clone(), cx);
        cx.on_app_quit(|_| {
            crate::boot::single::release();
            async {}
        })
        .detach();
        cx.set_global(crate::vm::notify_sync::NotifyLink(commands.clone()));
        let vm = cx.new(|cx| {
            let mut m = VmModel::start(src, persist, cx);
            m.set_commands(commands);
            m
        });
        if opts.source == SourceKind::Fixture || opts.peers {
            let now = jiff::Timestamp::now();
            vm.update(cx, |m, cx| m.set_machines(fixture_peers::peers(now), if fixture { fixture_peers::local_questions() } else { Default::default() }, cx));
        }
        let mut services = Services::dev(fixture, opts.peers);
        if let Some(host) = crate::term::pane_host(cx) {
            let book = crate::vm::pane_input::PidBook::default();
            services.input = Arc::new(crate::term::pane_input::HubPaneInput::new(host, book.clone()));
            cx.observe(&vm, move |vm, cx| book.sync(&vm.read(cx).state)).detach();
        }
        if !fixture {
            services.notifier = notifier;
            if let Some(dir) = crate::vm::prefs::dir().filter(|_| opts.prefs) {
                services.notes = Arc::new(crate::vm::notes::FileNoteStore::new(&dir));
            }
        }
        #[cfg(feature = "host")]
        if let Some(w) = wiring.as_ref().filter(|_| !fixture) {
            services.share = Arc::new(crate::vm::share::CoreShare(w.slot.clone()));
            crate::vm::remote_share::install(Arc::new(crate::vm::remote_share::CorePanes(w.slot.clone())), cx);
        }
        let (w, h) = opts.size;
        let frame = super::frame::MainFrame { look: super::look::LookStore::new(&crate::boot::single::data_dir(), wiring_slot(&wiring)), slot: wiring_slot(&wiring), notifier: services.notifier.clone(), hide_on_close: wiring.is_some() };
        let use_saved = matches!(opts.source, SourceKind::Core) && opts.prefs && opts.size == StartOpts::default().size;
        let options = super::frame::main_options(cx, &frame, use_saved, (w, h));
        if opts.page.as_deref() == Some("gallery") {
            let options = gpui::WindowOptions { titlebar: Some(gpui::TitlebarOptions { title: Some("Orrery".into()), ..Default::default() }), ..options };
            let g = cx.open_window(options, |_, cx| cx.new(|_| super::gallery::KitGallery));
            cx.spawn(async move |cx| {
                if let Ok(h) = g.await {
                    cx.update(|cx| shot(h.into(), cx));
                }
            })
            .detach();
            return;
        }
        let hide_on_close = frame.hide_on_close;
        let opts2 = opts.clone();
        let opened = cx.open_window(options, move |window, cx| {
            let root = cx.new(|cx| Root::new(vm, services, window, cx));
            let shell = crate::os::attach(window, &crate::app::os_hub::instance_key());
            root.update(cx, |r, cx| r.attach_os(shell, window, cx));
            super::frame::install_main(&root, window, cx, &frame);
            #[cfg(not(feature = "host"))]
            crate::boot::single::publish();
            attach_wiring(&root, wiring, window, cx);
            root.update(cx, |r, cx| r.start_cli_poll(cx));
            apply_start_layout(&root, &opts2, window, cx);
            if matches!(opts2.source, SourceKind::Core) && !cfg!(feature = "e2e") {
                root.update(cx, |r, cx| r.sweep_variants(cx));
            }
            if opts2.prefs && opts2.open.is_empty() && !opts2.shell {
                root.update(cx, |r, cx| {
                    r.restore_start_layout(window, cx);
                    r.offer_restore(window, cx);
                    if matches!(opts2.source, SourceKind::Core) && !cfg!(feature = "e2e") {
                        r.offer_intro(window, cx);
                    }
                });
            }
            root
        });
        let opts3 = opts.clone();
        cx.spawn(async move |cx| match opened.await {
            Ok(handle) => {
                cx.background_executor().timer(std::time::Duration::from_millis(300)).await;
                let _ = handle.update(cx, |root, window, cx| apply_start_ui(root, &opts3, window, cx));
                #[cfg(feature = "e2e")]
                cx.update(|cx| crate::e2e::attach(handle, cx));
                let _handle: gpui::AnyWindowHandle = handle.into();
                if let Some(page) = opts3.overlay.as_deref().and_then(settings_page) {
                    let _ = handle.update(cx, |root, window, cx| root.open_settings_page(page, window, cx));
                }
                cx.update(|cx| shot(_handle, cx));
            }
            Err(e) => {
                eprintln!("orrery-win: window failed: {e}");
                cx.update(|cx| cx.quit());
            }
        })
        .detach();
        if !hide_on_close {
            cx.on_window_closed(|cx, _| {
                if cx.windows().is_empty() {
                    cx.quit();
                }
            })
            .detach();
        }
        cx.activate(true);
    });
}

fn settings_page(overlay: &str) -> Option<crate::features::settings::SettingsPage> {
    let rest = overlay.strip_prefix("settings")?;
    match rest.strip_prefix(':') {
        Some(p) => crate::features::settings::SettingsPage::parse(p),
        None if rest.is_empty() => Some(crate::features::settings::SettingsPage::General),
        None => None,
    }
}
