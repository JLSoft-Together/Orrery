use core_vm::nav::same_path;
use gpui::{App, Global};

#[derive(Default)]
struct Wanted(Option<String>);

impl Global for Wanted {}

pub fn want_push(repo: &str, cx: &mut App) {
    cx.set_global(Wanted(Some(repo.to_owned())));
}

pub fn wants_push(repo: &str, cx: &App) -> bool {
    cx.try_global::<Wanted>().and_then(|w| w.0.as_deref()).is_some_and(|r| same_path(r, repo))
}

pub fn take_push(repo: &str, cx: &mut App) -> bool {
    let wanted = cx.default_global::<Wanted>();
    if wanted.0.as_deref().is_some_and(|r| same_path(r, repo)) {
        wanted.0 = None;
        true
    } else {
        false
    }
}
