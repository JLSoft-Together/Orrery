use std::future::Future;
use std::pin::pin;
use std::sync::{Arc, Mutex};
use std::task::{Context, Poll, Waker};

use ffi_swift::*;

fn block_on<T>(fut: impl Future<Output = T>) -> T {
    let mut fut = pin!(fut);
    let mut cx = Context::from_waker(Waker::noop());
    loop {
        if let Poll::Ready(v) = fut.as_mut().poll(&mut cx) {
            return v;
        }
        std::thread::yield_now();
    }
}

#[derive(Default)]
struct Ui {
    emits: Mutex<Vec<(TargetDto, String, String)>>,
    confirms: Mutex<Vec<ConfirmDto>>,
}

impl HostUiCallback for Ui {
    fn emit(&self, target: TargetDto, event: String, payload_json: String) {
        self.emits.lock().unwrap().push((target, event, payload_json));
    }
    fn is_ui_thread(&self) -> bool {
        false
    }
    fn has_main(&self) -> bool {
        true
    }
    fn main_visible(&self) -> bool {
        true
    }
    fn show_main(&self) {}
    fn confirm(&self, req: ConfirmDto) -> Option<u32> {
        self.confirms.lock().unwrap().push(req);
        Some(1)
    }
    fn pick(&self, _req: PickDto) -> Option<Vec<String>> {
        Some(vec!["/tmp/a".into()])
    }
    fn save_as(&self, _req: SaveAsDto) -> Option<String> {
        None
    }
    fn notify(&self, _notice: NoticeDto) {}
    fn withdraw(&self, _tag: String) {}
    fn badge(&self, _count: u32, _attention: bool) {}
    fn attention(&self, _kind: AttentionDto) {}
    fn tray_refresh(&self) {}
    fn clipboard_text(&self) -> Option<String> {
        None
    }
    fn set_clipboard_text(&self, _text: String) -> bool {
        false
    }
    fn clipboard_image_png(&self) -> Option<Vec<u8>> {
        None
    }
    fn set_clipboard_image(&self, _bytes: Vec<u8>) -> bool {
        false
    }
    fn window_background(&self, _hex: String) {}
    fn open_url(&self, _url: String) -> bool {
        false
    }
    fn open_path(&self, _path: String) -> bool {
        false
    }
    fn reveal(&self, _path: String) -> bool {
        false
    }
    fn capture(&self, _what: CaptureDto) -> Option<Vec<u8>> {
        None
    }
    fn user_dir(&self, _dir: UserDirDto) -> Option<String> {
        None
    }
    fn resource(&self, _rel: String) -> Option<String> {
        None
    }
    fn login_item(&self, _set: Option<bool>) -> Option<bool> {
        None
    }
    fn read_page_storage(&self, _deadline_ms: u64) -> Option<String> {
        Some("{\"ccm.a\":\"1\"}".into())
    }
    fn quit(&self, _restart: bool) {}
    fn font_installed(&self, _family: String) -> bool {
        false
    }
    fn window_focused(&self) -> bool {
        false
    }
}

#[derive(Default)]
struct Fx {
    dialogs: Mutex<Vec<NativeDialogDto>>,
}

impl UiEffectsCallback for Fx {
    fn focus_window(&self) {}
    fn reveal_pane(&self, _pane_key: String, _focus: bool) {}
    fn open_dialog(&self, dialog: NativeDialogDto) {
        self.dialogs.lock().unwrap().push(dialog);
    }
    fn workspace_changed(&self, _rev: u64) {}
}

#[derive(Default)]
struct Frames(Mutex<Vec<FrameDto>>);

impl VmObserver for Frames {
    fn on_frame(&self, frame: FrameDto) {
        self.0.lock().unwrap().push(frame);
    }
}

