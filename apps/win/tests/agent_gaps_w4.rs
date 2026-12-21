use gpui::{AppContext, TestAppContext, VisualTestContext};
use orrery_win::app::commands::{Command, commands};
use orrery_win::app::root::Root;
use orrery_win::boot::args::StartOpts;
use orrery_win::vm::channels::{ChannelHub, FakeChannels};
use orrery_win::vm::fixture::FixtureSource;
use orrery_win::vm::model::VmModel;
use orrery_win::vm::pane_input::DevPaneInput;
use orrery_win::vm::services::Services;
use orrery_win::vm::share;
use orrery_win::window::main_win::install_globals;
use std::sync::Arc;

fn setup(cx: &mut TestAppContext) -> (gpui::Entity<Root>, &mut VisualTestContext) {
    cx.update(|cx| {
        install_globals(&StartOpts { prefs: false, ..Default::default() }, false, cx);
        cx.set_global(ChannelHub(Arc::new(FakeChannels::default())));
    });
    let vm = cx.new(|cx| VmModel::start(Box::new(FixtureSource::new()), false, cx));
    cx.run_until_parked();
    let services = Services::with_input(Arc::new(DevPaneInput::default()));
    let (root, vcx) = cx.add_window_view(|window, cx| Root::new(vm, services, window, cx));
    vcx.run_until_parked();
    (root, vcx)
}

#[gpui::test]
fn share_mode_toggles_from_the_command_and_masks_text(cx: &mut TestAppContext) {
    let (root, cx) = setup(cx);
    assert!(!cx.update(|_, cx| share::is_on(cx)));
    root.update_in(cx, |r, window, cx| r.run(Command::ShareMode, window, cx));
    cx.run_until_parked();
    assert!(cx.update(|_, cx| share::is_on(cx)));
    assert_ne!(cx.update(|_, cx| share::shown(cx, "someone@example.com")), "someone@example.com");
    root.update_in(cx, |r, _, cx| r.toggle_share(cx));
    assert!(!cx.update(|_, cx| share::is_on(cx)));
    assert_eq!(cx.update(|_, cx| share::shown(cx, "someone@example.com")), "someone@example.com");
}

#[gpui::test]
fn palette_lists_share_mode(cx: &mut TestAppContext) {
    let (_, cx) = setup(cx);
    let found = cx.update(|_, cx| commands(cx).into_iter().any(|(c, _)| c == Command::ShareMode));
    assert!(found);
}
