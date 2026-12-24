use gpui::{AppContext, Bounds, Modifiers, MouseButton, MouseDownEvent, MouseUpEvent, Pixels, TestAppContext, VisualTestContext};
use orrery_win::app::root::Root;
use orrery_win::boot::args::StartOpts;
use orrery_win::features::rail::rows::RowKind;
use orrery_win::vm::fixture::FixtureSource;
use orrery_win::vm::model::VmModel;
use orrery_win::vm::pane_input::DevPaneInput;
use orrery_win::vm::services::Services;
use orrery_win::window::main_win::install_globals;
use std::sync::Arc;

fn setup(cx: &mut TestAppContext) -> (gpui::Entity<Root>, &mut VisualTestContext) {
    cx.update(|cx| install_globals(&StartOpts { prefs: false, ..Default::default() }, false, cx));
    let vm = cx.new(|cx| VmModel::start(Box::new(FixtureSource::new()), false, cx));
    cx.run_until_parked();
    let services = Services::with_input(Arc::new(DevPaneInput::default()));
    let (root, vcx) = cx.add_window_view(|window, cx| Root::new(vm, services, window, cx));
    vcx.run_until_parked();
    (root, vcx)
}

fn bounds(cx: &mut VisualTestContext, sel: String) -> Option<Bounds<Pixels>> {
    cx.debug_bounds(Box::leak(sel.into_boxed_str()))
}

fn right_click(cx: &mut VisualTestContext, key: &str) {
    let at = bounds(cx, format!("rail.row.{key}")).expect("row on screen").center();
    cx.simulate_mouse_move(at, None, Modifiers::default());
    cx.simulate_event(MouseDownEvent { button: MouseButton::Right, position: at, modifiers: Modifiers::default(), click_count: 1, first_mouse: false });
    cx.simulate_event(MouseUpEvent { button: MouseButton::Right, position: at, modifiers: Modifiers::default(), click_count: 1 });
    cx.run_until_parked();
}

fn first_key(root: &gpui::Entity<Root>, cx: &mut VisualTestContext, want: fn(&RowKind) -> bool) -> String {
    root.read_with(cx, |r, cx| r.rail().read(cx).rows().iter().find(|x| want(&x.kind)).map(|x| x.key.clone())).expect("row of that kind")
}

#[gpui::test]
fn right_click_shows_the_session_menu(cx: &mut TestAppContext) {
    let (root, cx) = setup(cx);
    let key = first_key(&root, cx, |k| matches!(k, RowKind::Session { .. }));
    right_click(cx, &key);
    assert!(root.read_with(cx, |r, cx| r.rail().read(cx).menu_row().is_some()), "menu state");
    bounds(cx, "kit.floating".into()).expect("menu drawn");
}

#[gpui::test]
fn right_click_shows_the_project_menu(cx: &mut TestAppContext) {
    let (root, cx) = setup(cx);
    let key = first_key(&root, cx, |k| matches!(k, RowKind::Project { .. }));
    right_click(cx, &key);
    assert!(root.read_with(cx, |r, cx| r.rail().read(cx).project_menu_row().is_some()), "menu state");
    bounds(cx, "kit.floating".into()).expect("menu drawn");
}

#[gpui::test]
fn right_click_shows_the_machine_and_branch_menus(cx: &mut TestAppContext) {
    let (root, cx) = setup(cx);
    let keys: Vec<String> = root.read_with(cx, |r, cx| {
        let kinds: [fn(&RowKind) -> bool; 2] = [|k| matches!(k, RowKind::Machine { .. }), |k| matches!(k, RowKind::Worktree { .. })];
        kinds.iter().filter_map(|w| r.rail().read(cx).rows().iter().find(|x| w(&x.kind)).map(|x| x.key.clone())).collect()
    });
    assert_eq!(keys.len(), 2, "{keys:?}");
    for key in keys {
        right_click(cx, &key);
        assert!(bounds(cx, "kit.floating".into()).is_some(), "menu of {key}");
        cx.simulate_keystrokes("escape");
        cx.run_until_parked();
    }
}

#[gpui::test]
fn a_click_in_the_workspace_closes_the_menu(cx: &mut TestAppContext) {
    let (root, cx) = setup(cx);
    for want in [(|k| matches!(k, RowKind::Session { .. })) as fn(&RowKind) -> bool, |k| matches!(k, RowKind::Project { .. })] {
        let key = first_key(&root, cx, want);
        right_click(cx, &key);
        let menu = bounds(cx, "kit.floating".into()).expect("menu drawn");
        let view = cx.update(|window, _| window.viewport_size());
        let at = gpui::point(view.width * 0.6, view.height * 0.6);
        assert!(!menu.contains(&at));
        cx.simulate_mouse_move(at, None, Modifiers::default());
        cx.simulate_mouse_down(at, MouseButton::Left, Modifiers::default());
        cx.simulate_mouse_up(at, MouseButton::Left, Modifiers::default());
        cx.run_until_parked();
        assert!(root.read_with(cx, |r, cx| r.rail().read(cx).menu_row().is_none() && r.rail().read(cx).project_menu_row().is_none()), "menu of {key} still open");
    }
}
