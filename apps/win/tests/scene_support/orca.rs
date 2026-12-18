use super::{Scene, fixture_root, peers_root};
use gpui::{AnyView, App, AppContext, Window};
use orrery_win::app::commands::Command;
use orrery_win::features::gitlog::{LogDeps, LogView};
use orrery_win::vm::git_log_sample::SampleGitLogSource;
use orrery_win::vm::watch::ManualWatcher;
use std::sync::Arc;

fn chat(window: &mut Window, cx: &mut App) -> AnyView {
    let root = fixture_root(window, cx);
    root.update(cx, |r, cx| {
        let ws = r.workspace().clone();
        ws.update(cx, |w, cx| {
            w.open_session("t-rail", window, cx);
            w.toggle_view(window, cx);
        });
    });
    root.into()
}

fn single(window: &mut Window, cx: &mut App) -> AnyView {
    let root = fixture_root(window, cx);
    root.update(cx, |r, cx| {
        let ws = r.workspace().clone();
        ws.update(cx, |w, cx| {
            w.open_session("t-rail", window, cx);
            w.open_session("t-log", window, cx);
        });
    });
    root.into()
}

fn settings_page(window: &mut Window, cx: &mut App) -> AnyView {
    let root = peers_root(window, cx);
    root.update(cx, |r, cx| r.run(Command::Settings, window, cx));
    root.into()
}

fn git_log(_: &mut Window, cx: &mut App) -> AnyView {
    let deps = LogDeps { src: Arc::new(SampleGitLogSource::with_total(60)), watcher: Arc::new(ManualWatcher::default()) };
    cx.new(|cx| LogView::new("/r/orrery".into(), deps, cx)).into()
}

pub fn scenes() -> Vec<Scene> {
    vec![Scene::new("win-chat", chat), Scene::new("win-workspace-single", single), Scene::new("win-settings-page", settings_page), Scene::new("git-log", git_log)]
}
