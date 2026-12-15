use gpui::{AppContext, TestAppContext, VisualTestContext};
use orrery_win::app::commands::PaletteKind;
use orrery_win::app::keymap::{Inbox, Jump};
use orrery_win::app::root::{Page, Root};
use orrery_win::boot::args::StartOpts;
use orrery_win::features::workspace::layout::TabKind;
use orrery_win::term::TerminalView;
use orrery_win::ui::kit::TextInput;
use orrery_win::vm::fixture::FixtureSource;
use orrery_win::vm::fixture_peers;
use orrery_win::vm::model::VmModel;
use orrery_win::vm::pane_input::DevPaneInput;
use orrery_win::window::main_win::install_globals;
use std::sync::Arc;

fn setup(cx: &mut TestAppContext) -> (gpui::Entity<Root>, Arc<DevPaneInput>, &mut VisualTestContext) {
    cx.update(|cx| install_globals(&StartOpts { prefs: false, ..Default::default() }, false, cx));
    let vm = cx.new(|cx| VmModel::start(Box::new(FixtureSource::new()), false, cx));
    cx.run_until_parked();
    vm.update(cx, |m, cx| {
        let now = jiff::Timestamp::now();
        m.set_machines(fixture_peers::peers(now), fixture_peers::local_questions(), cx);
    });
    let input = Arc::new(DevPaneInput::default());
    let pane: Arc<dyn orrery_win::vm::pane_input::PaneInput> = input.clone();
    let (root, vcx) = cx.add_window_view(|window, cx| Root::new(vm, orrery_win::vm::services::Services::with_input(pane), window, cx));
    vcx.run_until_parked();
    (root, input, vcx)
}

#[gpui::test]
fn inbox_answers_only_on_click(cx: &mut TestAppContext) {
    let (root, input, cx) = setup(cx);
    cx.dispatch_action(Inbox);
    cx.run_until_parked();
    let inbox = root.read_with(cx, |r, _| {
        assert_eq!(r.page(), Page::Inbox);
        r.inbox().cloned().expect("inbox view")
    });
    let card = inbox.read_with(cx, |i, _| {
        assert_eq!(i.groups().len(), 4);
        i.groups().iter().flat_map(|g| &g.cards).find(|c| c.session.id == "t-review").cloned().expect("permission card")
    });
    cx.run_until_parked();
    assert!(input.sent().is_empty());
    inbox.update(cx, |i, cx| i.answer(&card.id, "1", cx));
    inbox.update(cx, |i, cx| i.answer(&card.id, "1", cx));
    cx.run_until_parked();
    assert_eq!(input.sent(), ["local/t-review=1"]);
}

#[gpui::test]
fn jump_palette_opens_remote_session(cx: &mut TestAppContext) {
    let (root, _, cx) = setup(cx);
    cx.dispatch_action(Jump);
    cx.run_until_parked();
    let palette = root.read_with(cx, |r, _| {
        assert_eq!(r.palette_kind(), Some(PaletteKind::Jump));
        r.palette().cloned().expect("palette")
    });
    palette.update(cx, |p, cx| p.set_query("crop", cx));
    cx.run_until_parked();
    palette.read_with(cx, |p, _| assert!(!p.visible().is_empty()));
    palette.update(cx, |p, cx| p.confirm(cx));
    cx.run_until_parked();
    root.read_with(cx, |r, cx| {
        assert!(r.palette().is_none());
        let ws = r.workspace().read(cx);
        assert_eq!(ws.active_session().as_deref(), Some("t-crop"));
    });
}

#[gpui::test]
fn palette_input_takes_ime_composition(cx: &mut TestAppContext) {
    let (root, _, cx) = setup(cx);
    root.update_in(cx, |r, window, cx| r.open_palette(PaletteKind::Commands, window, cx));
    cx.run_until_parked();
    let palette = root.read_with(cx, |r, _| r.palette().cloned().expect("palette"));
    let input: gpui::Entity<TextInput> = cx.new(|cx| TextInput::new("x".into(), None, cx));
    cx.update(|window, cx| {
        input.update(cx, |i, cx| {
            use gpui::EntityInputHandler;
            i.replace_text_in_range(None, "ti", window, cx);
            i.replace_and_mark_text_in_range(None, "ê", None, window, cx);
            assert_eq!(i.marked_text_range(window, cx), Some(2..3));
            i.replace_text_in_range(None, "ế", window, cx);
        })
    });
    input.read_with(cx, |i, _| assert_eq!(i.text(), "tiế"));
    cx.simulate_input("theme");
    palette.read_with(cx, |p, _| {
        assert_eq!(p.query(), "theme");
        assert!(p.visible().len() >= 3);
    });
}

#[gpui::test]
fn new_session_sheet_launches_local_shell(cx: &mut TestAppContext) {
    let (root, _, cx) = setup(cx);
    root.update_in(cx, |r, window, cx| r.open_launcher(window, cx));
    cx.run_until_parked();
    let sheet = root.read_with(cx, |r, _| r.launcher().cloned().expect("sheet"));
    sheet.read_with(cx, |s, _| {
        assert_eq!(s.model().machines.len(), 3);
        assert_eq!(s.model().machine_id, "local");
    });
    sheet.update(cx, |s, cx| s.select_machine("win-pc", cx));
    sheet.update(cx, |s, cx| s.set_agent(orrery_win::vm::launch::LaunchAgent::Shell, cx));
    sheet.read_with(cx, |s, _| assert_eq!(s.model().machine_id, "local"));
    cx.simulate_keystrokes("enter");
    cx.run_until_parked();
    root.read_with(cx, |r, cx| {
        assert!(r.launcher().is_none());
        let ws = r.workspace().read(cx);
        assert!(matches!(ws.layout().active_tab().map(|t| &t.kind), Some(TabKind::Local(l)) if l.agent == orrery_win::vm::launch::LaunchAgent::Shell));
    });
}

#[gpui::test]
fn terminal_copy_and_find(cx: &mut TestAppContext) {
    let (_, _, cx) = setup(cx);
    let term = cx.new(|cx| TerminalView::screen("alpha beta\r\nfind me here\r\nbeta again", cx));
    term.update(cx, |t, cx| {
        let s = t.session().cloned().expect("session");
        {
            let mut m = s.model();
            let sel = alacritty_terminal::selection::Selection::new(
                alacritty_terminal::selection::SelectionType::Semantic,
                alacritty_terminal::index::Point::new(alacritty_terminal::index::Line(1), alacritty_terminal::index::Column(0)),
                alacritty_terminal::index::Side::Left,
            );
            m.term_mut().selection = Some(sel);
        }
        assert_eq!(t.copy(cx).as_deref(), Some("find"));
        t.search("beta", cx);
        assert_eq!(t.find_state().hits.len(), 2);
        assert_eq!(t.find_state().current().map(|h| h.col), Some(0));
    });
    let clip = cx.read_from_clipboard().and_then(|c| c.text());
    assert_eq!(clip.as_deref(), Some("find"));
}
