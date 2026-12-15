use gpui::{AppContext, TestAppContext, VisualTestContext};
use orrery_win::app::root::Root;
use orrery_win::app::toasts::{ToastPort, ToastPorts, parse};
use orrery_win::boot::args::StartOpts;
use orrery_win::vm::fixture::FixtureSource;
use orrery_win::vm::model::VmModel;
use orrery_win::vm::pane_input::DevPaneInput;
use orrery_win::vm::services::Services;
use orrery_win::window::main_win::install_globals;
use parking_lot::Mutex;
use serde_json::json;
use std::sync::Arc;

#[derive(Default)]
struct RecordingPort {
    calls: Mutex<Vec<String>>,
}

impl ToastPort for RecordingPort {
    fn dismiss(&self, id: &str) {
        self.calls.lock().push(format!("dismiss:{id}"));
    }
    fn hold(&self, id: &str, on: bool) {
        self.calls.lock().push(format!("hold:{id}:{on}"));
    }
    fn act(&self, id: &str, action: &str) {
        self.calls.lock().push(format!("act:{id}:{action}"));
    }
}

fn setup(cx: &mut TestAppContext, port: Arc<RecordingPort>) -> (gpui::Entity<Root>, &mut VisualTestContext) {
    cx.update(|cx| {
        install_globals(&StartOpts { prefs: false, ..Default::default() }, false, cx);
        cx.set_global(ToastPorts(port));
    });
    let vm = cx.new(|cx| VmModel::start(Box::new(FixtureSource::new()), false, cx));
    cx.run_until_parked();
    let services = Services::with_input(Arc::new(DevPaneInput::default()));
    let (root, vcx) = cx.add_window_view(|window, cx| Root::new(vm, services, window, cx));
    vcx.run_until_parked();
    (root, vcx)
}

fn payload() -> serde_json::Value {
    json!({ "toasts": [
        { "id": "brk-1", "input": { "kind": "break", "text": "Take a break", "actions": [{ "id": "snooze", "label": "Snooze 10 min", "primary": true }] } },
        { "id": "inf-2", "input": { "kind": "info", "text": "Saved" } }
    ] })
}

#[gpui::test]
fn core_toasts_render_and_actions_reach_the_core_port(cx: &mut TestAppContext) {
    let port = Arc::new(RecordingPort::default());
    let (root, cx) = setup(cx, port.clone());
    root.update(cx, |r, cx| r.set_toasts(parse(&payload()), cx));
    cx.run_until_parked();
    assert_eq!(root.read_with(cx, |r, _| r.toasts().len()), 2);
    root.update(cx, |r, cx| r.act_toast("brk-1", "snooze", cx));
    cx.run_until_parked();
    assert_eq!(root.read_with(cx, |r, _| r.toasts().iter().map(|t| t.id.clone()).collect::<Vec<_>>()), ["inf-2"]);
    assert_eq!(*port.calls.lock(), ["act:brk-1:snooze", "dismiss:brk-1"]);
    root.update(cx, |r, cx| r.close_toast("inf-2", cx));
    assert!(root.read_with(cx, |r, _| r.toasts().is_empty()));
    assert_eq!(port.calls.lock().last().map(String::as_str), Some("dismiss:inf-2"));
}

#[gpui::test]
fn a_new_core_frame_replaces_the_list(cx: &mut TestAppContext) {
    let (root, cx) = setup(cx, Arc::new(RecordingPort::default()));
    root.update(cx, |r, cx| r.set_toasts(parse(&payload()), cx));
    root.update(cx, |r, cx| r.set_toasts(parse(&json!({ "toasts": [] })), cx));
    assert!(root.read_with(cx, |r, _| r.toasts().is_empty()));
}
