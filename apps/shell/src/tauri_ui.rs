use std::path::{Path, PathBuf};
use std::thread::ThreadId;
use std::time::Duration;

use host_core::{Attention, Capture, Confirm, DialogKind, HostUi, Notice, Pick, SaveAs, Target, UserDir};
use serde_json::{json, Map, Value};
use tauri::path::BaseDirectory;
use tauri::{AppHandle, Emitter, Manager, UserAttentionType};
use tauri_plugin_dialog::{DialogExt, FileDialogBuilder, FilePath, MessageDialogButtons, MessageDialogKind, MessageDialogResult};
use tauri_plugin_notification::NotificationExt;
use tauri_plugin_opener::OpenerExt;

use crate::state::MAIN;
use crate::window::COMPACT;

pub struct TauriUi {
    app: AppHandle,
    ui_thread: ThreadId,
}

impl TauriUi {
    pub fn new(app: AppHandle) -> TauriUi {
        TauriUi { app, ui_thread: std::thread::current().id() }
    }

    fn file_dialog(&self, title: Option<&String>, start: Option<&PathBuf>, filters: &[(String, Vec<String>)]) -> FileDialogBuilder<tauri::Wry> {
        let mut d = self.app.dialog().file();
        if let Some(t) = title {
            d = d.set_title(t);
        }
        if let Some(dir) = start {
            d = d.set_directory(dir);
        }
        for (name, exts) in filters {
            let exts: Vec<&str> = exts.iter().map(String::as_str).collect();
            d = d.add_filter(name, &exts);
        }
        if let Some(w) = self.app.get_webview_window(MAIN) {
            d = d.set_parent(&w);
        }
        d
    }
}

fn dialog_kind(kind: DialogKind) -> MessageDialogKind {
    match kind {
        DialogKind::Info => MessageDialogKind::Info,
        DialogKind::Warning => MessageDialogKind::Warning,
        DialogKind::Error => MessageDialogKind::Error,
    }
}

fn dialog_buttons(buttons: &[String]) -> MessageDialogButtons {
    match buttons {
        [] => MessageDialogButtons::Ok,
        [ok] => MessageDialogButtons::OkCustom(ok.clone()),
        [ok, cancel] => MessageDialogButtons::OkCancelCustom(ok.clone(), cancel.clone()),
        [yes, no, cancel, ..] => MessageDialogButtons::YesNoCancelCustom(yes.clone(), no.clone(), cancel.clone()),
    }
}

fn answer_index(result: &MessageDialogResult, buttons: &[String], cancel: usize) -> usize {
    match result {
        MessageDialogResult::Yes | MessageDialogResult::Ok => 0,
        MessageDialogResult::No => 1,
        MessageDialogResult::Custom(s) => buttons.iter().position(|b| b == s).unwrap_or(cancel),
        MessageDialogResult::Cancel => cancel,
    }
}

fn into_paths(picked: Vec<FilePath>) -> Vec<PathBuf> {
    picked.into_iter().filter_map(|p| p.into_path().ok()).collect()
}

#[cfg(target_os = "macos")]
pub fn mac_confirm(app: &AppHandle, req: &Confirm) -> Option<usize> {
    use objc2::MainThreadMarker;
    let req = req.clone();
    let run = move |mtm: MainThreadMarker| -> usize {
        use objc2_app_kit::{NSAlert, NSAlertFirstButtonReturn, NSAlertStyle};
        use objc2_foundation::NSString;
        let alert = NSAlert::new(mtm);
        alert.setAlertStyle(match req.kind {
            DialogKind::Info => NSAlertStyle::Informational,
            DialogKind::Warning => NSAlertStyle::Warning,
            DialogKind::Error => NSAlertStyle::Critical,
        });
        alert.setMessageText(&NSString::from_str(&req.title));
        alert.setInformativeText(&NSString::from_str(&req.detail));
        for (i, label) in req.buttons.iter().enumerate() {
            let button = alert.addButtonWithTitle(&NSString::from_str(label));
            if i == req.cancel && i > 0 {
                button.setKeyEquivalent(&NSString::from_str("\u{1b}"));
            }
        }
        let picked = alert.runModal() - NSAlertFirstButtonReturn;
        usize::try_from(picked).ok().filter(|i| *i < req.buttons.len().max(1)).unwrap_or(req.cancel)
    };
    if let Some(mtm) = MainThreadMarker::new() {
        return Some(run(mtm));
    }
    let (tx, rx) = std::sync::mpsc::channel();
    app.run_on_main_thread(move || {
        if let Some(mtm) = MainThreadMarker::new() {
            let _ = tx.send(run(mtm));
        }
    })
    .ok()?;
    rx.recv().ok()
}

