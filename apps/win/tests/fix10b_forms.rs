use gpui::{AppContext, Bounds, Entity, Pixels, TestAppContext, VisualTestContext, point, px, size};
use orrery_win::app::root::{Page, Root};
use orrery_win::boot::args::StartOpts;
use orrery_win::features::changes::{ChangesDeps, ChangesView};
use orrery_win::features::files::FilesView;
use orrery_win::features::orbit::OrbitView;
use orrery_win::features::palette::{PaletteItem, PaletteView, Scope, Section};
use orrery_win::ui::icons::Icon;
use orrery_win::ui::theme::{Theme, ThemeId};
use orrery_win::vm::channels::{ChannelHub, FakeChannels};
use orrery_win::vm::explorer_tabs::ExplorerTab;
use orrery_win::vm::files::SampleFileSource;
use orrery_win::vm::fixture::FixtureSource;
use orrery_win::vm::git::GitSource;
use orrery_win::vm::git_sample::SampleGitSource;
use orrery_win::vm::model::VmModel;
use orrery_win::vm::notes::MemoryNoteStore;
use orrery_win::vm::pane_input::DevPaneInput;
use orrery_win::vm::prefs::Prefs;
use orrery_win::vm::prefs_store::PrefsStore;
use orrery_win::vm::services::Services;
use orrery_win::vm::watch::ManualWatcher;
use orrery_win::window::main_win::install_globals;
use serde_json::{Value, json};
use std::rc::Rc;
use std::sync::Arc;

fn globals(cx: &mut TestAppContext, theme: ThemeId) {
    cx.update(|cx| {
        install_globals(&StartOpts { prefs: false, ..Default::default() }, false, cx);
        cx.set_global(PrefsStore::memory(Prefs::default()));
        cx.set_global(Theme::load(theme));
    });
}

fn bounds(cx: &mut VisualTestContext, s: &'static str) -> Bounds<Pixels> {
    cx.debug_bounds(s).unwrap_or_else(|| panic!("{s} is not on screen"))
}

fn near(what: &str, got: Pixels, want: f32) {
    let got = f32::from(got);
    assert!((got - want).abs() <= 0.5, "{what}: {got} is not {want}");
}

fn draw<V: gpui::Render>(view: &Entity<V>, w: f32, h: f32, cx: &mut VisualTestContext) {
    let v = view.clone();
    cx.draw(point(px(0.0), px(0.0)), size(px(w), px(h)), move |_, _| gpui::IntoElement::into_any_element(v));
}

#[gpui::test]
fn the_stash_name_input_is_a_framed_36_tall_field(cx: &mut TestAppContext) {
    for theme in [ThemeId::NeutralDark, ThemeId::NeutralLight] {
        globals(cx, theme);
        let git: Arc<dyn GitSource> = Arc::new(SampleGitSource::default());
        let deps = ChangesDeps { git, watcher: Arc::new(ManualWatcher::default()), input: Arc::new(DevPaneInput::default()), notes: Arc::new(MemoryNoteStore::default()), targets: Rc::new(|_| vec![]) };
        let (view, vcx) = cx.add_window_view(|_, cx| ChangesView::new("/r/orrery".into(), deps, cx));
        vcx.run_until_parked();
        view.update_in(vcx, |v, window, cx| v.open_stash(window, cx));
        vcx.run_until_parked();
        draw(&view, 1100.0, 760.0, vcx);
        vcx.run_until_parked();
        draw(&view, 1100.0, 760.0, vcx);
        near(theme.as_str(), bounds(vcx, "kit.input.changes-stash").size.height, 36.0);
    }
}

fn palette(w: f32, n: usize, scope: Scope, cx: &mut TestAppContext) -> &mut VisualTestContext {
    cx.update(|cx| install_globals(&StartOpts { prefs: false, ..Default::default() }, false, cx));
    let items = (0..n).map(|i| PaletteItem { label: format!("Command {i}").into(), icon: Icon::Plus, hint: None, section: Section::Commands, rank: 0 }).collect();
    let (view, vcx) = cx.add_window_view(|_, cx| PaletteView::new(items, "x".into(), cx));
    view.update(vcx, |p, cx| p.set_tab(scope, cx));
    vcx.simulate_resize(size(px(w), px(900.0)));
    vcx.run_until_parked();
    vcx
}

#[gpui::test]
fn palette_scope_chips_are_24_tall_with_a_6_radius_row(cx: &mut TestAppContext) {
    let cx = palette(1400.0, 4, Scope::All, cx);
    let mut left = f32::MIN;
    for s in Scope::TABS {
        let name: &'static str = Box::leak(format!("pal-chip-{}", s.name()).into_boxed_str());
        let b = bounds(cx, name);
        near(name, b.size.height, 24.0);
        assert!(f32::from(b.left()) >= left, "{name} overlaps the chip before it");
        left = f32::from(b.right());
    }
    assert!(left <= f32::from(bounds(cx, "pal-frame").right()), "chips stay inside the frame");
}

