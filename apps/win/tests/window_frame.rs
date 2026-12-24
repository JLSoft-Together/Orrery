#![cfg(feature = "host")]

use gpui::{AppContext, Bounds, TestAppContext, WindowBounds, point, px, size};
use orrery_win::app::root::Root;
use orrery_win::boot::args::StartOpts;
use orrery_win::vm::fixture::FixtureSource;
use orrery_win::vm::model::VmModel;
use orrery_win::vm::notify::RecordingNotifier;
use orrery_win::vm::pane_input::DevPaneInput;
use orrery_win::vm::services::Services;
use orrery_win::window::bounds::{Logical, Placement};
use orrery_win::window::close::{CloseAction, decide, notice_allowed};
use orrery_win::window::compact;
use orrery_win::window::frame::{MainFrame, hidden_notice, main_options, window_bounds};
use orrery_win::window::zoom;
use orrery_win::window::look::LookStore;
use orrery_win::window::main_win::install_globals;
use std::path::PathBuf;
use std::sync::Arc;

fn tmp(tag: &str) -> PathBuf {
    let d = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("window-frame-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("dir");
    d
}

fn frame(tag: &str, notifier: Arc<RecordingNotifier>) -> (MainFrame, PathBuf) {
    let d = tmp(tag);
    (MainFrame { look: LookStore::new(&d, None), slot: None, notifier, hide_on_close: true }, d)
}

fn services() -> Services {
    Services::with_input(Arc::new(DevPaneInput::default()))
}

fn globals(cx: &mut TestAppContext) {
    cx.update(|cx| install_globals(&StartOpts { prefs: false, ..Default::default() }, false, cx));
}

#[test]
fn closing_hides_with_a_notice_only_the_first_time_and_never_while_quitting() {
    assert_eq!(decide(true, || panic!("not asked while quitting")), CloseAction::Allow);
    assert_eq!(decide(false, || true), CloseAction::Hide { notice: true });
    assert_eq!(decide(false, || false), CloseAction::Hide { notice: false });
    assert!(notice_allowed(true, true));
    assert!(!notice_allowed(true, false));
    assert!(!notice_allowed(false, true));
}

#[test]
fn placement_maps_to_gpui_window_bounds() {
    let l = Logical { x: 10.0, y: 20.0, w: 800.0, h: 600.0 };
    let b = Bounds { origin: point(px(10.0), px(20.0)), size: size(px(800.0), px(600.0)) };
    assert_eq!(window_bounds(&Placement { bounds: Some(l), maximized: false, restored: true }), Some(WindowBounds::Windowed(b)));
    assert_eq!(window_bounds(&Placement { bounds: Some(l), maximized: true, restored: true }), Some(WindowBounds::Maximized(b)));
    assert_eq!(window_bounds(&Placement { bounds: None, maximized: false, restored: false }), None);
}

#[gpui::test]
fn startup_options_restore_saved_bounds_only_when_asked(cx: &mut TestAppContext) {
    let (f, d) = frame("options", Arc::new(RecordingNotifier::default()));
    std::fs::write(d.join("shell-appearance.json"), r#"{"bounds":{"x":100,"y":80,"width":1200,"height":800,"maximized":true}}"#).expect("write");
    cx.update(|cx| {
        let on = main_options(cx, &f, true, (1440.0, 900.0));
        assert_eq!(on.window_bounds, Some(WindowBounds::Maximized(Bounds { origin: point(px(100.0), px(80.0)), size: size(px(1200.0), px(800.0)) })));
        assert_eq!(on.window_min_size, Some(size(px(420.0), px(480.0))));
        let off = main_options(cx, &f, false, (1000.0, 700.0));
        match off.window_bounds {
            Some(WindowBounds::Windowed(b)) => assert_eq!((f32::from(b.size.width), f32::from(b.size.height)), (1000.0, 700.0)),
            other => panic!("{other:?}"),
        }
    });
}

#[gpui::test]
fn zoom_answers_keys_and_ctrl_wheel_and_persists(cx: &mut TestAppContext) {
    let (f, d) = frame("zoom", Arc::new(RecordingNotifier::default()));
    globals(cx);
    let vm = cx.new(|cx| VmModel::start(Box::new(FixtureSource::new()), false, cx));
    let (_root, vcx) = cx.add_window_view(|window, cx| Root::new(vm, services(), window, cx));
    vcx.run_until_parked();
    vcx.update(|window, cx| zoom::install(f.look.clone(), window, cx));
    assert_eq!(vcx.update(|_, cx| zoom::percent(cx)), Some(100));
    vcx.simulate_keystrokes("ctrl-=");
    assert_eq!((f.look.zoom(), vcx.update(|_, cx| zoom::percent(cx))), (0.5, Some(110)));
    vcx.simulate_keystrokes("ctrl-+");
    assert_eq!(f.look.zoom(), 1.0);
    assert!(std::fs::read_to_string(d.join("shell-appearance.json")).expect("file").contains("\"zoom\": 1.0"));
    vcx.simulate_keystrokes("ctrl--");
    assert_eq!(f.look.zoom(), 0.5);
    vcx.simulate_keystrokes("ctrl-0");
    assert_eq!(f.look.zoom(), 0.0);
    let wheel = |v: &mut gpui::VisualTestContext, y: f32, modifiers: gpui::Modifiers| {
        v.simulate_event(gpui::ScrollEvent { position: gpui::point(gpui::px(300.0), gpui::px(300.0)), delta: gpui::ScrollDelta::Lines(gpui::point(0.0, y)), modifiers, ..Default::default() });
    };
    wheel(vcx, 3.0, gpui::Modifiers::control());
    assert_eq!(f.look.zoom(), 0.5);
    wheel(vcx, -3.0, gpui::Modifiers::default());
    assert_eq!(f.look.zoom(), 0.5);
    wheel(vcx, -3.0, gpui::Modifiers::control());
    assert_eq!(f.look.zoom(), 0.0);
}

#[gpui::test]
fn the_hidden_notice_uses_the_catalog_text_in_both_locales(cx: &mut TestAppContext) {
    let rec = Arc::new(RecordingNotifier::default());
    let (f, _) = frame("notice", rec.clone());
    cx.update(|cx| {
        install_globals(&StartOpts { prefs: false, locale: Some(ui_base::i18n::Locale::En), ..Default::default() }, false, cx);
        hidden_notice(&f, cx);
        install_globals(&StartOpts { prefs: false, locale: Some(ui_base::i18n::Locale::Vi), ..Default::default() }, false, cx);
        hidden_notice(&f, cx);
    });
    let posted = rec.posted();
    assert_eq!(posted.len(), 2);
    let (en, vi) = (host_core::strings::strings("en"), host_core::strings::strings("vi"));
    assert_eq!((posted[0].title.as_str(), posted[0].body.as_str()), (en.app_name, en.hidden_notice));
    assert_eq!((posted[1].title.as_str(), posted[1].body.as_str()), (vi.app_name, vi.hidden_notice));
    assert_ne!(posted[0].body, posted[1].body);
    assert!(!posted[0].security && posted[0].actions.is_empty());
}

#[gpui::test]
fn the_compact_window_is_a_second_window_that_opens_once(cx: &mut TestAppContext) {
    globals(cx);
    let vm = cx.new(|cx| VmModel::start(Box::new(FixtureSource::new()), false, cx));
    cx.update(|cx| {
        let o = compact::options(cx);
        assert_eq!(o.window_min_size, Some(size(px(320.0), px(360.0))));
        match o.window_bounds {
            Some(WindowBounds::Windowed(b)) => assert_eq!((f32::from(b.size.width), f32::from(b.size.height)), (440.0, 720.0)),
            other => panic!("{other:?}"),
        }
    });
    cx.update(|cx| compact::open(cx, vm.clone(), services()));
    cx.update(|cx| compact::open(cx, vm.clone(), services()));
    cx.run_until_parked();
    assert_eq!(cx.update(|cx| cx.windows().len()), 1);
    let handle = cx.update(|cx| compact::handle(cx)).expect("handle");
    assert!(cx.update(|cx| handle.read(cx).map(|r| r.compact()).unwrap_or(false)));
    cx.update(|cx| compact::open(cx, vm.clone(), services()));
    cx.run_until_parked();
    assert_eq!(cx.update(|cx| cx.windows().len()), 1);
    cx.update(|cx| {
        let _ = handle.update(cx, |_, window, _| window.remove_window());
    });
    cx.run_until_parked();
    assert_eq!(cx.update(|cx| cx.windows().len()), 0);
    cx.update(|cx| compact::open(cx, vm.clone(), services()));
    cx.run_until_parked();
    assert_eq!(cx.update(|cx| cx.windows().len()), 1);
}
