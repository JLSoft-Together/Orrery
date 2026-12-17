use gpui::{AppContext, TestAppContext, VisualTestContext, px, size};
use orrery_win::app::root::Root;
use orrery_win::boot::args::StartOpts;
use orrery_win::features::launch::ProjectSwitcherView;
use orrery_win::features::launch::switcher::SwitchEntry;
use orrery_win::vm::fixture::FixtureSource;
use orrery_win::vm::model::VmModel;
use orrery_win::vm::pane_input::DevPaneInput;
use orrery_win::vm::services::Services;
use orrery_win::window::main_win::install_globals;
use std::sync::Arc;

fn entry(i: usize) -> SwitchEntry {
    SwitchEntry { machine: "local".into(), path: format!("/w/p{i}"), name: format!("p{i}"), branch: Some("main".into()), sessions: 1, needs: 0, open: false }
}

fn b(cx: &mut VisualTestContext, s: &'static str) -> gpui::Bounds<gpui::Pixels> {
    cx.debug_bounds(s).unwrap_or_else(|| panic!("{s} is not on screen"))
}

#[gpui::test]
fn switcher_matches_the_660_palette_with_44_rows(cx: &mut TestAppContext) {
    cx.update(|cx| install_globals(&StartOpts { prefs: false, ..Default::default() }, false, cx));
    let (_, vcx) = cx.add_window_view(|_, cx| ProjectSwitcherView::new((0..30).map(entry).collect(), cx));
    vcx.simulate_resize(size(px(1400.0), px(1000.0)));
    vcx.run_until_parked();
    assert_eq!(f32::from(b(vcx, "swi-frame").size.width), 660.0);
    assert!(f32::from(b(vcx, "swi-row").size.height) >= 43.5);
    assert!(f32::from(b(vcx, "swi-list").size.height) <= 600.5);
}

#[gpui::test]
fn launch_dialog_is_680_wide_and_fits_a_small_window(cx: &mut TestAppContext) {
    cx.update(|cx| install_globals(&StartOpts { prefs: false, ..Default::default() }, false, cx));
    let vm = cx.new(|cx| VmModel::start(Box::new(FixtureSource::new()), false, cx));
    cx.run_until_parked();
    let services = Services::with_input(Arc::new(DevPaneInput::default()));
    let (root, vcx) = cx.add_window_view(move |window, cx| Root::new(vm, services, window, cx));
    vcx.simulate_resize(size(px(1400.0), px(600.0)));
    vcx.run_until_parked();
    root.update_in(vcx, |r, window, cx| r.open_launcher(window, cx));
    vcx.run_until_parked();
    let d = b(vcx, "kit.dialog.free");
    assert_eq!(f32::from(d.size.width), 680.0);
    assert!(f32::from(d.size.height) <= 600.0 * 0.92 + 0.5);
    assert!(d.right() <= px(1400.0) && d.bottom() <= px(600.0));
}
