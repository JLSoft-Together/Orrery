#![allow(dead_code)]

use core_vm::motion::Mode;
use gpui::{AppContext, Bounds, Entity, Pixels, TestAppContext, VisualTestContext, px, size};
use orrery_win::app::root::Root;
use orrery_win::boot::args::StartOpts;
use orrery_win::features::rail::RailView;
use orrery_win::features::rail::rows::RowKind;
use orrery_win::ui::motion;
use orrery_win::ui::theme::{ThemeId, set_theme};
use orrery_win::vm::dto::Event;
use orrery_win::vm::fixture::FixtureSource;
use orrery_win::vm::fixture_orbit::load;
use orrery_win::vm::model::VmModel;
use orrery_win::vm::pane_input::DevPaneInput;
use orrery_win::vm::services::Services;
use orrery_win::vm::source::SourceMsg;
use orrery_win::window::main_win::install_globals;
use std::sync::Arc;

fn globals(theme: ThemeId, mode: Mode, cx: &mut TestAppContext) {
    cx.update(|cx| {
        install_globals(&StartOpts { prefs: false, ..Default::default() }, false, cx);
        set_theme(theme, cx);
        motion::install(Some(mode.as_str()), false, cx);
        motion::set_visible(true);
    });
}

fn open(vm: Entity<VmModel>, cx: &mut TestAppContext) -> (Entity<Root>, &mut VisualTestContext) {
    cx.run_until_parked();
    let services = Services::with_input(Arc::new(DevPaneInput::default()));
    let (root, vcx) = cx.add_window_view(|window, cx| Root::new(vm, services, window, cx));
    vcx.simulate_resize(size(px(1280.0), px(800.0)));
    vcx.run_until_parked();
    (root, vcx)
}

pub fn stage(theme: ThemeId, mode: Mode, cx: &mut TestAppContext) -> (Entity<Root>, &mut VisualTestContext) {
    globals(theme, mode, cx);
    let vm = cx.new(|cx| VmModel::start(Box::new(FixtureSource::new()), false, cx));
    open(vm, cx)
}

pub fn loaded(sessions: usize, agents: usize, mode: Mode, cx: &mut TestAppContext) -> (Entity<Root>, &mut VisualTestContext) {
    globals(ThemeId::NeutralDark, mode, cx);
    let vm = cx.new(|_| VmModel::empty());
    let (snap, spans) = load(jiff::Timestamp::now(), sessions, agents);
    vm.update(cx, |m, cx| m.apply_batch(vec![SourceMsg::Events(vec![Event::Snapshot(Box::new(snap)), Event::ToolSpans(spans)])], cx));
    open(vm, cx)
}

pub fn rail_of(root: &Entity<Root>, cx: &mut VisualTestContext) -> Entity<RailView> {
    root.read_with(cx, |r, _| r.rail().clone())
}

pub fn key_of(rail: &Entity<RailView>, cx: &mut VisualTestContext, pick: impl Fn(&RowKind) -> bool) -> String {
    rail.read_with(cx, |r, _| r.rows().iter().find(|x| pick(&x.kind)).map(|x| x.key.clone())).expect("row")
}

pub fn bounds(cx: &mut VisualTestContext, selector: &str) -> Bounds<Pixels> {
    let name: &'static str = Box::leak(selector.to_owned().into_boxed_str());
    cx.debug_bounds(name).unwrap_or_else(|| panic!("{selector} is not on screen"))
}

pub fn row(cx: &mut VisualTestContext, key: &str) -> Bounds<Pixels> {
    bounds(cx, &format!("rail.row.{key}"))
}

pub fn near(what: &str, got: Pixels, want: f32) {
    let got = f32::from(got);
    assert!((got - want).abs() <= 0.5, "{what}: {got} is not {want}");
}
