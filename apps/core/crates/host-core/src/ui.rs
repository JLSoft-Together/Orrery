use serde_json::{Map, Value};
use std::path::{Path, PathBuf};
use std::time::Duration;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Target {
    Pages,
    Main,
    Owner(String),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DialogKind {
    Info,
    Warning,
    Error,
}

#[derive(Clone, Debug)]
pub struct Confirm {
    pub title: String,
    pub detail: String,
    pub buttons: Vec<String>,
    pub cancel: usize,
    pub kind: DialogKind,
}

#[derive(Clone, Debug)]
pub struct Pick {
    pub title: Option<String>,
    pub folder: bool,
    pub multiple: bool,
    pub start: Option<PathBuf>,
    pub filters: Vec<(String, Vec<String>)>,
    pub create_dirs: bool,
}

#[derive(Clone, Debug)]
pub struct SaveAs {
    pub title: Option<String>,
    pub start: Option<PathBuf>,
    pub name: Option<String>,
    pub filters: Vec<(String, Vec<String>)>,
}

#[derive(Clone, Debug)]
pub struct ToastAction {
    pub id: String,
    pub label: String,
}

#[derive(Clone, Debug)]
pub struct NoticeReply {
    pub pane_key: String,
    pub item_id: String,
    pub stamp: String,
    pub placeholder: String,
    pub send_label: String,
}

#[derive(Clone, Debug)]
pub struct Notice {
    pub tag: Option<String>,
    pub title: String,
    pub body: String,
    pub actions: Vec<ToastAction>,
    pub reply: Option<NoticeReply>,
    pub link: Option<String>,
    pub silent: bool,
    pub persistent: bool,
    pub dismiss: Option<String>,
}

impl Notice {
    pub fn plain(title: &str, body: &str) -> Notice {
        Notice { tag: None, title: title.to_owned(), body: body.to_owned(), actions: Vec::new(), reply: None, link: None, silent: false, persistent: false, dismiss: None }
    }
}

#[derive(Clone)]
pub struct NoticeReplyEvent {
    pub pane_key: String,
    pub item_id: String,
    pub stamp: String,
    pub text: String,
}

impl std::fmt::Debug for NoticeReplyEvent {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("NoticeReplyEvent").field("pane_key", &self.pane_key).field("item_id", &self.item_id).field("stamp", &self.stamp).finish_non_exhaustive()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Attention {
    Informational,
    Critical,
    Stop,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UserDir {
    Home,
    Download,
    Document,
    Picture,
    Video,
    Desktop,
    Audio,
    AppData,
    AppLocalData,
    Config,
}

#[derive(Clone, Debug)]
pub enum Capture {
    MainWindow,
    Rect { owner: String, x: f64, y: f64, w: f64, h: f64 },
    Guest { owner: String, id: String },
}

pub trait HostUi: Send + Sync + 'static {
    fn emit(&self, target: Target, event: &str, payload: Value);
    fn is_ui_thread(&self) -> bool;
    fn has_main(&self) -> bool;
    fn main_visible(&self) -> bool;
    fn show_main(&self);
    fn confirm(&self, req: &Confirm) -> Option<usize>;
    fn pick(&self, req: &Pick) -> Option<Vec<PathBuf>>;
    fn save_as(&self, req: &SaveAs) -> Option<PathBuf>;
    fn notify(&self, notice: &Notice);
    fn withdraw(&self, tag: &str);
    fn badge(&self, count: u32, attention: bool);
    fn attention(&self, kind: Attention);
    fn tray_refresh(&self);
    fn clipboard_text(&self) -> Option<String>;
    fn set_clipboard_text(&self, text: &str) -> bool;
    fn clipboard_image_png(&self) -> Option<Vec<u8>>;
    fn set_clipboard_image(&self, bytes: &[u8]) -> bool;
    fn window_background(&self, hex: &str);
    fn open_url(&self, url: &str) -> bool;
    fn open_path(&self, path: &Path) -> bool;
    fn reveal(&self, path: &Path) -> bool;
    fn capture(&self, what: &Capture) -> Option<Vec<u8>>;
    fn user_dir(&self, dir: UserDir) -> Option<PathBuf>;
    fn resource(&self, rel: &str) -> Option<PathBuf>;
    fn login_item(&self, set: Option<bool>) -> Option<bool>;
    fn read_page_storage(&self, deadline: Duration) -> Option<Map<String, Value>>;
    fn quit(&self, restart: bool);
    fn font_installed(&self, family: &str) -> bool;
    fn window_focused(&self) -> bool;
}

#[derive(Clone, Copy, Debug, Default)]
pub struct NullUi;

impl HostUi for NullUi {
    fn emit(&self, _target: Target, _event: &str, _payload: Value) {}
    fn is_ui_thread(&self) -> bool {
        false
    }
    fn has_main(&self) -> bool {
        false
    }
    fn main_visible(&self) -> bool {
        false
    }
    fn show_main(&self) {}
    fn confirm(&self, _req: &Confirm) -> Option<usize> {
        None
    }
    fn pick(&self, _req: &Pick) -> Option<Vec<PathBuf>> {
        None
    }
    fn save_as(&self, _req: &SaveAs) -> Option<PathBuf> {
        None
    }
    fn notify(&self, _notice: &Notice) {}
    fn withdraw(&self, _tag: &str) {}
    fn badge(&self, _count: u32, _attention: bool) {}
    fn attention(&self, _kind: Attention) {}
    fn tray_refresh(&self) {}
    fn clipboard_text(&self) -> Option<String> {
        None
    }
    fn set_clipboard_text(&self, _text: &str) -> bool {
        false
    }
    fn clipboard_image_png(&self) -> Option<Vec<u8>> {
        None
    }
    fn set_clipboard_image(&self, _bytes: &[u8]) -> bool {
        false
    }
    fn window_background(&self, _hex: &str) {}
    fn open_url(&self, _url: &str) -> bool {
        false
    }
    fn open_path(&self, _path: &Path) -> bool {
        false
    }
    fn reveal(&self, _path: &Path) -> bool {
        false
    }
    fn capture(&self, _what: &Capture) -> Option<Vec<u8>> {
        None
    }
    fn user_dir(&self, _dir: UserDir) -> Option<PathBuf> {
        None
    }
    fn resource(&self, _rel: &str) -> Option<PathBuf> {
        None
    }
    fn login_item(&self, _set: Option<bool>) -> Option<bool> {
        None
    }
    fn read_page_storage(&self, _deadline: Duration) -> Option<Map<String, Value>> {
        None
    }
    fn quit(&self, _restart: bool) {}
    fn font_installed(&self, _family: &str) -> bool {
        false
    }
    fn window_focused(&self) -> bool {
        false
    }
}
