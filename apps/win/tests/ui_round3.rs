use gpui::{AppContext, TestAppContext, VisualTestContext};
use orrery_win::app::root::Root;
use orrery_win::boot::args::StartOpts;
use orrery_win::features::files::{FilesView, Viewer};
use orrery_win::features::workspace::layout::{TabKind, ToolTab};
use orrery_win::vm::fixture::FixtureSource;
use orrery_win::vm::launch::LaunchAgent;
use orrery_win::vm::model::VmModel;
use orrery_win::vm::notify::RecordingNotifier;
use orrery_win::vm::pane_input::DevPaneInput;
use orrery_win::vm::prefs_store;
use orrery_win::vm::services::Services;
use orrery_win::window::main_win::install_globals;
use std::sync::Arc;

const ORRERY: &str = "/Users/dev/work/orrery";

fn setup(cx: &mut TestAppContext) -> (gpui::Entity<Root>, Arc<RecordingNotifier>, &mut VisualTestContext) {
    cx.update(|cx| install_globals(&StartOpts { prefs: false, ..Default::default() }, false, cx));
    let vm = cx.new(|cx| VmModel::start(Box::new(FixtureSource::new()), false, cx));
    cx.run_until_parked();
    let notifier = Arc::new(RecordingNotifier::default());
    let mut services = Services::with_input(Arc::new(DevPaneInput::default()));
    services.notifier = notifier.clone();
    let (root, vcx) = cx.add_window_view(|window, cx| Root::new(vm, services, window, cx));
    vcx.run_until_parked();
    (root, notifier, vcx)
}

#[gpui::test]
fn launch_remembers_agent_and_model(cx: &mut TestAppContext) {
    let (root, _, cx) = setup(cx);
    root.update_in(cx, |r, window, cx| r.open_launcher(window, cx));
    let sheet = root.read_with(cx, |r, _| r.launcher().cloned().expect("sheet"));
    sheet.update(cx, |s, cx| {
        s.set_agent(LaunchAgent::Codex, cx);
        s.set_model("gpt-5", cx);
        s.set_agent(LaunchAgent::Shell, cx);
    });
    cx.simulate_keystrokes("enter");
    cx.run_until_parked();
    cx.update(|_, cx| {
        let p = prefs_store::get(cx);
        assert_eq!(p.last_agent, Some(LaunchAgent::Shell));
        assert_eq!(p.model_for(LaunchAgent::Codex), Some("gpt-5"));
    });
    root.update_in(cx, |r, window, cx| r.open_launcher(window, cx));
    let sheet = root.read_with(cx, |r, _| r.launcher().cloned().expect("sheet"));
    sheet.update(cx, |s, cx| {
        assert_eq!(s.model().agent, LaunchAgent::Shell);
        s.set_agent(LaunchAgent::Codex, cx);
        assert_eq!(s.model().model.as_deref(), Some("gpt-5"));
    });
}

#[gpui::test]
fn done_card_opens_changes_and_review_opens_codex_tab(cx: &mut TestAppContext) {
    let (root, _, cx) = setup(cx);
    root.update_in(cx, |r, window, cx| r.view_diff("t-log", window, cx));
    cx.run_until_parked();
    let ws = root.read_with(cx, |r, _| r.workspace().clone());
    ws.read_with(cx, |w, _| assert!(matches!(w.layout().active_tab().map(|t| &t.kind), Some(TabKind::Tool(ToolTab::Changes { repo })) if repo == ORRERY)));
    root.update_in(cx, |r, window, cx| r.review("t-log", window, cx));
    root.update_in(cx, |r, window, cx| r.review("t-crop", window, cx));
    cx.run_until_parked();
    ws.read_with(cx, |w, _| {
        let reviews = w.layout().groups.iter().flat_map(|g| &g.tabs).filter(|t| matches!(&t.kind, TabKind::Local(l) if l.review)).count();
        assert_eq!(reviews, 1);
        assert!(matches!(w.layout().active_tab().map(|t| &t.kind), Some(TabKind::Local(l)) if l.command.as_deref() == Some("codex review --uncommitted") && l.cwd.as_deref() == Some(ORRERY)));
    });
}

