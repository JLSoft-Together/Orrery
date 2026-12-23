use super::extras::{is_png, page_storage, resource_path};
use crate::vm::machines::{LOCAL_ID, SessionRef};
use crate::vm::notify::{Notification, Notifier, NotifyReply, clip};
use async_channel::{Receiver, Sender};
use host_core::facade::{Attention, Capture, Confirm, HostUi, NativeDialog, Notice, Pick, SaveAs, Target, UiEffects, UserDir};
use serde_json::{Map, Value};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::mpsc;
use std::thread::ThreadId;
use std::time::Duration;

pub const CLIPBOARD_WAIT: Duration = Duration::from_secs(2);
pub const DIALOG_WAIT: Duration = Duration::from_secs(300);

pub enum UiCall {
    Select(String),
    WorkspaceChanged,
    ShowMain,
    Clipboard(mpsc::Sender<Option<String>>),
    SetClipboard(String),
    OpenUrl(String),
    OpenPath(PathBuf),
    Reveal(PathBuf),
    Confirm(Confirm, mpsc::Sender<Option<usize>>),
    Pick(Pick, mpsc::Sender<Option<Vec<PathBuf>>>),
    SaveAs(SaveAs, mpsc::Sender<Option<PathBuf>>),
    Settings(Option<String>),
    Quit,
    Badge(u32, bool),
    Flash(crate::os::Flash),
    TrayRefresh,
    ClipboardImage(mpsc::Sender<Option<Vec<u8>>>),
    SetClipboardImage(Vec<u8>),
    Event(String, Value),
    Toasts(Value),
}

pub fn flash_of(kind: Attention) -> crate::os::Flash {
    match kind {
        Attention::Informational => crate::os::Flash::Once,
        Attention::Critical => crate::os::Flash::UntilFocus,
        Attention::Stop => crate::os::Flash::Stop,
    }
}

pub struct UiFlags {
    pub focused: AtomicBool,
    pub visible: AtomicBool,
}

pub struct WinUi {
    tx: Sender<UiCall>,
    main: ThreadId,
    flags: Arc<UiFlags>,
    notifier: Arc<dyn Notifier>,
    open_label: String,
    seq: AtomicU64,
}

pub struct WinEffects {
    tx: Sender<UiCall>,
}

pub fn bridge(notifier: Arc<dyn Notifier>, open_label: String) -> (Arc<WinUi>, Arc<WinEffects>, Receiver<UiCall>, Arc<UiFlags>) {
    let (tx, rx) = async_channel::unbounded();
    let flags = Arc::new(UiFlags { focused: AtomicBool::new(false), visible: AtomicBool::new(true) });
    let ui = WinUi { tx: tx.clone(), main: std::thread::current().id(), flags: flags.clone(), notifier, open_label, seq: AtomicU64::new(0) };
    (Arc::new(ui), Arc::new(WinEffects { tx }), rx, flags)
}

pub fn route_emit(event: &str, payload: &Value) -> Option<UiCall> {
    match (event, payload) {
        ("ccm:select", Value::String(id)) if !id.is_empty() => Some(UiCall::Select(id.clone())),
        (crate::app::toasts::EVENT, _) => Some(UiCall::Toasts(payload.clone())),
        (name, _) if crate::vm::channels::forwarded(name) => Some(UiCall::Event(name.to_owned(), payload.clone())),
        _ => None,
    }
}

pub fn session_of(link: Option<&str>) -> String {
    link.and_then(|l| l.rsplit('/').next()).filter(|s| !s.is_empty() && !s.contains(':')).unwrap_or_default().to_owned()
}

pub fn notification(n: &Notice, seq: u64, open_label: &str) -> Notification {
    let id = n.tag.clone().unwrap_or_else(|| format!("core-{seq}"));
    Notification {
        id,
        thread: "core".into(),
        title: clip(&n.title, 120),
        body: clip(&n.body, crate::vm::notify::BODY_MAX),
        session: SessionRef::new(LOCAL_ID, &session_of(n.link.as_deref())),
        security: false,
        open_label: open_label.to_owned(),
        actions: n.actions.iter().filter(|a| host_core::links::parse(&a.id, true).is_some()).take(crate::os::ACTIONS_MAX).map(|a| (clip(&a.label, 40), a.id.clone())).collect(),
        reply: n.reply.as_ref().map(|r| NotifyReply {
            pane_key: r.pane_key.clone(),
            item_id: r.item_id.clone(),
            stamp: r.stamp.clone(),
            placeholder: clip(&r.placeholder, 80),
            send_label: clip(&r.send_label, 40),
        }),
    }
}

