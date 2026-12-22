#![cfg(windows)]

use super::rail_orca4_support;

use core_vm::motion::Mode;
use gpui::{AppContext, Bounds, Entity, Modifiers, MouseButton, Pixels, TestAppContext, VisualTestContext, point, px, size};
use orrery_win::app::commands::Command;
use orrery_win::app::root::{Page, Root};
use orrery_win::boot::args::StartOpts;
use orrery_win::features::workspace::SideTab;
use orrery_win::ui::motion;
use orrery_win::ui::theme::{ThemeId, set_theme};
use orrery_win::vm::fixture::FixtureSource;
use orrery_win::vm::model::VmModel;
use orrery_win::vm::pane_input::DevPaneInput;
use orrery_win::vm::prefs::RightSide;
use orrery_win::vm::prefs_store;
use orrery_win::vm::services::Services;
use orrery_win::window::main_win::install_globals;
use rail_orca4_support::{bounds, near, stage};
use std::sync::Arc;

const ORRERY: &str = "/Users/dev/work/orrery";
const OTHER: &str = "/Users/dev/work/other";

fn find(cx: &mut VisualTestContext, selector: &str) -> Option<Bounds<Pixels>> {
    let name: &'static str = Box::leak(selector.to_owned().into_boxed_str());
    cx.debug_bounds(name)
}

fn click(cx: &mut VisualTestContext, selector: &str) {
    let at = bounds(cx, selector).center();
    cx.simulate_click(at, Modifiers::none());
}

fn open(root: &Entity<Root>, cx: &mut VisualTestContext) {
    cx.update(|window, cx| {
        root.update(cx, |r, cx| {
            r.show_page(Page::Workspace, window, cx);
            let ws = r.workspace().clone();
            ws.update(cx, |w, cx| w.open_session("t-rail", window, cx));
        })
    });
    cx.run_until_parked();
}

fn saved(cx: &mut VisualTestContext) -> RightSide {
    cx.update(|_, cx| prefs_store::get(cx).side_right.clone())
}

fn side(root: &Entity<Root>, cx: &mut VisualTestContext) -> (bool, f32, SideTab, Option<String>, usize) {
    root.read_with(cx, |r, cx| {
        let s = r.side_right().read(cx);
        (s.is_open(), s.width(), s.tab(), s.root().map(str::to_owned), s.cached())
    })
}

fn resize(width: f32, cx: &mut VisualTestContext) {
    cx.simulate_resize(size(px(width), px(800.0)));
    cx.run_until_parked();
}

fn win_w(cx: &mut VisualTestContext) -> Pixels {
    cx.update(|w, _| w.viewport_size().width)
}

fn beside_the_card(width: f32, cx: &mut VisualTestContext) {
    let (card, bar, win) = (bounds(cx, "shell-card"), bounds(cx, "side-right"), win_w(cx));
    near("sidebar width", bar.size.width, width);
    near("sidebar sits right of the card", bar.left(), f32::from(card.right()));
    near("sidebar reaches the window edge", bar.right(), f32::from(win));
    near("sidebar column starts at the window top", bar.top(), 0.0);
    near("sidebar ends with the card", bar.bottom(), f32::from(card.bottom()));
    near("sidebar title row", bounds(cx, "side-right.title").size.height, 36.0);
    assert!(card.size.width >= px(319.5), "card {card:?} narrower than its min");
    near("strip", bounds(cx, "side-right.head").size.height, 40.0);
    near("tab", bounds(cx, "side-right.tab.changes").size.height, 28.0);
}

fn closed(cx: &mut VisualTestContext) {
    assert!(find(cx, "side-right").is_none(), "sidebar still on screen");
    near("card keeps its right inset", win_w(cx) - bounds(cx, "shell-card").right(), 6.0);
}

