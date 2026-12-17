#![cfg(feature = "host")]

use std::cell::Cell;
use std::rc::Rc;
use std::sync::Arc;
use std::time::Duration;

use gpui::{AppContext, Entity, TestAppContext, VisualTestContext};
use orrery_win::app::root::Root;
use orrery_win::boot::args::StartOpts;
use orrery_win::os::{OsEvent, OsShell};
use orrery_win::vm::fixture::FixtureSource;
use orrery_win::vm::model::VmModel;
use orrery_win::vm::pane_input::DevPaneInput;
use orrery_win::vm::services::Services;
use orrery_win::window::bounds::{Monitor, PhysRect};
use orrery_win::window::close::watch_main;
use orrery_win::window::compact;
use orrery_win::window::main_win::install_globals;
use orrery_win::window::visibility::rescued;

struct Shell(async_channel::Receiver<OsEvent>);

impl OsShell for Shell {
    fn set_theme(&self, _: bool, _: gpui::Hsla, _: gpui::Hsla) {}
    fn events(&self) -> async_channel::Receiver<OsEvent> {
        self.0.clone()
    }
}

fn root(cx: &mut TestAppContext) -> (Entity<Root>, &mut VisualTestContext) {
    cx.update(|cx| install_globals(&StartOpts { prefs: false, ..Default::default() }, false, cx));
    let vm = cx.new(|cx| VmModel::start(Box::new(FixtureSource::new()), false, cx));
    let services = Services::with_input(Arc::new(DevPaneInput::default()));
    let (root, vcx) = cx.add_window_view(|window, cx| Root::new(vm, services, window, cx));
    vcx.run_until_parked();
    (root, vcx)
}

fn windows(cx: &mut VisualTestContext) -> usize {
    cx.update(|_, cx| cx.windows().len())
}

#[gpui::test]
fn a_tray_click_while_the_app_is_busy_is_kept_and_the_tray_stays_alive(cx: &mut TestAppContext) {
    let (root, cx) = root(cx);
    let (tx, rx) = async_channel::unbounded();
    root.update_in(cx, |r, window, cx| r.attach_os(Box::new(Shell(rx)), window, cx));
    cx.run_until_parked();
    let before = windows(cx);
    let exec = cx.executor();
    cx.update(|_, _| {
        tx.try_send(OsEvent::OpenCompact).expect("send");
        while exec.tick() {}
    });
    for _ in 0..4 {
        cx.executor().advance_clock(Duration::from_millis(100));
        cx.run_until_parked();
    }
    assert_eq!(windows(cx), before + 1, "the event sent while busy was lost");
    let compact = cx.update(|_, cx| compact::handle(cx)).expect("compact");
    cx.update(|_, cx| compact.update(cx, |_, window, _| window.remove_window())).expect("close");
    cx.run_until_parked();
    assert_eq!(windows(cx), before);
    tx.try_send(OsEvent::OpenCompact).expect("send");
    cx.run_until_parked();
    assert_eq!(windows(cx), before + 1, "the tray died after one busy moment");
}

#[gpui::test]
fn losing_the_main_window_quits_even_with_another_window_open(cx: &mut TestAppContext) {
    let (_root, cx) = root(cx);
    let quits = Rc::new(Cell::new(0));
    let (seen, main) = (quits.clone(), cx.update(|window, _| window.window_handle().window_id()));
    cx.update(|_, cx| watch_main(cx, main, move |_| seen.set(seen.get() + 1)));
    let other = cx.cx.add_window(|_, _| gpui::Empty);
    cx.run_until_parked();
    other.update(&mut cx.cx, |_, window, _| window.remove_window()).expect("other");
    cx.run_until_parked();
    assert_eq!(quits.get(), 0);
    let _keep = cx.cx.add_window(|_, _| gpui::Empty);
    cx.update(|window, _| window.remove_window());
    cx.run_until_parked();
    assert_eq!(quits.get(), 1);
}

#[test]
fn a_window_left_on_a_removed_display_comes_back_whole() {
    let rect = |x, y, w, h| PhysRect { x, y, w, h };
    let screens = [Monitor { rect: rect(0, 0, 1920, 1080), scale: 1.0, primary: true }];
    assert_eq!(rescued(&rect(100, 80, 1360, 860), &screens), None);
    assert_eq!(rescued(&rect(-8, -8, 1936, 1056), &screens), None);
    assert_eq!(rescued(&rect(2400, 100, 1360, 860), &screens), Some(rect(280, 110, 1360, 860)));
    assert_eq!(rescued(&rect(-3000, -2000, 3840, 2100), &screens), Some(rect(0, 0, 1920, 1080)));
    assert_eq!(rescued(&rect(2400, 100, 1360, 860), &[]), None);
}
