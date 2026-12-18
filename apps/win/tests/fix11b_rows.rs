use gpui::{Bounds, Entity, IntoElement, Pixels, TestAppContext, VisualTestContext, point, px, size};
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
    cx.draw(point(px(0.0), px(0.0)), size(px(1100.0), px(760.0)), move |_, _| v.into_any_element());
}

fn b(cx: &mut VisualTestContext, id: &'static str) -> Bounds<Pixels> {
    cx.debug_bounds(id).unwrap_or_else(|| panic!("{id} not on screen"))
}

fn f(p: Pixels) -> f32 {
    f32::from(p)
}

fn mount_changes(cx: &mut TestAppContext, theme: ThemeId) -> (Entity<ChangesView>, &mut VisualTestContext) {
    globals(cx, theme);
    let git: Arc<dyn GitSource> = Arc::new(SampleGitSource::default());
    let deps = ChangesDeps { git, watcher: Arc::new(ManualWatcher::default()), input: Arc::new(DevPaneInput::default()), notes: Arc::new(MemoryNoteStore::default()), targets: Rc::new(|_| vec![]) };
    let (view, vcx) = cx.add_window_view(|_, cx| ChangesView::new("/r/orrery".into(), deps, cx));
    vcx.run_until_parked();
    draw(&view, vcx);
    vcx.run_until_parked();
    draw(&view, vcx);
    (view, vcx)
}

#[gpui::test]
fn changes_row_starts_with_a_file_icon_then_name_and_ends_with_the_action_slot(cx: &mut TestAppContext) {
    for theme in [ThemeId::NeutralDark, ThemeId::NeutralLight] {
        let (_view, vcx) = mount_changes(cx, theme);
        let (row, icon, name, actions) = (b(vcx, "chg-file-0"), b(vcx, "chg-icon-0"), b(vcx, "chg-name-0"), b(vcx, "chg-actions-0"));
        let t = theme.as_str();
        assert!((f(row.size.height) - 24.0).abs() <= 0.5, "{t} row height");
        assert!(f(icon.left() - row.left()) >= 8.0 && f(icon.left() - row.left()) <= 16.0, "{t} icon inset {}", f(icon.left() - row.left()));
        assert!(icon.right() <= name.left() + px(0.5), "{t} icon before name");
        assert!(name.right() <= actions.left() + px(0.5), "{t} name before actions");
        assert!(actions.right() <= row.right() + px(0.5), "{t} actions inside row");
        assert!(f(actions.size.width) >= 20.0, "{t} actions slot keeps its width while idle: {}", f(actions.size.width));
    }
}

#[gpui::test]
fn note_composer_is_at_most_420_wide(cx: &mut TestAppContext) {
    let (view, vcx) = mount_changes(cx, ThemeId::NeutralDark);
    let first = view.read_with(vcx, |v, _| v.state().diff.rows.iter().position(|r| orrery_win::features::changes::model::is_code(r.kind)).expect("code row"));
    view.update_in(vcx, |v, window, cx| v.click_row(first, false, window, cx));
    vcx.run_until_parked();
    draw(&view, vcx);
    vcx.run_until_parked();
    draw(&view, vcx);
    let w = f(b(vcx, "chg-composer").size.width);
    assert!((w - 420.0).abs() <= 0.5, "composer width {w}");
}

#[gpui::test]
fn commit_file_rows_are_24_tall_and_indented_by_36_past_the_edge(cx: &mut TestAppContext) {
    for theme in [ThemeId::NeutralDark, ThemeId::NeutralLight] {
        globals(cx, theme);
        let deps = LogDeps { src: Arc::new(SampleGitLogSource::with_total(40)), watcher: Arc::new(ManualWatcher::default()) };
        let (view, vcx) = cx.add_window_view(move |_, cx| LogView::new("/r/app".into(), deps, cx));
        vcx.run_until_parked();
        vcx.executor().advance_clock(Duration::from_millis(400));
        vcx.run_until_parked();
        draw(&view, vcx);
        vcx.run_until_parked();
        draw(&view, vcx);
        let id = |n: &str, i: usize| -> &'static str { Box::leak(format!("{n}-{i}").into_boxed_str()) };
        let ix = (0..8).find(|i| vcx.debug_bounds(id("log-file", *i)).is_some()).expect("a commit file row on screen");
        let (row, icon) = (b(vcx, id("log-file", ix)), b(vcx, id("log-file-icon", ix)));
        let t = theme.as_str();
        assert!((f(row.size.height) - 24.0).abs() <= 0.5, "{t} commit file row {}", f(row.size.height));
        let inset = f(icon.left() - row.left());
        assert!(inset >= 37.0 - 0.5, "{t} commit file icon inset {inset}");
    }
}
