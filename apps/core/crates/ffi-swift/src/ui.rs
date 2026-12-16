use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use host_core::facade::{Attention, Capture, Confirm, HostUi, Notice, Pick, SaveAs, Target, UserDir};
use serde_json::{Map, Value};

use crate::event_tap::EventTap;
use crate::dto::{AttentionDto, CaptureDto, ConfirmDto, NoticeDto, PickDto, SaveAsDto, TargetDto, UserDirDto};

#[uniffi::export(with_foreign)]
pub trait HostUiCallback: Send + Sync {
    fn emit(&self, target: TargetDto, event: String, payload_json: String);
    fn is_ui_thread(&self) -> bool;
    fn has_main(&self) -> bool;
    fn main_visible(&self) -> bool;
    fn show_main(&self);
    fn confirm(&self, req: ConfirmDto) -> Option<u32>;
    fn pick(&self, req: PickDto) -> Option<Vec<String>>;
    fn save_as(&self, req: SaveAsDto) -> Option<String>;
    fn notify(&self, notice: NoticeDto);
    fn withdraw(&self, tag: String);
    fn badge(&self, count: u32, attention: bool);
    fn attention(&self, kind: AttentionDto);
    fn tray_refresh(&self);
    fn clipboard_text(&self) -> Option<String>;
    fn set_clipboard_text(&self, text: String) -> bool;
    fn clipboard_image_png(&self) -> Option<Vec<u8>>;
    fn set_clipboard_image(&self, bytes: Vec<u8>) -> bool;
    fn window_background(&self, hex: String);
    fn open_url(&self, url: String) -> bool;
    fn open_path(&self, path: String) -> bool;
    fn reveal(&self, path: String) -> bool;
    fn capture(&self, what: CaptureDto) -> Option<Vec<u8>>;
    fn user_dir(&self, dir: UserDirDto) -> Option<String>;
    fn resource(&self, rel: String) -> Option<String>;
    fn login_item(&self, set: Option<bool>) -> Option<bool>;
    fn read_page_storage(&self, deadline_ms: u64) -> Option<String>;
    fn quit(&self, restart: bool);
    fn font_installed(&self, family: String) -> bool;
    fn window_focused(&self) -> bool;
}

pub struct MacUiBridge {
    cb: Arc<dyn HostUiCallback>,
    tap: Arc<EventTap>,
}

impl MacUiBridge {
    pub fn new(cb: Arc<dyn HostUiCallback>) -> MacUiBridge {
        MacUiBridge { cb, tap: Arc::new(EventTap::default()) }
    }

    pub fn with_tap(cb: Arc<dyn HostUiCallback>, tap: Arc<EventTap>) -> MacUiBridge {
        MacUiBridge { cb, tap }
    }
}

fn text(p: &Path) -> String {
    p.to_string_lossy().into_owned()
}

impl HostUi for MacUiBridge {
    fn emit(&self, target: Target, event: &str, payload: Value) {
        let json = payload.to_string();
        self.tap.forward(event, &json);
        self.cb.emit(target.into(), event.to_owned(), json);
    }
    fn is_ui_thread(&self) -> bool {
        self.cb.is_ui_thread()
    }
    fn has_main(&self) -> bool {
        self.cb.has_main()
    }
    fn main_visible(&self) -> bool {
        self.cb.main_visible()
    }
    fn show_main(&self) {
        self.cb.show_main();
    }
    fn confirm(&self, req: &Confirm) -> Option<usize> {
        self.cb.confirm(req.into()).map(|i| i as usize)
    }
    fn pick(&self, req: &Pick) -> Option<Vec<PathBuf>> {
        self.cb.pick(req.into()).map(|v| v.into_iter().map(PathBuf::from).collect())
    }
    fn save_as(&self, req: &SaveAs) -> Option<PathBuf> {
        self.cb.save_as(req.into()).map(PathBuf::from)
    }
    fn notify(&self, notice: &Notice) {
        self.cb.notify(notice.into());
    }
    fn withdraw(&self, tag: &str) {
        self.cb.withdraw(tag.to_owned());
    }
    fn badge(&self, count: u32, attention: bool) {
        self.cb.badge(count, attention);
    }
    fn attention(&self, kind: Attention) {
        self.cb.attention(kind.into());
    }
    fn tray_refresh(&self) {
        self.cb.tray_refresh();
    }
    fn clipboard_text(&self) -> Option<String> {
        self.cb.clipboard_text()
    }
    fn set_clipboard_text(&self, text: &str) -> bool {
        self.cb.set_clipboard_text(text.to_owned())
    }
    fn clipboard_image_png(&self) -> Option<Vec<u8>> {
        self.cb.clipboard_image_png()
    }
    fn set_clipboard_image(&self, bytes: &[u8]) -> bool {
        self.cb.set_clipboard_image(bytes.to_vec())
    }
    fn window_background(&self, hex: &str) {
        self.cb.window_background(hex.to_owned());
    }
    fn open_url(&self, url: &str) -> bool {
        self.cb.open_url(url.to_owned())
    }
    fn open_path(&self, path: &Path) -> bool {
        self.cb.open_path(text(path))
    }
    fn reveal(&self, path: &Path) -> bool {
        self.cb.reveal(text(path))
    }
    fn capture(&self, what: &Capture) -> Option<Vec<u8>> {
        self.cb.capture(what.into())
    }
    fn user_dir(&self, dir: UserDir) -> Option<PathBuf> {
        self.cb.user_dir(dir.into()).map(PathBuf::from)
    }
    fn resource(&self, rel: &str) -> Option<PathBuf> {
        self.cb.resource(rel.to_owned()).map(PathBuf::from)
    }
    fn login_item(&self, set: Option<bool>) -> Option<bool> {
        self.cb.login_item(set)
    }
    fn read_page_storage(&self, deadline: Duration) -> Option<Map<String, Value>> {
        let raw = self.cb.read_page_storage(deadline.as_millis() as u64)?;
        match serde_json::from_str(&raw).ok()? {
            Value::Object(map) => Some(map),
            _ => None,
        }
    }
    fn quit(&self, restart: bool) {
        self.cb.quit(restart);
    }
    fn font_installed(&self, family: &str) -> bool {
        self.cb.font_installed(family.to_owned())
    }
    fn window_focused(&self) -> bool {
        self.cb.window_focused()
    }
}
