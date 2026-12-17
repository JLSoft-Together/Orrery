use super::keymap::shortcut_rows;
use crate::features::settings::{AboutInfo, SettingsPage, SettingsView, ShortcutItem};
use crate::ui::i18n::t;
use crate::ui::tokens::Size;
use gpui::{AnyWindowHandle, App, AppContext, Bounds, Focusable, Global, TitlebarOptions, WindowBounds, WindowHandle, WindowOptions, size};

#[derive(Default)]
struct SettingsWindow(Option<WindowHandle<SettingsView>>);

impl Global for SettingsWindow {}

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

pub fn open_settings(cx: &mut App, page: SettingsPage, on_open: impl FnOnce(AnyWindowHandle, &mut App) + 'static) {
    if let Some(h) = cx.try_global::<SettingsWindow>().and_then(|w| w.0)
        && h.update(cx, |v, window, cx| {
            v.set_page(page, cx);
            window.activate_window();
        })
        .is_ok()
    {
        on_open(h.into(), cx);
        return;
    }
    let title = t(cx, "settings.title");
    let options = WindowOptions {
        titlebar: Some(TitlebarOptions { title: Some(title), ..Default::default() }),
        window_bounds: Some(WindowBounds::Windowed(Bounds::centered(None, size(Size::SETTINGS_W, Size::SETTINGS_H), cx))),
        window_min_size: Some(size(Size::SETTINGS_W, Size::SETTINGS_H)),
        is_resizable: false,
        app_id: Some(crate::app::os_hub::aumid().into()),
        ..Default::default()
    };
    let opened = cx.open_window(options, move |window, cx| {
        let view = cx.new(|cx| SettingsView::new(page, shortcut_items(), about_info(), cx));
        let h = view.focus_handle(cx);
        window.focus(&h, cx);
        view
    });
    cx.spawn(async move |cx| {
        if let Ok(handle) = opened.await {
            cx.update(|cx| {
                cx.set_global(SettingsWindow(Some(handle)));
                on_open(handle.into(), cx);
            });
        }
    })
    .detach();
}
