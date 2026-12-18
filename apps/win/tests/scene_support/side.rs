use super::{Scene, fixture_root};
use gpui::{AnyView, App, Window};
use orrery_win::features::workspace::SideTab;
use orrery_win::vm::prefs_store;

fn with_tab(tab: SideTab, window: &mut Window, cx: &mut App) -> AnyView {
    let before = prefs_store::try_get(cx).map(|p| p.side_right.clone()).unwrap_or_default();
    let root = fixture_root(window, cx);
    root.update(cx, |r, cx| {
        let ws = r.workspace().clone();
        ws.update(cx, |w, cx| {
            w.open_session("t-rail", window, cx);
            w.open_session("t-log", window, cx);
        });
        r.show_side_right(tab, window, cx);
    });
    prefs_store::update(cx, |p| p.side_right = before);
    root.into()
}

fn changes(window: &mut Window, cx: &mut App) -> AnyView {
    with_tab(SideTab::Changes, window, cx)
}

fn files(window: &mut Window, cx: &mut App) -> AnyView {
    with_tab(SideTab::Files, window, cx)
}

fn log(window: &mut Window, cx: &mut App) -> AnyView {
    with_tab(SideTab::Log, window, cx)
}

pub fn scenes() -> Vec<Scene> {
    vec![Scene::new("win-side-right", changes), Scene::new("win-side-right-files", files), Scene::new("win-side-right-log", log)]
}
