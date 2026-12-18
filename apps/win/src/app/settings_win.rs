use super::keymap::shortcut_rows;
use super::root::{Page, Root};
use crate::features::settings::{AboutInfo, SettingsEvent, SettingsPage, SettingsView, ShortcutItem};
use gpui::{App, AppContext, Context, Global, Window, WindowHandle};

struct SettingsRoute(WindowHandle<Root>);

impl Global for SettingsRoute {}

pub fn about_info() -> AboutInfo {
    AboutInfo {
        version: crate::boot::single::version().to_owned(),
        build: format!("{} {}", if cfg!(debug_assertions) { "debug" } else { "release" }, std::env::consts::ARCH),
        prefs_dir: crate::vm::prefs::dir().map(|d| d.to_string_lossy().into_owned()),
        gpui: "gpui-pre 0.3.16, gpui-kit 0.13.0".to_owned(),
    }
}

pub fn shortcut_items() -> Vec<ShortcutItem> {
    let mut rows = shortcut_rows();
    rows.sort_by_key(|r| r.scope != "keys.scope.app");
    rows.into_iter().map(|r| ShortcutItem { key: r.key, keys: r.keys, scope: r.scope }).collect()
}

pub(super) fn bind_route(window: &Window, cx: &mut App) {
    if let Some(h) = window.window_handle().downcast::<Root>() {
        cx.set_global(SettingsRoute(h));
    }
}

pub fn open_settings(cx: &mut App, page: SettingsPage) {
    let Some(h) = cx.try_global::<SettingsRoute>().map(|r| r.0) else { return };
    cx.defer(move |cx| {
        let _ = h.update(cx, |root, window, cx| root.open_settings_page(page, window, cx));
    });
}

impl Root {
    pub fn open_settings_page(&mut self, page: SettingsPage, window: &mut Window, cx: &mut Context<Self>) {
        if self.compact {
            self.set_compact(false, window, cx);
        }
        self.overlay = None;
        if self.page != Page::Settings {
            self.settings_back = self.page;
        }
        match &self.settings {
            Some((v, _)) => v.update(cx, |v, cx| v.set_page(page, cx)),
            None => {
                let view = cx.new(|cx| SettingsView::new(page, shortcut_items(), about_info(), cx));
                let sub = cx.subscribe_in(&view, window, |this, _, ev: &SettingsEvent, window, cx| match ev {
                    SettingsEvent::Back => this.close_settings(window, cx),
                });
                self.settings = Some((view, sub));
            }
        }
        self.show_page(Page::Settings, window, cx);
    }

    pub fn close_settings(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.page == Page::Settings {
            let back = if self.settings_back == Page::Settings { Page::Workspace } else { self.settings_back };
            self.show_page(back, window, cx);
        }
    }
}