pub fn user_dir(dir: UserDir) -> Option<PathBuf> {
    match dir {
        UserDir::Home => dirs::home_dir(),
        UserDir::Download => dirs::download_dir(),
        UserDir::Document => dirs::document_dir(),
        UserDir::Picture => dirs::picture_dir(),
        UserDir::Video => dirs::video_dir(),
        UserDir::Desktop => dirs::desktop_dir(),
        UserDir::Audio => dirs::audio_dir(),
        UserDir::AppData => dirs::data_dir(),
        UserDir::AppLocalData => dirs::data_local_dir(),
        UserDir::Config => dirs::config_dir(),
    }
}

impl WinUi {
    fn post(&self, call: UiCall) -> bool {
        self.tx.try_send(call).is_ok()
    }

    fn ask<T>(&self, wait: Duration, make: impl FnOnce(mpsc::Sender<T>) -> UiCall) -> Option<T> {
        debug_assert!(!self.is_ui_thread(), "blocking HostUi call on the UI thread");
        if self.is_ui_thread() {
            return None;
        }
        let (reply, rx) = mpsc::channel();
        if !self.post(make(reply)) {
            return None;
        }
        rx.recv_timeout(wait).ok()
    }
}

impl HostUi for WinUi {
    fn emit(&self, _target: Target, event: &str, payload: Value) {
        if let Some(call) = route_emit(event, &payload) {
            self.post(call);
        }
    }
    fn is_ui_thread(&self) -> bool {
        std::thread::current().id() == self.main
    }
    fn has_main(&self) -> bool {
        true
    }
    fn main_visible(&self) -> bool {
        self.flags.visible.load(Ordering::SeqCst)
    }
    fn show_main(&self) {
        self.post(UiCall::ShowMain);
    }
    fn confirm(&self, req: &Confirm) -> Option<usize> {
        self.ask(DIALOG_WAIT, |r| UiCall::Confirm(req.clone(), r)).flatten()
    }
    fn pick(&self, req: &Pick) -> Option<Vec<PathBuf>> {
        self.ask(DIALOG_WAIT, |r| UiCall::Pick(req.clone(), r)).flatten()
    }
    fn save_as(&self, req: &SaveAs) -> Option<PathBuf> {
        self.ask(DIALOG_WAIT, |r| UiCall::SaveAs(req.clone(), r)).flatten()
    }
    fn notify(&self, notice: &Notice) {
        let seq = self.seq.fetch_add(1, Ordering::SeqCst);
        self.notifier.post(&notification(notice, seq, &self.open_label));
    }
    fn withdraw(&self, tag: &str) {
        self.notifier.withdraw(tag, "core");
    }
    fn badge(&self, count: u32, attention: bool) {
        self.post(UiCall::Badge(count, attention));
    }
    fn attention(&self, kind: Attention) {
        self.post(UiCall::Flash(flash_of(kind)));
    }
    fn tray_refresh(&self) {
        self.post(UiCall::TrayRefresh);
    }
    fn clipboard_text(&self) -> Option<String> {
        self.ask(CLIPBOARD_WAIT, UiCall::Clipboard).flatten()
    }
    fn set_clipboard_text(&self, text: &str) -> bool {
        self.post(UiCall::SetClipboard(text.to_owned()))
    }
    fn clipboard_image_png(&self) -> Option<Vec<u8>> {
        self.ask(CLIPBOARD_WAIT, UiCall::ClipboardImage).flatten()
    }
    fn set_clipboard_image(&self, bytes: &[u8]) -> bool {
        is_png(bytes) && self.post(UiCall::SetClipboardImage(bytes.to_vec()))
    }
    fn window_background(&self, _hex: &str) {}
    fn open_url(&self, url: &str) -> bool {
        (url.starts_with("https://") || url.starts_with("http://")) && self.post(UiCall::OpenUrl(url.to_owned()))
    }
    fn open_path(&self, path: &Path) -> bool {
        self.post(UiCall::OpenPath(path.to_owned()))
    }
    fn reveal(&self, path: &Path) -> bool {
        self.post(UiCall::Reveal(path.to_owned()))
    }
    fn capture(&self, _what: &Capture) -> Option<Vec<u8>> {
        None
    }
    fn user_dir(&self, dir: UserDir) -> Option<PathBuf> {
        user_dir(dir)
    }
    fn resource(&self, rel: &str) -> Option<PathBuf> {
        let exe = std::env::current_exe().ok()?;
        resource_path(exe.parent()?, rel)
    }
    fn login_item(&self, set: Option<bool>) -> Option<bool> {
        crate::os::login_item(set)
    }
    fn read_page_storage(&self, _deadline: Duration) -> Option<Map<String, Value>> {
        page_storage(crate::vm::prefs::dir().as_deref())
    }
    fn quit(&self, _restart: bool) {
        self.post(UiCall::Quit);
    }
    fn font_installed(&self, family: &str) -> bool {
        crate::ui::fonts::installed(family)
    }
    fn window_focused(&self) -> bool {
        self.flags.focused.load(Ordering::SeqCst)
    }
}

