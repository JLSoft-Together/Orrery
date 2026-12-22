use gpui::{AppContext, TestAppContext};
use orrery_win::app::root::Root;
use orrery_win::boot::args::StartOpts;
use orrery_win::vm::channels::{ChannelError, ChannelHub, Channels, FakeChannels, Reply};
use orrery_win::vm::fixture::FixtureSource;
use orrery_win::vm::model::VmModel;
use orrery_win::vm::pane_input::DevPaneInput;
use orrery_win::vm::services::Services;
use orrery_win::window::main_win::install_globals;
use serde_json::{Value, json};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;
use std::sync::Arc;

#[gpui::test]
fn the_start_notice_counts_drafts_once_and_opens_the_list(cx: &mut TestAppContext) {
    let row = json!({"path": "/r/a.rs", "root": "/r", "owner": "00000000000000aa", "time": 1_700_000_000_000u64});
    let fake = Arc::new(FakeChannels::default().with("ccm:draft-list", json!({"ok": true, "drafts": [row]})));
    let hub = fake.clone();
    cx.update(|cx| {
        install_globals(&StartOpts { prefs: false, ..Default::default() }, false, cx);
        cx.set_global(ChannelHub(hub));
    });
    let vm = cx.new(|cx| VmModel::start(Box::new(FixtureSource::new()), false, cx));
    cx.run_until_parked();
    let services = Services::with_input(Arc::new(DevPaneInput::default()));
    let (root, cx) = cx.add_window_view(|window, cx| Root::new(vm, services, window, cx));
    cx.run_until_parked();
    root.update(cx, |r, cx| r.check_drafts(cx));
    cx.run_until_parked();
    assert_eq!(root.read_with(cx, |r, _| r.drafts_found()), 1);
    root.update_in(cx, |r, window, cx| r.open_drafts(window, cx));
    cx.run_until_parked();
    assert_eq!(root.read_with(cx, |r, _| (r.drafts_found(), r.dialog_id())), (0, Some("drafts")));
}

struct Late(FakeChannels, AtomicBool);

impl Channels for Late {
    fn call(&self, channel: &str, args: &[Value]) -> Reply {
        if channel == "ccm:draft-list" && self.1.swap(false, Ordering::SeqCst) {
            return Err(ChannelError::Offline);
        }
        self.0.call(channel, args)
    }
}

#[gpui::test]
fn a_core_that_is_not_ready_is_asked_again_for_drafts(cx: &mut TestAppContext) {
    let row = json!({"path": "/r/a.rs", "root": "/r", "owner": "00000000000000aa", "time": 1_700_000_000_000u64});
    let late = Arc::new(Late(FakeChannels::default().with("ccm:draft-list", json!({"ok": true, "drafts": [row]})), AtomicBool::new(true)));
    cx.update(|cx| {
        install_globals(&StartOpts { prefs: false, ..Default::default() }, false, cx);
        cx.set_global(ChannelHub(late));
    });
    let vm = cx.new(|cx| VmModel::start(Box::new(FixtureSource::new()), false, cx));
    cx.run_until_parked();
    let services = Services::with_input(Arc::new(DevPaneInput::default()));
    let (root, cx) = cx.add_window_view(|window, cx| Root::new(vm, services, window, cx));
    cx.run_until_parked();
    root.update(cx, |r, cx| r.check_drafts(cx));
    cx.run_until_parked();
    assert_eq!(root.read_with(cx, |r, _| r.drafts_found()), 0);
    cx.executor().advance_clock(Duration::from_millis(2_100));
    cx.run_until_parked();
    assert_eq!(root.read_with(cx, |r, _| r.drafts_found()), 1);
}
