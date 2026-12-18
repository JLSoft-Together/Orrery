use super::super::Scene;
use gpui::{AnyView, App, AppContext, Context, Window};
use orrery_win::features::gitlog::{LogDeps, LogView};
use orrery_win::vm::channels::{ChannelHub, Channels};
use orrery_win::vm::git_log_sample::SampleGitLogSource;
use orrery_win::vm::watch::ManualWatcher;
use std::sync::Arc;

#[allow(dead_code)]
#[path = "../gitlog_refs/rig.rs"]
mod rig;

fn log(_: &mut Window, cx: &mut App) -> AnyView {
    let hub: Arc<dyn Channels> = Arc::new(rig::Hub::default());
    cx.set_global(ChannelHub(hub));
    let deps = LogDeps { src: Arc::new(rig::Src(SampleGitLogSource::with_total(120))), watcher: Arc::new(ManualWatcher::default()) };
    cx.new(|cx| {
        let mut v = LogView::new(rig::ROOT.into(), deps, cx);
        v.set_manage_accounts(std::rc::Rc::new(|_| {}));
        v
    })
    .into()
}

fn log_ahead(_: &mut Window, cx: &mut App) -> AnyView {
    let deps = LogDeps { src: Arc::new(SampleGitLogSource::with_ahead(120, 1)), watcher: Arc::new(ManualWatcher::default()) };
    cx.new(|cx| LogView::new("/r/orrery".into(), deps, cx)).into()
}

fn with(view: &AnyView, window: &mut Window, cx: &mut App, f: impl FnOnce(&mut LogView, &mut Window, &mut Context<LogView>)) {
    if let Ok(v) = view.clone().downcast::<LogView>() {
        v.update(cx, |v, cx| {
            if let Some(ix) = v.refs_rows().iter().position(|r| r.id() == "r:refs/heads/feat/a") {
                v.focus_ref(ix, cx);
            }
            f(v, window, cx)
        });
    }
}

fn refs(view: &AnyView, window: &mut Window, cx: &mut App) {
    with(view, window, cx, |v, window, cx| {
        v.toggle_favorite(cx);
        v.compare(cx);
        v.toggle_refs_menu(window, cx);
    });
}

fn push(view: &AnyView, window: &mut Window, cx: &mut App) {
    with(view, window, cx, |v, window, cx| v.open_push(window, cx));
}

fn branch(view: &AnyView, window: &mut Window, cx: &mut App) {
    with(view, window, cx, |v, window, cx| {
        v.open_new_branch(window, cx);
        v.create_branch(cx);
    });
}

fn stash(view: &AnyView, window: &mut Window, cx: &mut App) {
    with(view, window, cx, |v, window, cx| v.toggle_stash(window, cx));
}

pub fn scenes() -> Vec<Scene> {
    vec![
        Scene::new("win-gitlog-refs", log).then(refs),
        Scene::new("win-gitlog-push", log).then(push),
        Scene::new("win-gitlog-new-branch", log).then(branch),
        Scene::new("win-gitlog-stash", log).then(stash),
        Scene::new("win-gitlog-outgoing", log_ahead),
    ]
}
