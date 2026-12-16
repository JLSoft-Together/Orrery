use gpui::{AppContext, KeyContext, Keystroke, TestAppContext, VisualTestContext};
use orrery_win::app::commands::PaletteKind;
use orrery_win::app::keymap::bindings;
use orrery_win::app::root::Root;
use orrery_win::boot::args::StartOpts;
use orrery_win::features::palette::{Line, PaletteEvent, PaletteItem, PaletteView, Row, Scope, Section};
use orrery_win::ui::icons::Icon;
use orrery_win::ui::keymap::{Palette, PaletteTerm};
use orrery_win::vm::fixture::FixtureSource;
use orrery_win::vm::model::VmModel;
use orrery_win::window::main_win::install_globals;
use std::cell::RefCell;
use std::rc::Rc;

fn item(label: &str, section: Section) -> PaletteItem {
    PaletteItem { label: label.to_owned().into(), icon: Icon::Plus, hint: None, section, rank: 0 }
}

fn open(items: Vec<PaletteItem>, cx: &mut TestAppContext) -> (gpui::Entity<PaletteView>, Rc<RefCell<Vec<PaletteEvent>>>, &mut VisualTestContext) {
    cx.update(|cx| install_globals(&StartOpts { prefs: false, ..Default::default() }, false, cx));
    let (view, vcx) = cx.add_window_view(|_, cx| PaletteView::new(items, "x".into(), cx));
    let events = Rc::new(RefCell::new(Vec::new()));
    let sink = events.clone();
    vcx.update(|window, cx| {
        let h = gpui::Focusable::focus_handle(view.read(cx), cx);
        window.focus(&h, cx);
        cx.subscribe(&view, move |_, ev: &PaletteEvent, _| sink.borrow_mut().push(ev.clone())).detach();
    });
    vcx.run_until_parked();
    (view, events, vcx)
}

#[gpui::test]
fn typing_folds_vietnamese_marks_and_filters(cx: &mut TestAppContext) {
    let items = vec![item("Đăng nhập", Section::Commands), item("Cài đặt", Section::Commands), item("New terminal", Section::Commands)];
    let (view, _, cx) = open(items, cx);
    cx.simulate_input("dang");
    view.read_with(cx, |p, _| {
        assert_eq!(p.query(), "dang");
        assert_eq!(p.visible(), &[0]);
        assert_eq!(p.rows(), &[Row::Item(0)]);
    });
}

#[gpui::test]
fn tab_cycles_scope_and_counts_follow_the_query(cx: &mut TestAppContext) {
    let items = vec![item("New terminal", Section::Commands), item("Theme: Galaxy", Section::Commands), item("rail-session", Section::Sessions), item("orrery", Section::Projects)];
    let (view, _, cx) = open(items, cx);
    view.read_with(cx, |p, _| {
        assert_eq!(p.scope(), Scope::All);
        assert_eq!((p.count(Scope::Commands), p.count(Scope::Sessions), p.count(Scope::Projects)), (2, 1, 1));
    });
    cx.simulate_keystrokes("tab");
    view.read_with(cx, |p, _| {
        assert_eq!(p.scope(), Scope::Sessions);
        assert_eq!(p.rows().len(), 1);
    });
    cx.simulate_keystrokes("shift-tab shift-tab");
    view.read_with(cx, |p, _| assert_eq!(p.scope(), Scope::Projects));
    cx.simulate_input("e");
    view.read_with(cx, |p, _| assert_eq!(p.count(Scope::Commands), 2));
}

#[gpui::test]
fn prefixes_pick_scope_and_hash_lists_files(cx: &mut TestAppContext) {
    let (view, events, cx) = open(vec![item("New terminal", Section::Commands), item("rail", Section::Sessions)], cx);
    view.update(cx, |p, cx| p.set_files(vec!["src/main.rs".into(), "src/lib.rs".into()], false, cx));
    view.update(cx, |p, cx| p.set_query("#main", cx));
    view.read_with(cx, |p, _| {
        assert_eq!(p.scope(), Scope::Files);
        assert_eq!(p.rows(), &[Row::File(0)]);
    });
    view.update(cx, |p, cx| p.set_query("@", cx));
    view.read_with(cx, |p, _| assert_eq!((p.scope(), p.rows().len()), (Scope::Sessions, 1)));
    view.update(cx, |p, cx| p.set_query(";", cx));
    assert_eq!(events.borrow().last(), Some(&PaletteEvent::Prompts));
}

#[gpui::test]
fn arrows_move_selection_enter_picks_and_escape_dismisses(cx: &mut TestAppContext) {
    let items = vec![item("Alpha", Section::Commands), item("Beta", Section::Commands), item("Gamma", Section::Commands)];
    let (view, events, cx) = open(items, cx);
    cx.simulate_keystrokes("down down");
    view.read_with(cx, |p, _| assert_eq!(p.selected(), 2));
    cx.simulate_keystrokes("down");
    view.read_with(cx, |p, _| assert_eq!(p.selected(), 0));
    cx.simulate_keystrokes("up");
    view.read_with(cx, |p, _| assert_eq!(p.selected(), 2));
    cx.simulate_keystrokes("enter");
    assert_eq!(events.borrow().last(), Some(&PaletteEvent::Pick(2)));
    cx.simulate_keystrokes("escape");
    assert_eq!(events.borrow().last(), Some(&PaletteEvent::Dismiss));
}