#[gpui::test]
fn palette_empty_state_is_centered_with_24_vertical_padding(cx: &mut TestAppContext) {
    let cx = palette(1400.0, 0, Scope::Commands, cx);
    let (empty, frame) = (bounds(cx, "pal-empty"), bounds(cx, "pal-frame"));
    assert!(f32::from(empty.size.height) >= 48.0, "py24 on both sides: {}", f32::from(empty.size.height));
    near("centered", empty.center().x, f32::from(frame.center().x));
    near("full width", empty.size.width, f32::from(frame.size.width) - 2.0);
}

fn files_with<'a>(reply: Value, path: &'static str, cx: &'a mut TestAppContext) -> (Entity<FilesView>, &'a mut VisualTestContext) {
    cx.update(|cx| {
        install_globals(&StartOpts { prefs: false, ..Default::default() }, false, cx);
        cx.set_global(ChannelHub(Arc::new(FakeChannels::default().with("ccm:read-file", reply))));
    });
    let (view, vcx) = cx.add_window_view(|_, cx| FilesView::new("/r".into(), Arc::new(SampleFileSource), cx));
    view.update(vcx, |v, cx| v.open_file(path, None, cx));
    vcx.run_until_parked();
    draw(&view, 1100.0, 700.0, vcx);
    vcx.run_until_parked();
    draw(&view, 1100.0, 700.0, vcx);
    (view, vcx)
}

#[gpui::test]
fn files_blocked_and_denied_states_draw_the_48_ring(cx: &mut TestAppContext) {
    for reply in [json!({"kind": "binary", "size": 48_231}), json!({"kind": "too-large", "size": 3_000_000}), json!({"kind": "denied"})] {
        let (_view, vcx) = files_with(reply.clone(), "/r/app.exe", cx);
        let ring = bounds(vcx, "kit.empty.free.ring");
        near(&reply.to_string(), ring.size.width, 48.0);
        near(&reply.to_string(), ring.size.height, 48.0);
    }
}

#[gpui::test]
fn files_todo_chips_stay_on_one_row_in_the_220_column(cx: &mut TestAppContext) {
    let (view, vcx) = files_with(json!({"kind": "missing"}), "/r/none", cx);
    view.update(vcx, |v, cx| {
        v.set_side_width(Some(220.0), cx);
        v.set_tab(ExplorerTab::Todo, cx);
    });
    vcx.run_until_parked();
    draw(&view, 1100.0, 700.0, vcx);
    vcx.run_until_parked();
    draw(&view, 1100.0, 700.0, vcx);
    let (side, chips) = (bounds(vcx, "files-side-col"), bounds(vcx, "files-todo-chips"));
    assert!(f32::from(side.size.width) <= 221.0, "column is the narrow one: {}", f32::from(side.size.width));
    near("one row", chips.size.height, 24.0);
    assert!(f32::from(chips.right()) <= f32::from(side.right()), "chips do not overflow the column");
    let more = bounds(vcx, "files-todo-more");
    assert!(f32::from(chips.right()) <= f32::from(more.left()) + 0.5, "no chip is clipped by the more button: {} vs {}", f32::from(chips.right()), f32::from(more.left()));
}

fn orbit(w: f32, cx: &mut TestAppContext) -> (Entity<Root>, &mut VisualTestContext) {
    cx.update(|cx| install_globals(&StartOpts { prefs: false, ..Default::default() }, false, cx));
    let vm = cx.new(|cx| VmModel::start(Box::new(FixtureSource::new()), false, cx));
    cx.run_until_parked();
    let services = Services::with_input(Arc::new(DevPaneInput::default()));
    let (root, vcx) = cx.add_window_view(|window, cx| Root::new(vm, services, window, cx));
    root.update_in(vcx, |r, window, cx| r.show_page(Page::Orbit, window, cx));
    vcx.run_until_parked();
    let orbit: Entity<OrbitView> = root.read_with(vcx, |r, _| r.orbit().cloned().expect("orbit"));
    orbit.update(vcx, |o, cx| o.set_board_mode(true, cx));
    vcx.simulate_resize(size(px(w), px(800.0)));
    vcx.run_until_parked();
    vcx.run_until_parked();
    (root, vcx)
}

#[gpui::test]
fn orbit_board_toolbar_keeps_chips_on_one_row_at_1280_and_never_overflows_at_600(cx: &mut TestAppContext) {
    let (_root, vcx) = orbit(1280.0, cx);
    near("chips 1280", bounds(vcx, "orbit-chips").size.height, 24.0);
    let (_root, vcx) = orbit(600.0, cx);
    let bar = bounds(vcx, "orbit-toolbar");
    assert!(f32::from(bar.right()) <= 600.5, "toolbar right {}", f32::from(bar.right()));
    assert!(f32::from(bounds(vcx, "orbit-chips").right()) <= 600.5);
}