impl HostUi for TauriUi {
    fn emit(&self, target: Target, event: &str, payload: Value) {
        match target {
            Target::Pages => {
                for label in [MAIN, COMPACT] {
                    if self.app.get_webview_window(label).is_some() {
                        let _ = self.app.emit_to(label, event, payload.clone());
                    }
                }
            }
            Target::Main => {
                let _ = self.app.emit_to(MAIN, event, payload);
            }
            Target::Owner(label) => {
                let _ = self.app.emit_to(label.as_str(), event, payload);
            }
        }
    }

    fn is_ui_thread(&self) -> bool {
        std::thread::current().id() == self.ui_thread
    }

    fn has_main(&self) -> bool {
        self.app.get_webview_window(MAIN).is_some()
    }

    fn main_visible(&self) -> bool {
        self.app.get_webview_window(MAIN).is_some_and(|w| w.is_visible().unwrap_or(true))
    }

    fn show_main(&self) {
        crate::window::show_main(&self.app);
    }

    fn confirm(&self, req: &Confirm) -> Option<usize> {
        #[cfg(target_os = "macos")]
        if let Some(answer) = mac_confirm(&self.app, req) {
            return Some(answer);
        }
        let message = if req.detail.is_empty() { req.title.clone() } else { format!("{}\n\n{}", req.title, req.detail) };
        let mut d = self.app.dialog().message(message).title("Orrery").kind(dialog_kind(req.kind)).buttons(dialog_buttons(&req.buttons));
        if let Some(w) = self.app.get_webview_window(MAIN) {
            d = d.parent(&w);
        }
        if req.buttons.len() <= 2 {
            return Some(if d.blocking_show() { 0 } else { req.cancel });
        }
        Some(answer_index(&d.blocking_show_with_result(), &req.buttons, req.cancel))
    }

    fn pick(&self, req: &Pick) -> Option<Vec<PathBuf>> {
        let mut d = self.file_dialog(req.title.as_ref(), req.start.as_ref(), &req.filters);
        if req.create_dirs {
            d = d.set_can_create_directories(true);
        }
        let picked = match (req.folder, req.multiple) {
            (true, true) => d.blocking_pick_folders()?,
            (true, false) => vec![d.blocking_pick_folder()?],
            (false, true) => d.blocking_pick_files()?,
            (false, false) => vec![d.blocking_pick_file()?],
        };
        Some(into_paths(picked))
    }

    fn save_as(&self, req: &SaveAs) -> Option<PathBuf> {
        let mut d = self.file_dialog(req.title.as_ref(), req.start.as_ref(), &req.filters);
        if let Some(name) = &req.name {
            d = d.set_file_name(name);
        }
        d.blocking_save_file()?.into_path().ok()
    }

    fn notify(&self, notice: &Notice) {
        if notice.tag.is_some() {
            #[cfg(windows)]
            crate::toast::show(&self.app, notice);
            #[cfg(not(windows))]
            crate::mac_note::show(&self.app, notice);
            return;
        }
        let _ = self.app.notification().builder().title(&notice.title).body(&notice.body).show();
    }

    fn withdraw(&self, tag: &str) {
        #[cfg(windows)]
        crate::toast::hide(&self.app, tag);
        #[cfg(not(windows))]
        crate::mac_note::hide(&self.app, tag);
    }

    fn badge(&self, count: u32, attention: bool) {
        crate::badge::apply(&self.app, count, attention);
    }

    fn attention(&self, kind: Attention) {
        let Some(w) = self.app.get_webview_window(MAIN) else { return };
        let _ = w.request_user_attention(match kind {
            Attention::Informational => Some(UserAttentionType::Informational),
            Attention::Critical => Some(UserAttentionType::Critical),
            Attention::Stop => None,
        });
    }

    fn tray_refresh(&self) {
        crate::tray::refresh(&self.app);
    }

    fn clipboard_text(&self) -> Option<String> {
        arboard::Clipboard::new().and_then(|mut c| c.get_text()).ok()
    }

    fn set_clipboard_text(&self, text: &str) -> bool {
        arboard::Clipboard::new().and_then(|mut c| c.set_text(text.to_owned())).is_ok()
    }

    fn clipboard_image_png(&self) -> Option<Vec<u8>> {
        let img = arboard::Clipboard::new().and_then(|mut c| c.get_image()).ok()?;
        let rgba = image::RgbaImage::from_raw(u32::try_from(img.width).ok()?, u32::try_from(img.height).ok()?, img.bytes.into_owned())?;
        let mut out = std::io::Cursor::new(Vec::new());
        rgba.write_to(&mut out, image::ImageFormat::Png).ok()?;
        Some(out.into_inner())
    }

    fn set_clipboard_image(&self, bytes: &[u8]) -> bool {
        crate::capture::clipboard_png(bytes)
    }