impl UiEffects for WinEffects {
    fn focus_window(&self) {
        let _ = self.tx.try_send(UiCall::ShowMain);
    }
    fn reveal_pane(&self, pane_key: &str, _focus: bool) {
        let _ = self.tx.try_send(UiCall::Select(pane_key.to_owned()));
    }
    fn open_dialog(&self, dialog: NativeDialog) {
        let page = match dialog {
            NativeDialog::Settings { page } => page,
            NativeDialog::About => Some("about".into()),
            NativeDialog::Confirm(_) => return,
        };
        let _ = self.tx.try_send(UiCall::Settings(page));
    }
    fn workspace_changed(&self, _rev: u64) {
        let _ = self.tx.try_send(UiCall::WorkspaceChanged);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::vm::notify::RecordingNotifier;

    #[test]
    fn select_routes_and_other_events_are_ignored() {
        assert!(matches!(route_emit("ccm:select", &Value::from("t1")), Some(UiCall::Select(id)) if id == "t1"));
        assert!(route_emit("ccm:select", &Value::from("")).is_none());
        assert!(route_emit("ccm:select", &serde_json::json!({"id": 1})).is_none());
        assert!(route_emit("ccm:changes-updated", &Value::Null).is_none());
        let changed = serde_json::json!({"root": "/r", "paths": ["/r/a.md"]});
        assert!(matches!(route_emit("ccm:preview-changed", &changed), Some(UiCall::Event(name, p)) if name == "ccm:preview-changed" && p == changed));
    }

    #[test]
    fn toasts_event_routes_with_its_payload() {
        let payload = serde_json::json!({ "toasts": [] });
        assert!(matches!(route_emit("ccm:toasts", &payload), Some(UiCall::Toasts(p)) if p == payload));
    }

    #[test]
    fn notices_reuse_the_os_notifier_with_a_clipped_body() {
        let rec = Arc::new(RecordingNotifier::default());
        let (ui, fx, rx, flags) = bridge(rec.clone(), "Open".into());
        let mut n = Notice::plain("Build", &"x".repeat(900));
        n.link = Some("orrery://session/local/t9".into());
        ui.notify(&n);
        let got = rec.posted();
        assert_eq!(got.len(), 1);
        assert_eq!((got[0].session.id.as_str(), got[0].open_label.as_str(), got[0].id.as_str()), ("t9", "Open", "core-0"));
        assert!(got[0].body.chars().count() <= crate::vm::notify::BODY_MAX);
        assert!(ui.is_ui_thread());
        assert!(!ui.open_url("file:///etc/passwd"));
        assert!(ui.open_url("https://example.com"));
        ui.emit(Target::Main, "ccm:select", Value::from("t2"));
        fx.reveal_pane("t3", true);
        fx.open_dialog(NativeDialog::About);
        flags.focused.store(true, Ordering::SeqCst);
        assert!(ui.window_focused());
        let calls: Vec<UiCall> = std::iter::from_fn(|| rx.try_recv().ok()).collect();
        assert_eq!(calls.len(), 4);
        assert!(matches!(&calls[1], UiCall::Select(id) if id == "t2"));
        assert!(matches!(&calls[3], UiCall::Settings(Some(p)) if p == "about"));
    }

    #[test]
    fn badge_attention_tray_and_image_calls_reach_the_ui() {
        let rec = Arc::new(RecordingNotifier::default());
        let (ui, _fx, rx, _) = bridge(rec.clone(), "Open".into());
        ui.badge(3, true);
        ui.attention(Attention::Critical);
        ui.attention(Attention::Stop);
        ui.tray_refresh();
        assert!(!ui.set_clipboard_image(b"not a png"));
        assert!(ui.set_clipboard_image(b"\x89PNG\r\n\x1a\n\0"));
        ui.withdraw("tag-1");
        assert_eq!(rec.withdrawn(), [("tag-1".to_owned(), "core".to_owned())]);
        let calls: Vec<UiCall> = std::iter::from_fn(|| rx.try_recv().ok()).collect();
        assert!(matches!(calls[0], UiCall::Badge(3, true)));
        assert!(matches!(calls[1], UiCall::Flash(crate::os::Flash::UntilFocus)));
        assert!(matches!(calls[2], UiCall::Flash(crate::os::Flash::Stop)));
        assert!(matches!(calls[3], UiCall::TrayRefresh));
        assert!(matches!(&calls[4], UiCall::SetClipboardImage(b) if b.len() == 9));
        assert_eq!(calls.len(), 5);
        assert_eq!(flash_of(Attention::Informational), crate::os::Flash::Once);
        assert!(ui.resource("../etc").is_none());
    }

    #[test]
    fn a_core_thread_waits_for_the_ui_and_gives_up_after_the_deadline() {
        let rec = Arc::new(RecordingNotifier::default());
        let (ui, _fx, rx, _) = bridge(rec, "Open".into());
        let worker = std::thread::spawn(move || ui.clipboard_text());
        match rx.recv_blocking() {
            Ok(UiCall::Clipboard(reply)) => reply.send(Some("hi".into())).unwrap_or_default(),
            _ => panic!("expected a clipboard call"),
        }
        assert_eq!(worker.join().ok().flatten().as_deref(), Some("hi"));
        assert_eq!(session_of(Some("orrery://session/local/abc")), "abc");
        assert_eq!(session_of(None), "");
        assert!(user_dir(UserDir::Home).is_some());
    }

    #[cfg(debug_assertions)]
    #[test]
    #[should_panic(expected = "blocking HostUi call on the UI thread")]
    fn blocking_calls_on_the_ui_thread_assert_in_debug() {
        let (ui, _fx, _rx, _) = bridge(Arc::new(RecordingNotifier::default()), "Open".into());
        let _ = ui.clipboard_text();
    }

    #[cfg(not(debug_assertions))]
    #[test]
    fn blocking_calls_on_the_ui_thread_return_none_in_release() {
        let (ui, _fx, _rx, _) = bridge(Arc::new(RecordingNotifier::default()), "Open".into());
        assert!(ui.clipboard_text().is_none());
        assert!(ui.confirm(&Confirm { title: "t".into(), detail: String::new(), buttons: vec!["OK".into()], cancel: 0, kind: host_core::facade::DialogKind::Info }).is_none());
    }

    #[test]
    fn dialogs_from_a_core_thread_carry_the_request_and_the_answer_back() {
        let (ui, _fx, rx, _) = bridge(Arc::new(RecordingNotifier::default()), "Open".into());
        let ui2 = ui.clone();
        let worker = std::thread::spawn(move || {
            let picked = ui2.pick(&Pick { title: None, folder: false, multiple: true, start: None, filters: Vec::new(), create_dirs: false });
            let saved = ui2.save_as(&SaveAs { title: None, start: None, name: Some("a.md".into()), filters: Vec::new() });
            let asked = ui2.confirm(&Confirm {
                title: "t".into(),
                detail: String::new(),
                buttons: vec!["OK".into(), "No".into()],
                cancel: 1,
                kind: host_core::facade::DialogKind::Warning,
            });
            (picked, saved, asked)
        });
        for _ in 0..3 {
            match rx.recv_blocking() {
                Ok(UiCall::Pick(_, r)) => r.send(Some(vec![PathBuf::from("/x/a")])).unwrap_or_default(),
                Ok(UiCall::SaveAs(req, r)) => r.send(req.name.map(PathBuf::from)).unwrap_or_default(),
                Ok(UiCall::Confirm(req, r)) => r.send(Some(req.cancel)).unwrap_or_default(),
                _ => panic!("unexpected call"),
            }
        }
        let (picked, saved, asked) = worker.join().expect("worker");
        assert_eq!(picked, Some(vec![PathBuf::from("/x/a")]));
        assert_eq!(saved, Some(PathBuf::from("a.md")));
        assert_eq!(asked, Some(1));
    }
}
