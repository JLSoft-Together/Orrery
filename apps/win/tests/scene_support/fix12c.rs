use super::{Scene, fixture_root};
use gpui::{AnyView, App, AppContext, Window};
use orrery_win::app::settings_win::{about_info, shortcut_items};
use orrery_win::app::toasts::parse;
use orrery_win::features::settings::{SettingsPage, SettingsView};
use orrery_win::ui::kit::CodeEditor;
use serde_json::json;

fn toast_stack(window: &mut Window, cx: &mut App) -> AnyView {
    let root = fixture_root(window, cx);
    let rows = parse(&json!({ "toasts": [
        { "id": "a", "input": { "kind": "info", "title": "Saved", "text": "Layout 'review' stored" } },
        { "id": "b", "input": { "kind": "warning", "title": "Disk almost full", "text": "Free space is under 5 GB" } },
        { "id": "c", "input": { "kind": "break", "title": "Take a break", "text": "You have been working for 90 minutes", "actions": [{ "id": "snooze", "label": "Snooze", "primary": true }, { "id": "skip", "label": "Skip", "primary": false }] } }
    ] }));
    root.update(cx, |r, cx| r.set_toasts(rows, cx));
    root.into()
}

fn settings_shortcuts(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|cx| SettingsView::new(SettingsPage::Shortcuts, shortcut_items(), about_info(), cx)).into()
}

fn editor_scroll(_: &mut Window, cx: &mut App) -> AnyView {
    let text: String = (0..160).map(|i| format!("fn line_{i}() -> u32 {{ {i} }}\n")).collect();
    cx.new(|cx| CodeEditor::new("a.rs", &text, cx)).into()
}

pub fn scenes() -> Vec<Scene> {
    vec![Scene::new("win-toast-stack", toast_stack), Scene::new("win-settings-shortcuts", settings_shortcuts), Scene::new("win-editor-scroll", editor_scroll)]
}