#[gpui::test]
fn ctrl_alt_b_and_the_palette_command_open_and_close_the_sidebar_while_ctrl_b_stays_for_the_terminal(cx: &mut TestAppContext) {
    let (root, cx) = stage(ThemeId::NeutralDark, Mode::Off, cx);
    open(&root, cx);
    closed(cx);
    cx.simulate_keystrokes("ctrl-b");
    cx.run_until_parked();
    closed(cx);
    cx.simulate_keystrokes("ctrl-alt-b");
    cx.run_until_parked();
    beside_the_card(350.0, cx);
    assert!(saved(cx).open);
    cx.simulate_keystrokes("ctrl-alt-b");
    cx.run_until_parked();
    closed(cx);
    assert!(!saved(cx).open);
    root.update_in(cx, |r, window, cx| r.run(Command::SideRight, window, cx));
    cx.run_until_parked();
    beside_the_card(350.0, cx);
}

#[gpui::test]
fn the_titlebar_toggle_and_the_close_button_work(cx: &mut TestAppContext) {
    let (root, cx) = stage(ThemeId::NeutralLight, Mode::Off, cx);
    open(&root, cx);
    click(cx, "titlebar.side-right");
    cx.run_until_parked();
    beside_the_card(350.0, cx);
    click(cx, "side-right.close");
    cx.run_until_parked();
    closed(cx);
    assert!(!side(&root, cx).0);
}

#[gpui::test]
fn dragging_the_edge_resizes_saves_and_a_double_click_resets(cx: &mut TestAppContext) {
    let (root, cx) = stage(ThemeId::NeutralDark, Mode::Off, cx);
    open(&root, cx);
    cx.simulate_keystrokes("ctrl-alt-b");
    cx.run_until_parked();
    let start = bounds(cx, "side-right.handle").center();
    cx.simulate_mouse_down(start, MouseButton::Left, Modifiers::none());
    for step in 1..=10 {
        cx.simulate_mouse_move(point(start.x - px(10.0 * step as f32), start.y), MouseButton::Left, Modifiers::none());
    }
    cx.simulate_mouse_up(point(start.x - px(100.0), start.y), MouseButton::Left, Modifiers::none());
    cx.run_until_parked();
    let want = f32::from(win_w(cx) - (start.x - px(100.0)));
    assert!((want - 450.0).abs() <= 1.0, "{want}");
    beside_the_card(want, cx);
    assert_eq!(saved(cx).width, Some(want));
    let far = bounds(cx, "side-right.handle").center();
    cx.simulate_mouse_down(far, MouseButton::Left, Modifiers::none());
    cx.simulate_mouse_move(point(px(10.0), far.y), MouseButton::Left, Modifiers::none());
    cx.simulate_mouse_move(point(px(5.0), far.y), MouseButton::Left, Modifiers::none());
    cx.simulate_mouse_up(point(px(5.0), far.y), MouseButton::Left, Modifiers::none());
    cx.run_until_parked();
    let room = f32::from(win_w(cx)) - 40.0 - 280.0 - 320.0;
    beside_the_card(room, cx);
    click(cx, "side-right.handle");
    let h = bounds(cx, "side-right.handle").center();
    cx.simulate_event(gpui::MouseDownEvent { position: h, modifiers: Modifiers::none(), button: MouseButton::Left, click_count: 2, first_mouse: false });
    cx.simulate_event(gpui::MouseUpEvent { position: h, modifiers: Modifiers::none(), button: MouseButton::Left, click_count: 2 });
    cx.run_until_parked();
    beside_the_card(350.0, cx);
    assert_eq!(side(&root, cx).1, 350.0);
}

#[gpui::test]
fn tabs_switch_the_reused_view_and_the_choice_is_saved(cx: &mut TestAppContext) {
    let (root, cx) = stage(ThemeId::NeutralDark, Mode::Off, cx);
    open(&root, cx);
    cx.simulate_keystrokes("ctrl-alt-b");
    cx.run_until_parked();
    assert_eq!(side(&root, cx).2, SideTab::Changes);
    assert_eq!(side(&root, cx).4, 1, "the Changes view is built for the focused project");
    for (sel, tab, id) in [("side-right.tab.files", SideTab::Files, "files"), ("side-right.tab.log", SideTab::Log, "log")] {
        click(cx, sel);
        cx.run_until_parked();
        assert_eq!(side(&root, cx).2, tab);
        assert_eq!(saved(cx).tab.as_deref(), Some(id));
        assert!(find(cx, "side-right.empty").is_none());
    }
    assert_eq!(side(&root, cx).4, 3);
    click(cx, "side-right.tab.changes");
    cx.run_until_parked();
    assert_eq!(side(&root, cx).4, 3, "going back reuses the cached view");
    root.update_in(cx, |r, window, cx| r.run(Command::Files, window, cx));
    cx.run_until_parked();
    let tabs = root.read_with(cx, |r, cx| r.workspace().read(cx).layout().groups[0].tabs.len());
    assert_eq!(tabs, 2, "Files of this project still opens a tool tab");
    assert!(find(cx, "side-right").is_some());
}