    fn window_background(&self, hex: &str) {
        crate::window::set_background_all(&self.app, hex);
    }

    fn open_url(&self, url: &str) -> bool {
        self.app.opener().open_url(url, None::<&str>).is_ok()
    }

    fn open_path(&self, path: &Path) -> bool {
        self.app.opener().open_path(path.to_string_lossy(), None::<&str>).is_ok()
    }

    fn reveal(&self, path: &Path) -> bool {
        self.app.opener().reveal_item_in_dir(path).is_ok()
    }

    fn capture(&self, what: &Capture) -> Option<Vec<u8>> {
        match what {
            Capture::MainWindow => crate::native::capture(&self.app.get_webview(MAIN)?).ok(),
            Capture::Rect { owner, x, y, w, h } => {
                crate::shot::capture_rect(&self.app.get_webview(owner)?, &json!({ "x": x, "y": y, "width": w, "height": h }))
            }
            Capture::Guest { owner, id } => {
                let id = id.parse::<u64>().ok()?;
                if self.app.state::<crate::guest::Guests>().owner(id).as_deref() != Some(owner.as_str()) {
                    return None;
                }
                crate::native::capture(&self.app.get_webview(&crate::guest::label(id))?).ok()
            }
        }
    }

    fn user_dir(&self, dir: UserDir) -> Option<PathBuf> {
        let path = self.app.path();
        match dir {
            UserDir::Home => path.home_dir(),
            UserDir::Download => path.download_dir(),
            UserDir::Document => path.document_dir(),
            UserDir::Picture => path.picture_dir(),
            UserDir::Video => path.video_dir(),
            UserDir::Desktop => path.desktop_dir(),
            UserDir::Audio => path.audio_dir(),
            UserDir::AppData => path.app_data_dir(),
            UserDir::AppLocalData => path.app_local_data_dir(),
            UserDir::Config => path.config_dir(),
        }
        .ok()
    }

    fn resource(&self, rel: &str) -> Option<PathBuf> {
        self.app.path().resolve(rel, BaseDirectory::Resource).ok()
    }

    fn login_item(&self, set: Option<bool>) -> Option<bool> {
        if !crate::tray::login_supported() {
            return None;
        }
        Some(match set {
            Some(on) => crate::tray::set_open_at_login(&self.app, on),
            None => crate::tray::open_at_login(&self.app),
        })
    }

    fn read_page_storage(&self, deadline: Duration) -> Option<Map<String, Value>> {
        crate::hosts::read_local(&self.app, deadline)
    }

    fn quit(&self, restart: bool) {
        if restart {
            self.app.restart();
        }
        self.app.exit(0);
    }

    fn font_installed(&self, _family: &str) -> bool {
        false
    }

    fn window_focused(&self) -> bool {
        self.app.get_webview_window(MAIN).is_some_and(|w| w.is_visible().unwrap_or(false) && !w.is_minimized().unwrap_or(false) && w.is_focused().unwrap_or(false))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn labels(v: &[&str]) -> Vec<String> {
        v.iter().map(|s| (*s).to_owned()).collect()
    }

    #[test]
    fn dialog_buttons_follow_the_count() {
        assert!(matches!(dialog_buttons(&[]), MessageDialogButtons::Ok));
        assert!(matches!(dialog_buttons(&labels(&["Go"])), MessageDialogButtons::OkCustom(ref a) if a == "Go"));
        assert!(matches!(dialog_buttons(&labels(&["Go", "No"])), MessageDialogButtons::OkCancelCustom(ref a, ref b) if a == "Go" && b == "No"));
        assert!(matches!(
            dialog_buttons(&labels(&["A", "B", "C"])),
            MessageDialogButtons::YesNoCancelCustom(ref a, ref b, ref c) if a == "A" && b == "B" && c == "C"
        ));
    }

    #[test]
    fn three_button_answers_map_like_agent_confirm() {
        let b = labels(&["Keep", "Move", "Cancel"]);
        assert_eq!(answer_index(&MessageDialogResult::Yes, &b, 2), 0);
        assert_eq!(answer_index(&MessageDialogResult::No, &b, 2), 1);
        assert_eq!(answer_index(&MessageDialogResult::Custom("Keep".into()), &b, 2), 0);
        assert_eq!(answer_index(&MessageDialogResult::Custom("Move".into()), &b, 2), 1);
        assert_eq!(answer_index(&MessageDialogResult::Custom("Cancel".into()), &b, 2), 2);
        assert_eq!(answer_index(&MessageDialogResult::Custom("?".into()), &b, 2), 2);
        assert_eq!(answer_index(&MessageDialogResult::Cancel, &b, 2), 2);
    }
}
