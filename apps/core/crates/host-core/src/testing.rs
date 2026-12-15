use crate::effects::{NativeDialog, UiEffects};
use crate::ui::{Attention, Capture, Confirm, HostUi, Notice, Pick, SaveAs, Target, UserDir};
use crate::workspace::{Asked, Caller, WorkspaceAction, WorkspaceHost};
use serde_json::{Map, Value};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Mutex, MutexGuard};
use std::thread::ThreadId;
use std::time::Duration;

pub fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

#[derive(Default)]
pub struct FakeUi {
    pub has_main: AtomicBool,
    pub visible: AtomicBool,
    pub focused: AtomicBool,
    pub ui_thread: AtomicBool,
    pub ui_thread_id: Mutex<Option<ThreadId>>,
    pub confirm_on_ui: AtomicUsize,
    pub shown: AtomicUsize,
    pub tray_refreshes: AtomicUsize,
    pub emits: Mutex<Vec<(Target, String, Value)>>,
    pub confirms: Mutex<Vec<Confirm>>,
    pub confirm_answer: Mutex<Option<usize>>,
    pub picks: Mutex<Vec<Pick>>,
    pub pick_answer: Mutex<Option<Vec<PathBuf>>>,
    pub saves: Mutex<Vec<SaveAs>>,
    pub save_answer: Mutex<Option<PathBuf>>,
    pub notices: Mutex<Vec<Notice>>,
    pub withdrawn: Mutex<Vec<String>>,
    pub badges: Mutex<Vec<(u32, bool)>>,
    pub attentions: Mutex<Vec<Attention>>,
    pub clipboard: Mutex<Option<String>>,
    pub clipboard_png: Mutex<Option<Vec<u8>>>,
    pub clipboard_images: Mutex<Vec<Vec<u8>>>,
    pub backgrounds: Mutex<Vec<String>>,
    pub urls: Mutex<Vec<String>>,
    pub opened: Mutex<Vec<PathBuf>>,
    pub revealed: Mutex<Vec<PathBuf>>,
    pub captures: Mutex<Vec<Capture>>,
    pub capture_answer: Mutex<Option<Vec<u8>>>,
    pub dirs: Mutex<Vec<(UserDir, PathBuf)>>,
    pub resources: Mutex<Option<PathBuf>>,
    pub login: Mutex<Option<bool>>,
    pub page_storage: Mutex<Option<Map<String, Value>>>,
    pub quits: Mutex<Vec<bool>>,
    pub fonts: Mutex<Vec<String>>,
}

impl FakeUi {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_main(self, visible: bool) -> Self {
        self.has_main.store(true, Ordering::SeqCst);
        self.visible.store(visible, Ordering::SeqCst);
        self
    }

    pub fn mark_ui_thread(&self) {
        *lock(&self.ui_thread_id) = Some(std::thread::current().id());
    }

    pub fn confirms_on_ui_thread(&self) -> usize {
        self.confirm_on_ui.load(Ordering::SeqCst)
    }

    pub fn answer_confirm(&self, index: Option<usize>) {
        *lock(&self.confirm_answer) = index;
    }

    pub fn emitted(&self) -> Vec<(Target, String, Value)> {
        lock(&self.emits).clone()
    }

    pub fn notice_count(&self) -> usize {
        lock(&self.notices).len()
    }
}

impl HostUi for FakeUi {
    fn emit(&self, target: Target, event: &str, payload: Value) {
        lock(&self.emits).push((target, event.to_owned(), payload));
    }
    fn is_ui_thread(&self) -> bool {
        self.ui_thread.load(Ordering::SeqCst) || *lock(&self.ui_thread_id) == Some(std::thread::current().id())
    }
    fn has_main(&self) -> bool {
        self.has_main.load(Ordering::SeqCst)
    }
    fn main_visible(&self) -> bool {
        self.visible.load(Ordering::SeqCst)
    }
    fn show_main(&self) {
        self.shown.fetch_add(1, Ordering::SeqCst);
        if self.has_main() {
            self.visible.store(true, Ordering::SeqCst);
        }
    }
    fn confirm(&self, req: &Confirm) -> Option<usize> {
        if self.is_ui_thread() {
            self.confirm_on_ui.fetch_add(1, Ordering::SeqCst);
        }
        lock(&self.confirms).push(req.clone());
        *lock(&self.confirm_answer)
    }
    fn pick(&self, req: &Pick) -> Option<Vec<PathBuf>> {
        lock(&self.picks).push(req.clone());
        lock(&self.pick_answer).clone()
    }
    fn save_as(&self, req: &SaveAs) -> Option<PathBuf> {
        lock(&self.saves).push(req.clone());
        lock(&self.save_answer).clone()
    }
    fn notify(&self, notice: &Notice) {
        lock(&self.notices).push(notice.clone());
    }
    fn withdraw(&self, tag: &str) {
        lock(&self.withdrawn).push(tag.to_owned());
    }
    fn badge(&self, count: u32, attention: bool) {
        lock(&self.badges).push((count, attention));
    }
    fn attention(&self, kind: Attention) {
        lock(&self.attentions).push(kind);
    }
    fn tray_refresh(&self) {
        self.tray_refreshes.fetch_add(1, Ordering::SeqCst);
    }
    fn clipboard_text(&self) -> Option<String> {
        lock(&self.clipboard).clone()
    }
    fn set_clipboard_text(&self, text: &str) -> bool {
        *lock(&self.clipboard) = Some(text.to_owned());
        true
    }
    fn clipboard_image_png(&self) -> Option<Vec<u8>> {
        lock(&self.clipboard_png).clone()
    }
    fn set_clipboard_image(&self, bytes: &[u8]) -> bool {
        lock(&self.clipboard_images).push(bytes.to_vec());
        true
    }
    fn window_background(&self, hex: &str) {
        lock(&self.backgrounds).push(hex.to_owned());
    }
    fn open_url(&self, url: &str) -> bool {
        lock(&self.urls).push(url.to_owned());
        true
    }
    fn open_path(&self, path: &Path) -> bool {
        lock(&self.opened).push(path.to_path_buf());
        true
    }
    fn reveal(&self, path: &Path) -> bool {
        lock(&self.revealed).push(path.to_path_buf());
        true
    }
    fn capture(&self, what: &Capture) -> Option<Vec<u8>> {
        lock(&self.captures).push(what.clone());
        lock(&self.capture_answer).clone()
    }
    fn user_dir(&self, dir: UserDir) -> Option<PathBuf> {
        lock(&self.dirs).iter().find(|(d, _)| *d == dir).map(|(_, p)| p.clone())
    }
    fn resource(&self, rel: &str) -> Option<PathBuf> {
        lock(&self.resources).as_ref().map(|root| root.join(rel))
    }
    fn login_item(&self, set: Option<bool>) -> Option<bool> {
        let mut login = lock(&self.login);
        if let Some(on) = set {
            *login = Some(on);
        }
        *login
    }
    fn read_page_storage(&self, _deadline: Duration) -> Option<Map<String, Value>> {
        lock(&self.page_storage).clone()
    }
    fn quit(&self, restart: bool) {
        lock(&self.quits).push(restart);
    }
    fn font_installed(&self, family: &str) -> bool {
        lock(&self.fonts).iter().any(|f| f == family)
    }
    fn window_focused(&self) -> bool {
        self.focused.load(Ordering::SeqCst)
    }
}

