use super::root::Root;
use crate::features::settings::SettingsPage;
use super::dialog_wait::{Waited, within};
use crate::host::bridge::{DIALOG_WAIT, UiCall, UiFlags};
use crate::window::deliver::Door;
use gpui::{AsyncWindowContext, ClipboardEntry, ClipboardItem, Context, Image, ImageFormat, PathPromptOptions, PromptLevel, WeakEntity, Window};
use host_core::facade::{DialogKind, Pick, SaveAs};
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::Ordering;

fn level(kind: DialogKind) -> PromptLevel {
    match kind {
        DialogKind::Info => PromptLevel::Info,
        DialogKind::Warning => PromptLevel::Warning,
        DialogKind::Error => PromptLevel::Critical,
    }
}

fn pick_options(p: &Pick) -> PathPromptOptions {
    PathPromptOptions { files: !p.folder, directories: p.folder, multiple: p.multiple, prompt: p.title.clone().map(Into::into) }
}

fn save_dir(s: &SaveAs) -> PathBuf {
    s.start.clone().or_else(dirs::home_dir).unwrap_or_default()
}

fn relay<X: Send + 'static>(answer: impl std::future::Future<Output = Option<X>> + Send + 'static, send: impl FnOnce(Option<X>) + 'static, cx: &mut Context<Root>) {
    let exec = cx.background_executor().clone();
    cx.spawn(async move |this, cx| match within(answer, DIALOG_WAIT, &exec).await {
        Waited::Done(got) => send(got),
        Waited::Expired => {
            send(None);
            let _ = this.update(cx, |root, cx| {
                let text = crate::ui::i18n::t(cx, "host.dialog.expired").to_string();
                root.note_toast(text, cx);
            });
        }
    })
    .detach();
}

fn handle(root: &mut Root, call: UiCall, window: &mut Window, cx: &mut Context<Root>) {
    match call {
        UiCall::Select(id) => {
            crate::window::visibility::reveal(window);
            root.open_pane_or_session(&id, window, cx);
        }
        UiCall::WorkspaceChanged => root.workspace.read(cx).poke_panes(),
        UiCall::ShowMain => {
            crate::window::visibility::reveal(window);
            crate::ui::motion::refresh_os(cx);
        }
        UiCall::Clipboard(reply) => {
            let _ = reply.send(cx.read_from_clipboard().and_then(|c| c.text()));
        }
        UiCall::SetClipboard(text) => cx.write_to_clipboard(ClipboardItem::new_string(text)),
        UiCall::OpenUrl(url) => cx.open_url(&url),
        UiCall::OpenPath(p) => cx.open_with_system(&p),
        UiCall::Reveal(p) => cx.reveal_path(&p),
        UiCall::Confirm(req, reply) => {
            #[cfg(feature = "e2e")]
            if let Some(i) = crate::e2e::probe::answer_confirm(&req.title, req.buttons.len(), req.cancel) {
                let _ = reply.send(Some(i));
                return;
            }
            let buttons: Vec<&str> = req.buttons.iter().map(String::as_str).collect();
            let detail = (!req.detail.is_empty()).then_some(req.detail.as_str());
            let answer = window.prompt(level(req.kind), &req.title, detail, &buttons, cx);
            relay(async move { answer.await.ok() }, move |picked| {
                let _ = reply.send(picked);
            }, cx);
        }
        UiCall::Pick(req, reply) => {
            #[cfg(feature = "e2e")]
            if let Some(paths) = crate::e2e::probe::answer_paths(req.title.as_deref().unwrap_or_default()) {
                let _ = reply.send(Some(paths));
                return;
            }
            let answer = cx.prompt_for_paths(pick_options(&req));
            let (filters, folder) = (req.filters.clone(), req.folder);
            relay(
                async move { answer.await.ok().and_then(Result::ok).flatten() },
                move |paths| {
                    let _ = reply.send(paths.and_then(|p| crate::host::filters::picked(p, &filters, folder)));
                },
                cx,
            );
        }
        UiCall::SaveAs(req, reply) => {
            #[cfg(feature = "e2e")]
            if let Some(path) = crate::e2e::probe::answer_paths(req.title.as_deref().unwrap_or_default()).and_then(|p| p.into_iter().next()) {
                let _ = reply.send(Some(path));
                return;
            }
            let answer = cx.prompt_for_new_path(&save_dir(&req), req.name.as_deref());
            let filters = req.filters.clone();
            relay(
                async move { answer.await.ok().and_then(Result::ok).flatten() },
                move |path| {
                    let _ = reply.send(path.map(|p| crate::host::filters::saved(p, &filters)));
                },
                cx,
            );
        }
        UiCall::Settings(page) => {
            let page = page.as_deref().and_then(SettingsPage::parse).unwrap_or(SettingsPage::General);
            crate::window::visibility::reveal(window);
            root.open_settings_page(page, window, cx);
        }
        UiCall::Quit => {
            crate::features::files::registry::approve_exit(cx);
            cx.quit();
        }
        UiCall::Badge(count, attention) => {
            if let Some(o) = &root.os {
                o.badge(count as usize, attention);
            }
        }
        UiCall::Flash(kind) => {
            if let Some(o) = &root.os
                && crate::os::should_flash(kind, window.is_window_active())
            {
                o.flash(kind);
            }
        }
        UiCall::TrayRefresh => {
            let vm = root.vm.clone();
            if let Some(o) = root.os.as_mut() {
                o.refresh(vm.read(cx), cx);
            }
        }
        UiCall::ClipboardImage(reply) => {
            let _ = reply.send(cx.read_from_clipboard().and_then(png_of));
        }
        UiCall::Toasts(payload) => root.set_toasts(super::toasts::parse(&payload), cx),
        UiCall::Event(name, payload) => crate::vm::channels::publish(&name, payload, cx),
        UiCall::SetClipboardImage(bytes) => cx.write_to_clipboard(ClipboardItem::new_image(&Image::from_bytes(ImageFormat::Png, bytes))),
    }
}

fn png_of(item: ClipboardItem) -> Option<Vec<u8>> {
    item.into_entries().find_map(|e| match e {
        ClipboardEntry::Image(img) if img.format == ImageFormat::Png => Some(img.bytes),
        _ => None,
    })
}

async fn pump(rx: async_channel::Receiver<UiCall>, door: Door, this: WeakEntity<Root>, cx: &mut AsyncWindowContext) {
    while let Ok(call) = rx.recv().await {
        let root = this.clone();
        let sent = door.deliver(cx, move |window, cx| {
            let _ = root.update(cx, |root, cx| handle(root, call, window, cx));
        });
        if sent.await.is_err() {
            break;
        }
    }
}

impl Root {
    pub fn attach_host(&mut self, rx: async_channel::Receiver<UiCall>, flags: Arc<UiFlags>, window: &mut Window, cx: &mut Context<Self>) {
        flags.focused.store(window.is_window_active(), Ordering::SeqCst);
        let sub = cx.observe_window_activation(window, move |_, window, _| {
            flags.focused.store(window.is_window_active(), Ordering::SeqCst);
        });
        self.keep(sub);
        self.adopt_sync(cx);
        let door = Door::of(window, cx);
        cx.spawn_in(window, async move |this, cx| pump(rx, door, this, cx).await).detach();
    }
}