#[gpui::test]
fn the_sidebar_follows_the_project_of_the_focused_pane(cx: &mut TestAppContext) {
    let (root, cx) = stage(ThemeId::NeutralDark, Mode::Off, cx);
    open(&root, cx);
    cx.simulate_keystrokes("ctrl-alt-b");
    cx.run_until_parked();
    assert_eq!(side(&root, cx).3.as_deref(), Some(ORRERY));
    cx.update(|window, cx| {
        root.update(cx, |r, cx| {
            let ws = r.workspace().clone();
            ws.update(cx, |w, cx| w.open_file_right(OTHER, &format!("{OTHER}/README.md"), None, window, cx));
        })
    });
    cx.run_until_parked();
    assert_eq!(side(&root, cx).3.as_deref(), Some(OTHER));
    click(cx, "ws.tab.0.0");
    cx.run_until_parked();
    assert_eq!(side(&root, cx).3.as_deref(), Some(ORRERY));
    assert_eq!(side(&root, cx).4, 2, "one view per project");
}

#[gpui::test]
fn a_narrow_window_hides_the_sidebar_before_the_card_gets_too_small(cx: &mut TestAppContext) {
    let (root, cx) = stage(ThemeId::NeutralDark, Mode::Off, cx);
    open(&root, cx);
    cx.simulate_keystrokes("ctrl-alt-b");
    cx.run_until_parked();
    resize(900.0, cx);
    beside_the_card(260.0, cx);
    resize(860.0, cx);
    beside_the_card(220.0, cx);
    resize(800.0, cx);
    closed(cx);
    assert!(side(&root, cx).0, "a narrow window hides the sidebar but keeps it open");
    resize(1280.0, cx);
    beside_the_card(350.0, cx);
    assert_eq!(saved(cx).width, Some(350.0));
}

#[gpui::test]
fn other_pages_do_not_show_the_sidebar(cx: &mut TestAppContext) {
    let (root, cx) = stage(ThemeId::NeutralDark, Mode::Off, cx);
    open(&root, cx);
    cx.simulate_keystrokes("ctrl-alt-b");
    cx.run_until_parked();
    root.update_in(cx, |r, window, cx| r.show_page(Page::Inbox, window, cx));
    cx.run_until_parked();
    assert!(find(cx, "side-right").is_none());
    assert!(find(cx, "titlebar.side-right").is_none());
    root.update_in(cx, |r, window, cx| r.run(Command::SideRight, window, cx));
    cx.run_until_parked();
    assert_eq!(root.read_with(cx, |r, _| r.page()), Page::Workspace);
    beside_the_card(350.0, cx);
}

#[gpui::test]
fn a_new_window_restores_the_saved_sidebar(cx: &mut TestAppContext) {
    cx.update(|cx| {
        install_globals(&StartOpts { prefs: false, ..Default::default() }, false, cx);
        set_theme(ThemeId::NeutralDark, cx);
        motion::install(Some(Mode::Off.as_str()), false, cx);
        prefs_store::update(cx, |p| p.side_right = RightSide { open: true, width: Some(300.0), tab: Some("log".into()) });
    });
    let vm = cx.new(|cx| VmModel::start(Box::new(FixtureSource::new()), false, cx));
    cx.run_until_parked();
    let services = Services::with_input(Arc::new(DevPaneInput::default()));
    let (root, cx) = cx.add_window_view(|window, cx| Root::new(vm, services, window, cx));
    cx.simulate_resize(size(px(1280.0), px(800.0)));
    cx.run_until_parked();
    open(&root, cx);
    beside_the_card(300.0, cx);
    assert_eq!(side(&root, cx).2, SideTab::Log);
}
