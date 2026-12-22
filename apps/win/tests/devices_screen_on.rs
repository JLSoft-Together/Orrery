use gpui::{Modifiers, TestAppContext};
use orrery_win::boot::args::StartOpts;
use orrery_win::features::devices::DevicesView;
use orrery_win::vm::channels::{ChannelHub, FakeChannels};
use orrery_win::vm::fixture_channels::sample;
use orrery_win::window::main_win::install_globals;
use serde_json::{Value, json};
use std::sync::Arc;

fn snap(off: bool) -> Value {
    let mut d = json!({ "id": "R58M", "state": "ready", "transport": "usb", "model": "SM", "name": "Desk phone", "online": true });
    if off {
        d["screenOff"] = json!(true);
    }
    json!({ "adb": "/a", "autoConnect": true, "devices": [d] })
}

fn show(cx: &mut TestAppContext, off: bool, reply: Value) -> (gpui::Entity<DevicesView>, &mut gpui::VisualTestContext, Arc<FakeChannels>) {
    let fake = Arc::new(sample().with("ccm:dev-snapshot", snap(off)).with("ccm:avd-list", json!({ "ok": true, "avds": [] })).with("ccm:dev-screen", reply));
    cx.update(|cx| {
        install_globals(&StartOpts { prefs: false, ..Default::default() }, false, cx);
        cx.set_global(ChannelHub(fake.clone()));
    });
    let (v, cx) = cx.add_window_view(|_, cx| DevicesView::new(cx));
    cx.run_until_parked();
    (v, cx, fake)
}

#[gpui::test]
fn the_button_is_only_there_while_orrery_keeps_the_panel_off(cx: &mut TestAppContext) {
    let (_, cx, fake) = show(cx, true, json!({ "ok": true, "via": "agent" }));
    let at = cx.debug_bounds("devices.screenOn").expect("button").center();
    fake.set("ccm:dev-snapshot", snap(false));
    cx.simulate_click(at, Modifiers::none());
    cx.run_until_parked();
    let sent: Vec<_> = fake.calls().into_iter().filter(|(c, _)| c == "ccm:dev-screen").map(|(_, a)| a).collect();
    assert_eq!(sent, [vec![json!("R58M"), json!(true)]]);
    cx.update(|w, _| w.refresh());
    cx.run_until_parked();
    assert!(cx.debug_bounds("devices.screenOn").is_none());
}

#[gpui::test]
fn a_failure_keeps_the_button(cx: &mut TestAppContext) {
    let (_, cx, fake) = show(cx, true, json!({ "ok": false, "error": "needs-agent" }));
    let at = cx.debug_bounds("devices.screenOn").expect("button").center();
    cx.simulate_click(at, Modifiers::none());
    cx.run_until_parked();
    assert_eq!(fake.called("ccm:dev-screen"), 1);
    assert!(cx.debug_bounds("devices.screenOn").is_some());
}