#[test]
fn prepare_attach_boot_and_shutdown_through_the_ffi() {
    let dir = std::path::PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("ffi-swift-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::env::set_var("CCM_DATA_DIR", &dir);
    std::env::set_var("CCM_PORT", "0");
    let core = block_on(core_prepare(HostConfigDto { version: "9.9.9".into(), args: vec![] })).unwrap();
    assert_eq!(std::path::PathBuf::from(core.data_dir()), dir);
    let ui = Arc::new(Ui::default());
    let fx = Arc::new(Fx::default());
    core.attach(ui.clone(), fx.clone());
    let boot = core.web_boot("app".into()).unwrap();
    assert!(boot.url.starts_with("http://127.0.0.1:") && boot.url.ends_with("&embed=app"));
    assert!(boot.url.contains("/?k="));
    assert_eq!(format!("{boot:?}"), "<redacted>");
    assert!(core.web_boot("pane".into()).is_none());
    let frames = Arc::new(Frames::default());
    core.vm().start(frames.clone());
    let got = frames.0.lock().unwrap().clone();
    assert_eq!(got.len(), 1);
    assert_eq!((got[0].rev, got[0].full, got[0].terminals.clone(), got[0].header.clone()), (0, true, vec![], None));
    let before = ui.emits.lock().unwrap().iter().filter(|e| e.1 == "ccm:toasts").count();
    core.toast_hold("none".into(), true);
    core.toast_act("none".into(), "x".into());
    core.toast_dismiss("none".into());
    assert!(!core.notice_action("break-done".into()));
    assert!(core.notice_action("agent-monitor://menu?k=a&p=p&s=s".into()));
    let toast_emits = ui.emits.lock().unwrap().iter().filter(|e| e.1 == "ccm:toasts").count();
    assert_eq!(toast_emits, before + 2);
    core.shutdown();
    core.shutdown();
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn the_ui_bridge_converts_both_ways() {
    use host_core::facade::{Confirm, DialogKind, HostUi, Target};
    let ui = Arc::new(Ui::default());
    let bridge = MacUiBridge::new(ui.clone());
    bridge.emit(Target::Owner("guest-1".into()), "ccm:x", serde_json::json!({ "a": 1 }));
    assert_eq!(ui.emits.lock().unwrap()[0], (TargetDto::Owner { label: "guest-1".into() }, "ccm:x".into(), "{\"a\":1}".into()));
    let req = Confirm { title: "t".into(), detail: "d".into(), buttons: vec!["A".into(), "B".into()], cancel: 1, kind: DialogKind::Warning };
    assert_eq!(bridge.confirm(&req), Some(1));
    assert_eq!(ui.confirms.lock().unwrap()[0].kind, DialogKindDto::Warning);
    let storage = bridge.read_page_storage(std::time::Duration::from_millis(5)).unwrap();
    assert_eq!(storage.get("ccm.a").and_then(|v| v.as_str()), Some("1"));
}

#[derive(Default)]
struct Events(Mutex<Vec<(String, String)>>);

impl ChannelEventCallback for Events {
    fn on_event(&self, name: String, payload_json: String) {
        self.0.lock().unwrap().push((name, payload_json));
    }
}

#[test]
fn the_event_tap_forwards_only_listed_events_and_stops_when_cleared() {
    use host_core::facade::{HostUi, Target};
    let ui = Arc::new(Ui::default());
    let tap = Arc::new(EventTap::default());
    let bridge = MacUiBridge::with_tap(ui.clone(), tap.clone());
    let got = Arc::new(Events::default());
    bridge.emit(Target::Pages, "ccm:update-event", serde_json::json!({ "phase": "none" }));
    tap.set(vec!["ccm:update-event".into()], got.clone());
    bridge.emit(Target::Pages, "ccm:update-event", serde_json::json!({ "phase": "downloading" }));
    bridge.emit(Target::Pages, "ccm:other", serde_json::json!(1));
    bridge.emit(Target::Pages, "ccm:update-event", serde_json::json!({ "phase": "ready" }));
    tap.clear();
    bridge.emit(Target::Pages, "ccm:update-event", serde_json::json!({ "phase": "error" }));
    assert_eq!(
        got.0.lock().unwrap().clone(),
        vec![("ccm:update-event".to_owned(), "{\"phase\":\"downloading\"}".to_owned()), ("ccm:update-event".to_owned(), "{\"phase\":\"ready\"}".to_owned())]
    );
    assert_eq!(ui.emits.lock().unwrap().len(), 5);
}
