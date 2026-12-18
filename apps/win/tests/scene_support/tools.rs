use super::Scene;
use core_vm::diff::{DiffLayout, Side};
use gpui::{AnyView, App, AppContext, Window, div, prelude::*};
use orrery_win::features::changes::{ChangesDeps, ChangesView};
use orrery_win::features::files::FilesView;
use orrery_win::features::gitlog::{LogDeps, LogView};
use orrery_win::features::quickopen::QuickOpenView;
use orrery_win::features::settings::{AboutInfo, SettingsPage, SettingsView};
use orrery_win::ui::kit::{DiffItem, DiffSel, TextPos, diff_select_word};
use orrery_win::vm::channels::ChannelHub;
use orrery_win::vm::explorer_tabs::ExplorerTab;
use orrery_win::vm::fixture_channels::sample;
use orrery_win::vm::files::SampleFileSource;
use orrery_win::vm::find_sample::SampleFindSource;
use orrery_win::vm::git_log_sample::SampleGitLogSource;
use orrery_win::vm::git_sample::SampleGitSource;
use orrery_win::vm::notes::MemoryNoteStore;
use orrery_win::vm::pane_input::DevPaneInput;
use orrery_win::vm::watch::ManualWatcher;
use std::rc::Rc;
use std::sync::Arc;

#[path = "files_view.rs"]
mod files_view;
#[path = "gitlog.rs"]
mod gitlog;

const DIFF_FILE: &str = "apps/win/src/features/rail/rows.rs";

struct Centered(AnyView);

impl Render for Centered {
    fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
        div().size_full().flex().justify_center().items_start().child(self.0.clone())
    }
}

fn git_log(_: &mut Window, cx: &mut App) -> AnyView {
    let deps = LogDeps { src: Arc::new(SampleGitLogSource::with_total(120)), watcher: Arc::new(ManualWatcher::default()) };
    cx.new(|cx| LogView::new("/r/orrery".into(), deps, cx)).into()
}

fn changes(layout: DiffLayout, cx: &mut App) -> AnyView {
    let deps = ChangesDeps { git: Arc::new(SampleGitSource::default()), watcher: Arc::new(ManualWatcher::default()), input: Arc::new(DevPaneInput::default()), notes: Arc::new(MemoryNoteStore::default()), targets: Rc::new(|_| vec![]) };
    cx.new(|cx| {
        let mut v = ChangesView::new("/r/orrery".into(), deps, cx);
        v.set_layout(layout, cx);
        v.select(DIFF_FILE, false, cx);
        v
    })
    .into()
}

fn diff_split(_: &mut Window, cx: &mut App) -> AnyView {
    changes(DiffLayout::Split, cx)
}

fn diff_unified(_: &mut Window, cx: &mut App) -> AnyView {
    changes(DiffLayout::Inline, cx)
}

fn open_options(view: &AnyView, _: &mut Window, cx: &mut App) {
    if let Ok(v) = view.clone().downcast::<ChangesView>() {
        v.update(cx, |v, cx| v.toggle_options(cx));
    }
}

fn select_split(view: &AnyView, _: &mut Window, cx: &mut App) {
    let Ok(v) = view.clone().downcast::<ChangesView>() else { return };
    v.update(cx, |v, cx| {
        let items = &v.state().diff.split_items.1;
        let rows: Vec<usize> = items.iter().enumerate().filter(|(_, i)| matches!(i, DiffItem::Row(r) if r.text.len() > 6)).map(|(ix, _)| ix).collect();
        let (Some(a), Some(b)) = (rows.get(2).copied(), rows.get(rows.len().saturating_sub(4)).copied()) else { return };
        let (from, to) = (diff_select_word(items, TextPos { item: a, col: 4 }), diff_select_word(items, TextPos { item: b, col: 3 }));
        let sel = DiffSel { anchor: from.anchor, head: to.head };
        v.set_split_selection(Side::Right, Some(sel), cx);
    });
}

fn open_stash(view: &AnyView, window: &mut Window, cx: &mut App) {
    if let Ok(v) = view.clone().downcast::<ChangesView>() {
        v.update(cx, |v, cx| v.open_stash(window, cx));
    }
}

fn quick_open(_: &mut Window, cx: &mut App) -> AnyView {
    let view = cx.new(|cx| QuickOpenView::new(Some("/r".into()), Arc::new(SampleFindSource::default()), vec!["README.md".into()], cx));
    cx.new(|_| Centered(view.into())).into()
}

fn files(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|cx| {
        let mut v = FilesView::new("/r".into(), Arc::new(SampleFileSource), cx);
        v.set_find_source(Arc::new(SampleFindSource::default()), cx);
        v
    })
    .into()
}

fn search(view: &AnyView, _: &mut Window, cx: &mut App) {
    if let Ok(v) = view.clone().downcast::<FilesView>() {
        v.update(cx, |v, cx| {
            v.set_tab(ExplorerTab::Search, cx);
            v.set_search("fn", cx);
        });
    }
}

fn tree_tab(view: &AnyView, _: &mut Window, cx: &mut App) {
    if let Ok(v) = view.clone().downcast::<FilesView>() {
        v.update(cx, |v, cx| v.set_tab(ExplorerTab::Files, cx));
    }
}

fn todo(view: &AnyView, _: &mut Window, cx: &mut App) {
    if let Ok(v) = view.clone().downcast::<FilesView>() {
        v.update(cx, |v, cx| v.set_tab(ExplorerTab::Todo, cx));
    }
}

fn settings_access(_: &mut Window, cx: &mut App) -> AnyView {
    let prev = cx.try_global::<ChannelHub>().cloned();
    cx.set_global(ChannelHub(Arc::new(sample())));
    let view = cx.new(|cx| SettingsView::new(SettingsPage::Data, Vec::new(), AboutInfo::default(), cx));
    match prev {
        Some(p) => cx.set_global(p),
        None => {
            cx.remove_global::<ChannelHub>();
        }
    }
    view.into()
}

pub fn scenes() -> Vec<Scene> {
    let mut v = vec![
        Scene::new("win-settings-access", settings_access),
        Scene::new("win-gitlog", git_log),
        Scene::new("win-diff-split", diff_split),
        Scene::new("win-diff-split-select", diff_split).then(select_split),
        Scene::new("win-diff-options", diff_unified).then(open_options),
        Scene::new("win-changes-stash", diff_unified).then(open_stash),
        Scene::new("win-quickopen", quick_open),
        Scene::new("win-files-search", files).then(search),
        Scene::new("win-files-todo", files).then(todo),
        Scene::new("win-files-marks", files).then(tree_tab),
    ];
    v.extend(gitlog::scenes());
    v.extend(files_view::scenes());
    v
}
