use gpui::{Entity, TestAppContext, VisualTestContext, point, px, size};
use orrery_win::boot::args::StartOpts;
use orrery_win::features::changes::{ChangesDeps, ChangesView};
use orrery_win::features::gitlog::{LogDeps, LogView};
use orrery_win::ui::theme::{Theme, ThemeId};
use orrery_win::vm::git::GitSource;
use orrery_win::vm::git_log_sample::SampleGitLogSource;
use orrery_win::vm::git_sample::SampleGitSource;
use orrery_win::vm::notes::MemoryNoteStore;
use orrery_win::vm::pane_input::DevPaneInput;
use orrery_win::vm::prefs::Prefs;
use orrery_win::vm::prefs_store::PrefsStore;
use orrery_win::vm::watch::ManualWatcher;
use orrery_win::window::main_win::install_globals;
use std::rc::Rc;
use std::sync::Arc;
use std::time::Duration;

fn globals(cx: &mut TestAppContext, theme: ThemeId) {
    cx.update(|cx| {
        install_globals(&StartOpts { prefs: false, ..Default::default() }, false, cx);
        cx.set_global(PrefsStore::memory(Prefs::default()));
        cx.set_global(Theme::load(theme));
    });
}

fn draw<V: gpui::Render>(view: &Entity<V>, cx: &mut VisualTestContext) {
    let v = view.clone();
    cx.draw(point(px(0.0), px(0.0)), size(px(1100.0), px(760.0)), move |_, _| gpui::IntoElement::into_any_element(v));
}

fn height(cx: &mut VisualTestContext, id: &'static str) -> f32 {
    f32::from(cx.debug_bounds(id).unwrap_or_else(|| panic!("{id} not on screen")).size.height)
}

#[gpui::test]
fn changes_file_rows_are_24_tall(cx: &mut TestAppContext) {
    for theme in [ThemeId::NeutralDark, ThemeId::NeutralLight] {
        globals(cx, theme);
        let git: Arc<dyn GitSource> = Arc::new(SampleGitSource::default());
        let deps = ChangesDeps { git, watcher: Arc::new(ManualWatcher::default()), input: Arc::new(DevPaneInput::default()), notes: Arc::new(MemoryNoteStore::default()), targets: Rc::new(|_| vec![]) };
        let (view, vcx) = cx.add_window_view(|_, cx| ChangesView::new("/r/orrery".into(), deps, cx));
        vcx.run_until_parked();
        draw(&view, vcx);
        vcx.run_until_parked();
        draw(&view, vcx);
        let h = height(vcx, "chg-file-0");
        assert!((h - 24.0).abs() <= 0.5, "{} changes row {h}", theme.as_str());
    }
}

#[gpui::test]
fn git_log_rows_are_24_tall(cx: &mut TestAppContext) {
    globals(cx, ThemeId::NeutralDark);
    let deps = LogDeps { src: Arc::new(SampleGitLogSource::with_total(40)), watcher: Arc::new(ManualWatcher::default()) };
    let (view, vcx) = cx.add_window_view(move |_, cx| LogView::new("/r/app".into(), deps, cx));
    vcx.run_until_parked();
    vcx.executor().advance_clock(Duration::from_millis(400));
    vcx.run_until_parked();
    draw(&view, vcx);
    vcx.run_until_parked();
    draw(&view, vcx);
    let h = height(vcx, "log-row-0");
    assert!((h - 24.0).abs() <= 0.5, "log row {h}");
}
