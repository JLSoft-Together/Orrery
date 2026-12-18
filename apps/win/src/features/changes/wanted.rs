use core_vm::nav::same_path;
use gpui::{App, Global};

#[derive(Default)]
struct Wanted(Option<(String, String)>);

impl Global for Wanted {}

pub fn want_file(repo: &str, path: &str, cx: &mut App) {
    cx.set_global(Wanted(Some((repo.to_owned(), path.to_owned()))));
}

pub fn wanted_file(repo: &str, cx: &App) -> Option<String> {
    cx.try_global::<Wanted>().and_then(|w| w.0.as_ref()).filter(|(r, _)| same_path(r, repo)).map(|(_, p)| p.clone())
}

pub fn take_file(repo: &str, cx: &mut App) -> Option<String> {
    let wanted = cx.default_global::<Wanted>();
    if wanted.0.as_ref().is_some_and(|(r, _)| same_path(r, repo)) { wanted.0.take().map(|(_, p)| p) } else { None }
}