#[gpui::test]
fn two_thousand_rows_stay_one_flat_virtual_list(cx: &mut TestAppContext) {
    let items: Vec<PaletteItem> = (0..2000).map(|i| item(&format!("Command {i}"), Section::Commands)).collect();
    let (view, _, cx) = open(items, cx);
    view.read_with(cx, |p, _| {
        assert_eq!(p.rows().len(), 6);
        assert!(matches!(p.lines()[0], Line::Header(Some(Section::Commands))));
    });
    view.update(cx, |p, cx| p.set_query(">", cx));
    cx.run_until_parked();
    view.read_with(cx, |p, _| {
        assert_eq!(p.rows().len(), 2000);
        assert_eq!(p.lines().len(), 2001);
    });
    cx.simulate_keystrokes("up");
    view.read_with(cx, |p, _| assert_eq!(p.selected(), 1999));
}

#[gpui::test]
fn more_row_switches_to_that_scope(cx: &mut TestAppContext) {
    let items: Vec<PaletteItem> = (0..8).map(|i| item(&format!("Command {i}"), Section::Commands)).collect();
    let (view, _, cx) = open(items, cx);
    let more = view.read_with(cx, |p, _| p.rows().iter().position(|r| matches!(r, Row::More(Section::Commands, 3))).expect("more"));
    view.update(cx, |p, cx| {
        p.select(more, cx);
        p.confirm(cx);
    });
    view.read_with(cx, |p, _| assert_eq!((p.scope(), p.rows().len()), (Scope::Commands, 8)));
}

#[gpui::test]
fn palette_chord_binds_outside_the_terminal_and_the_term_chord_inside(cx: &mut TestAppContext) {
    cx.update(|cx| {
        install_globals(&StartOpts { prefs: false, ..Default::default() }, false, cx);
        cx.bind_keys(bindings(&core_vm::shortcuts::Bindings::default(), false, cx));
        let km = cx.key_bindings();
        let root = KeyContext::parse("Orrery").expect("ctx");
        let term = KeyContext::parse("Terminal").expect("ctx");
        let pick = |key: &'static str, stack: &[KeyContext]| {
            let k = Keystroke::parse(key).expect("key");
            km.borrow().bindings_for_input(&[k], stack).0
        };
        let outside = pick("ctrl-k", std::slice::from_ref(&root));
        assert!(outside.iter().any(|b| b.action().partial_eq(&Palette)));
        let inside = pick("ctrl-k", &[root.clone(), term.clone()]);
        assert!(!inside.iter().any(|b| b.action().partial_eq(&Palette)));
        let chord = pick("ctrl-shift-k", &[root, term]);
        assert!(chord.iter().any(|b| b.action().partial_eq(&PaletteTerm)));
    });
}

#[gpui::test]
fn root_opens_palette_and_enter_runs_the_command(cx: &mut TestAppContext) {
    cx.update(|cx| install_globals(&StartOpts { prefs: false, ..Default::default() }, false, cx));
    let vm = cx.new(|cx| VmModel::start(Box::new(FixtureSource::new()), false, cx));
    cx.run_until_parked();
    let (root, cx) = cx.add_window_view(|window, cx| Root::new(vm, orrery_win::vm::services::Services::dev(true, false), window, cx));
    cx.run_until_parked();
    root.update_in(cx, |r, window, cx| r.open_palette(PaletteKind::Commands, window, cx));
    cx.run_until_parked();
    assert!(root.read_with(cx, |r, _| r.palette().is_some()));
    cx.simulate_input(">");
    cx.simulate_keystrokes("enter");
    cx.run_until_parked();
    assert!(root.read_with(cx, |r, _| r.palette().is_none()));
    root.update_in(cx, |r, window, cx| r.open_palette(PaletteKind::Commands, window, cx));
    cx.run_until_parked();
    cx.simulate_keystrokes("escape");
    cx.run_until_parked();
    assert!(root.read_with(cx, |r, _| r.palette().is_none()));
}

#[gpui::test]
fn sessions_follow_core_bucket_order_and_clear_resets_query(cx: &mut TestAppContext) {
    use orrery_win::vm::palette_rank::session_bucket;
    use orrery_win::vm::status::Status;
    let mk = |label: &str, st: Status| PaletteItem { rank: session_bucket(st), ..item(label, Section::Sessions) };
    let items = vec![mk("s-idle", Status::Idle), mk("s-done", Status::Done), mk("s-work", Status::Working), mk("s-err", Status::Error), mk("s-wait", Status::Waiting)];
    let (view, _, cx) = open(items, cx);
    view.read_with(cx, |p, _| assert_eq!(p.visible(), &[3, 4, 2, 1, 0]));
    view.update(cx, |p, cx| p.set_query("s-", cx));
    view.read_with(cx, |p, _| assert_eq!(p.query(), "s-"));
    view.update(cx, |p, cx| p.set_query("", cx));
    view.read_with(cx, |p, _| assert!(p.query().is_empty() && p.visible().len() == 5));
}
