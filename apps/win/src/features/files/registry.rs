use super::view::FilesView;
use core_vm::nav::same_path;
use gpui::{App, Entity, Global, WeakEntity};

#[derive(Default)]
struct FilesRegistry(Vec<WeakEntity<FilesView>>);

impl Global for FilesRegistry {}

pub fn register(view: &Entity<FilesView>, cx: &mut App) {
    let reg = cx.default_global::<FilesRegistry>();
    reg.0.retain(|w| w.upgrade().is_some());
    reg.0.push(view.downgrade());
    super::closing::watch(view, cx);
}

pub(super) fn views(cx: &App) -> Vec<Entity<FilesView>> {
    cx.try_global::<FilesRegistry>().map(|r| r.0.iter().filter_map(|w| w.upgrade()).collect()).unwrap_or_default()
}

pub fn approve_exit(cx: &mut App) {
    super::closing::approve_exit(cx);
}

pub fn save_then_stop(cx: &mut App, stop: impl FnOnce()) {
    super::closing::write_on_exit(cx);
    stop();
}

pub fn for_root(root: &str, cx: &App) -> Option<Entity<FilesView>> {
    cx.try_global::<FilesRegistry>()?.0.iter().filter_map(|w| w.upgrade()).find(|v| same_path(v.read(cx).root(), root))
}

#[derive(Default)]
struct Wanted(Option<String>);

impl Global for Wanted {}

pub fn want_search(root: &str, cx: &mut App) {
    cx.set_global(Wanted(Some(root.to_owned())));
}

pub fn take_wanted(root: &str, cx: &mut App) -> bool {
    let wanted = cx.default_global::<Wanted>();
    if wanted.0.as_deref().is_some_and(|r| same_path(r, root)) {
        wanted.0 = None;
        true
    } else {
        false
    }
}
