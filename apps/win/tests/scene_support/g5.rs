use super::Scene;
use gpui::{AnyView, App, AppContext, Window};
use orrery_win::app::settings_win::{about_info, key_host, shortcut_items};
use orrery_win::features::settings::{SettingsPage, SettingsView};
use orrery_win::ui::kit::KeyInput;

fn keys_page(_: &mut Window, cx: &mut App) -> AnyView {
    let mut items = shortcut_items();
    if let Some(i) = items.iter_mut().find(|i| i.id.is_some()) {
        i.changed = true;
    }
    cx.new(|cx| SettingsView::new(SettingsPage::Shortcuts, items, about_info(), cx)).into()
}

fn keys_record(window: &mut Window, cx: &mut App) -> AnyView {
    let view = cx.new(|cx| {
        let mut v = SettingsView::new(SettingsPage::Shortcuts, shortcut_items(), about_info(), cx);
        v.set_key_host(key_host(), cx);
        v
    });
    let id = shortcut_items().into_iter().find_map(|i| i.id).unwrap_or_default();
    view.update(cx, |v, cx| {
        v.start_key_edit(&id, window, cx);
        v.feed_key(&KeyInput { key: "n", ctrl: true, alt: true, shift: false, platform: false }, window, cx);
    });
    view.into()
}

pub fn scenes() -> Vec<Scene> {
    vec![Scene::new("win-keys-page", keys_page), Scene::new("win-keys-record", keys_record)]
}