#[derive(Default)]
pub struct FakeEffects {
    pub focused: AtomicUsize,
    pub reveals: Mutex<Vec<(String, bool)>>,
    pub dialogs: Mutex<Vec<NativeDialog>>,
    pub revs: Mutex<Vec<u64>>,
}

impl FakeEffects {
    pub fn new() -> Self {
        Self::default()
    }
}

impl UiEffects for FakeEffects {
    fn focus_window(&self) {
        self.focused.fetch_add(1, Ordering::SeqCst);
    }
    fn reveal_pane(&self, pane_key: &str, focus: bool) {
        lock(&self.reveals).push((pane_key.to_owned(), focus));
    }
    fn open_dialog(&self, dialog: NativeDialog) {
        lock(&self.dialogs).push(dialog);
    }
    fn workspace_changed(&self, rev: u64) {
        lock(&self.revs).push(rev);
    }
}

#[cfg(test)]
pub fn temp_core(tag: &str) -> (std::sync::Arc<crate::core::HostCore>, std::path::PathBuf) {
    let dir = crate::config::test_temp_dir().join(format!("orrery-hc-{tag}-{}-{}", std::process::id(), crate::config::random_hex(4)));
    let _ = std::fs::remove_dir_all(&dir);
    let data = dir.to_string_lossy().into_owned();
    let get = move |k: &str| match k {
        "CCM_DATA_DIR" => Some(data.clone()),
        "CCM_PORT" => Some("0".to_owned()),
        _ => None,
    };
    let core = crate::core::HostCore::prepare(crate::core::HostConfig {
        version: "9.9.9".into(),
        serve: core_serve::config::ServeConfig::from_vars(&get, true).expect("serve config"),
        data_dir: dir.clone(),
        core_bin: dir.join("orrery-core"),
        port: 4555,
        app_key: "k".into(),
    })
    .expect("prepare");
    (core, dir)
}

#[derive(Clone, Debug, PartialEq)]
pub struct WorkspaceCall {
    pub action: WorkspaceAction,
    pub args: Value,
    pub caller: Caller,
    pub deadline: Duration,
}

#[derive(Default)]
pub struct FakeWorkspace {
    pub ready: AtomicBool,
    pub replies: Mutex<Vec<(WorkspaceAction, Value)>>,
    pub calls: Mutex<Vec<WorkspaceCall>>,
    pub focus_ok: AtomicBool,
    pub focused: Mutex<Vec<String>>,
    pub save_ok: AtomicBool,
    pub saves: AtomicUsize,
}

impl FakeWorkspace {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn online(self) -> Self {
        self.ready.store(true, Ordering::SeqCst);
        self
    }

    pub fn reply(self, action: WorkspaceAction, value: Value) -> Self {
        lock(&self.replies).push((action, value));
        self
    }

    pub fn calls(&self) -> Vec<WorkspaceCall> {
        lock(&self.calls).clone()
    }
}

impl WorkspaceHost for FakeWorkspace {
    fn ready(&self) -> bool {
        self.ready.load(Ordering::SeqCst)
    }
    fn ask(&self, action: WorkspaceAction, args: Value, caller: &Caller, deadline: Duration) -> Asked {
        lock(&self.calls).push(WorkspaceCall { action, args, caller: caller.clone(), deadline });
        lock(&self.replies).iter().find(|(a, _)| *a == action).map_or(Asked::Offline, |(_, v)| Asked::Reply(v.clone()))
    }
    fn focus_terminal(&self, terminal: &str, _deadline: Duration) -> bool {
        lock(&self.focused).push(terminal.to_owned());
        self.focus_ok.load(Ordering::SeqCst)
    }
    fn save_all_editors(&self, _deadline: Duration) -> bool {
        self.saves.fetch_add(1, Ordering::SeqCst);
        self.save_ok.load(Ordering::SeqCst)
    }
}
