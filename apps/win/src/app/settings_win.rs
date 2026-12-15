use crate::features::settings::SettingsView;
use crate::ui::i18n::t;
use crate::ui::tokens::Size;
use gpui::{AnyWindowHandle, App, AppContext, Bounds, Focusable, Global, TitlebarOptions, WindowBounds, WindowHandle, WindowOptions, size};

#[derive(Default)]
struct SettingsWindow(Option<WindowHandle<SettingsView>>);

impl Global for SettingsWindow {}

pub fn open_settings(cx: &mut App, on_open: impl FnOnce(AnyWindowHandle, &mut App) + 'static) {
    if let Some(h) = cx.try_global::<SettingsWindow>().and_then(|w| w.0)
        && h.update(cx, |_, window, _| window.activate_window()).is_ok()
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
        app_id: Some("dev.ccm.monitor".into()),
        ..Default::default()
    };
    let opened = cx.open_window(options, |window, cx| {
        let view = cx.new(SettingsView::new);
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