#[gpui::test]
fn file_link_opens_files_viewer_at_line(cx: &mut TestAppContext) {
    let (root, _, cx) = setup(cx);
    let ws = root.read_with(cx, |r, _| r.workspace().clone());
    ws.update_in(cx, |w, window, cx| w.open_file_link("src/rail/fold.rs", Some(48), Some(ORRERY), window, cx));
    cx.run_until_parked();
    let view = ws.read_with(cx, |w, _| w.active_tool().expect("files tab"));
    let files = view.downcast::<FilesView>().expect("files view");
    files.read_with(cx, |f, _| {
        assert_eq!(f.root(), ORRERY);
        assert_eq!(f.open_path().map(|p| p.replace('\\', "/")).as_deref(), Some("/Users/dev/work/orrery/src/rail/fold.rs"));
        assert_eq!(f.viewer(), &Viewer::Text);
        assert_eq!(f.target_line(), Some(47));
        assert_eq!(f.minimap_rows().len(), f.line_count());
        assert!(f.tree_rows().iter().any(|r| r.entry.path.replace('\\', "/").ends_with("/src") && r.expanded));
    });
    files.update(cx, |f, cx| f.set_query("toggle", cx));
    cx.run_until_parked();
    files.read_with(cx, |f, _| {
        assert_eq!(f.matches().matches.len(), 20);
        assert!(f.matches().current().is_some_and(|m| m.line >= 47));
        let mut lines: Vec<usize> = f.matches().matches.iter().map(|m| m.line).collect();
        lines.dedup();
        let marked = f.minimap_rows().iter().filter(|r| r.tone == orrery_win::ui::kit::MinimapTone::Match).count();
        assert_eq!(marked, lines.len());
    });
    files.update(cx, |f, cx| f.seek(3, cx));
    cx.run_until_parked();
    ws.update_in(cx, |w, window, cx| w.open_file_link("/Users/dev/work/orrery/README.md", None, Some(ORRERY), window, cx));
    cx.run_until_parked();
    ws.read_with(cx, |w, _| assert_eq!(w.layout().groups.iter().flat_map(|g| &g.tabs).filter(|t| matches!(t.kind, TabKind::Tool(_))).count(), 1));
}

#[gpui::test]
fn settings_change_theme_font_and_language(cx: &mut TestAppContext) {
    let (_, _, cx) = setup(cx);
    cx.update(|_, cx| {
        orrery_win::features::settings::apply_theme(orrery_win::ui::theme::ThemeId::Galaxy, cx);
        orrery_win::features::settings::step_term_size(2, cx);
        orrery_win::features::settings::apply_locale(ui_base::i18n::Locale::Vi, cx);
        let p = prefs_store::get(cx);
        assert_eq!(p.theme.as_deref(), Some("galaxy"));
        assert_eq!(p.locale.as_deref(), Some("vi"));
        assert_eq!(p.term_font, orrery_win::vm::prefs::FONT_DEFAULT + 2);
        assert_eq!(orrery_win::ui::fonts::term_size(cx), f32::from(orrery_win::vm::prefs::FONT_DEFAULT + 2));
        for _ in 0..40 {
            orrery_win::features::settings::step_term_size(1, cx);
        }
        assert_eq!(prefs_store::get(cx).term_font, orrery_win::vm::prefs::FONT_MAX);
    });
}

#[gpui::test]
fn group_resize_is_saved(cx: &mut TestAppContext) {
    let (root, _, cx) = setup(cx);
    let ws = root.read_with(cx, |r, _| r.workspace().clone());
    ws.update_in(cx, |w, window, cx| {
        w.open_session("t-rail", window, cx);
        w.open_session_split("t-review", window, cx);
    });
    ws.update(cx, |w, cx| w.set_saved_weights(vec![2.0, 1.0], cx));
    cx.run_until_parked();
    ws.read_with(cx, |w, _| assert_eq!(w.layout().weights(), [2.0, 1.0]));
    ws.update_in(cx, |w, window, cx| w.close_active(window, cx));
    ws.update_in(cx, |w, window, cx| w.open_session_split("t-review", window, cx));
    ws.read_with(cx, |w, _| assert_eq!(w.layout().weights(), [2.0, 1.0]));
}

#[gpui::test]
fn notifications_group_and_rate_limit_when_inactive(cx: &mut TestAppContext) {
    let (root, _, cx) = setup(cx);
    let vm = root.read_with(cx, |r, _| r.vm().clone());
    let notifier = Arc::new(RecordingNotifier::default());
    let mut hub = orrery_win::app::notify_hub::NotifyHub::new(notifier.clone());
    let mut flip = |status: &str, active: bool, cx: &mut VisualTestContext| {
        let status = status.to_owned();
        vm.update(cx, |m, cx| {
            let mut snap = m.state.to_snapshot();
            for t in snap.terminals.iter_mut() {
                t.status = status.clone();
            }
            m.apply_batch(vec![orrery_win::vm::source::SourceMsg::Events(vec![orrery_win::vm::dto::Event::Snapshot(Box::new(snap))])], cx);
        });
        cx.update(|_, cx| hub.observe(vm.read(cx), active, cx))
    };
    assert!(flip("working", false, cx).is_empty());
    assert!(flip("waiting", true, cx).is_empty());
    assert!(flip("working", false, cx).is_empty());
    let sent = flip("waiting", false, cx);
    assert_eq!(sent.len(), 3);
    assert_eq!(notifier.posted(), sent);
    assert!(sent.iter().all(|n| n.thread == "project:orrery" && n.id.starts_with("session:local/t-")));
    assert!(sent[0].title.starts_with("orrery: "));
    flip("working", false, cx);
    assert!(flip("waiting", false, cx).is_empty());
    cx.update(|_, cx| prefs_store::update(cx, |p| p.notifications = false));
    flip("working", false, cx);
    assert!(flip("error", false, cx).is_empty());
}
