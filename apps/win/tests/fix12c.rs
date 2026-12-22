use super::rail_orca4_support;

use core_vm::motion::Mode;
use gpui::{Entity, Modifiers, TestAppContext, VisualTestContext, point, px, size};
use orrery_win::app::root::{Page, Root};
use orrery_win::app::settings_win::open_settings;
use orrery_win::app::toasts::{parse, peek_lift, peek_scale};
use orrery_win::boot::args::StartOpts;
use orrery_win::features::files::FilesView;
use orrery_win::features::files::marks::mark_color;
use orrery_win::features::settings::SettingsPage;
use orrery_win::ui::kit::CodeEditor;
use orrery_win::ui::theme::{Theme, ThemeId, contrast_ratio};
use orrery_win::vm::find::{FileList, FindError, FindSource, SearchHits};
use orrery_win::vm::find_sample::SampleFindSource;
use orrery_win::vm::files::SampleFileSource;
use orrery_win::vm::git::GitChangeKind;
use orrery_win::window::main_win::install_globals;
use rail_orca4_support::{bounds, near, stage};
use serde_json::json;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

fn three(root: &Entity<Root>, cx: &mut VisualTestContext) {
    let rows = parse(&json!({ "toasts": [
        { "id": "a", "input": { "kind": "info", "text": "first" } },
        { "id": "b", "input": { "kind": "info", "text": "second" } },
        { "id": "c", "input": { "kind": "info", "text": "third" } }
    ] }));
    root.update(cx, |r, cx| r.set_toasts(rows, cx));
    cx.run_until_parked();
}

#[gpui::test]
fn toasts_stack_collapsed_with_a_peek_and_fan_out_on_hover(cx: &mut TestAppContext) {
    let (root, cx) = stage(ThemeId::NeutralDark, Mode::Off, cx);
    three(&root, cx);
    let (back, mid, front) = (bounds(cx, "app-toast.0"), bounds(cx, "app-toast.1"), bounds(cx, "app-toast.2"));
    near("front width", front.size.width, 416.0);
    near("mid width", mid.size.width, 416.0 * peek_scale(1));
    near("back width", back.size.width, 416.0 * peek_scale(2));
    near("mid height", mid.size.height, f32::from(front.size.height) * peek_scale(1));
    near("mid lift", front.bottom() - mid.bottom(), peek_lift(1));
    near("back lift", front.bottom() - back.bottom(), peek_lift(2));
    near("centered", mid.center().x - front.center().x, 0.0);
    assert!(mid.top() < front.top() && back.top() < mid.top(), "the older cards peek above the front one");
    near("stack height", bounds(cx, "app-toasts").size.height, f32::from(front.size.height));

    cx.simulate_mouse_move(front.center(), None, Modifiers::none());
    cx.run_until_parked();
    let (back, mid, front) = (bounds(cx, "app-toast.0"), bounds(cx, "app-toast.1"), bounds(cx, "app-toast.2"));
    near("expanded mid width", mid.size.width, 416.0);
    near("expanded gap", front.top() - mid.bottom(), 14.0);
    near("expanded gap back", mid.top() - back.bottom(), 14.0);

    cx.simulate_mouse_move(point(px(5.0), px(5.0)), None, Modifiers::none());
    cx.run_until_parked();
    near("collapsed again", bounds(cx, "app-toast.1").size.width, 416.0 * peek_scale(1));
}

#[gpui::test]
fn one_toast_is_never_fanned_and_the_stack_resets_when_empty(cx: &mut TestAppContext) {
    let (root, cx) = stage(ThemeId::NeutralLight, Mode::Off, cx);
    three(&root, cx);
    let front = bounds(cx, "app-toast.2");
    cx.simulate_mouse_move(front.center(), None, Modifiers::none());
    cx.run_until_parked();
    root.update(cx, |r, cx| r.set_toasts(Vec::new(), cx));
    cx.run_until_parked();
    cx.simulate_mouse_move(point(px(5.0), px(5.0)), None, Modifiers::none());
    three(&root, cx);
    near("starts collapsed", bounds(cx, "app-toast.1").size.width, 416.0 * peek_scale(1));
    root.update(cx, |r, cx| r.set_toasts(parse(&json!({ "toasts": [{ "id": "z", "input": { "kind": "info", "text": "only" } }] })), cx));
    cx.run_until_parked();
    near("single", bounds(cx, "app-toast.0").size.width, 416.0);
}

#[gpui::test]
fn escape_on_the_shortcuts_page_leaves_settings_with_one_press(cx: &mut TestAppContext) {
    let (root, cx) = stage(ThemeId::NeutralDark, Mode::Off, cx);
    cx.update(|_, cx| open_settings(cx, SettingsPage::Shortcuts));
    cx.run_until_parked();
    assert_eq!(root.read_with(cx, |r, _| r.page()), Page::Settings);
    cx.simulate_keystrokes("escape");
    assert_eq!(root.read_with(cx, |r, _| r.page()), Page::Workspace);
}

fn globals(cx: &mut TestAppContext, theme: ThemeId) {
    cx.update(|cx| {
        install_globals(&StartOpts { prefs: false, ..Default::default() }, false, cx);
        cx.set_global(Theme::load(theme));
    });
}

fn hue_gap(a: gpui::Hsla, b: gpui::Hsla) -> f32 {
    let d = (a.h - b.h).abs();
    d.min(1.0 - d) * 360.0
}

#[gpui::test]
fn modified_and_deleted_marks_differ_in_hue_and_stay_readable_in_both_themes(cx: &mut TestAppContext) {
    for id in [ThemeId::NeutralDark, ThemeId::NeutralLight] {
        let th = Theme::load(id);
        let (m, d) = (mark_color(GitChangeKind::Modified, &th), mark_color(GitChangeKind::Deleted, &th));
        assert!(hue_gap(m, d) >= 20.0, "{}: M {m:?} D {d:?}", id.as_str());
        assert!(contrast_ratio(m, th.surface) >= 3.0 && contrast_ratio(d, th.surface) >= 3.0, "{}", id.as_str());
        assert_eq!(mark_color(GitChangeKind::TypeChanged, &th), m);
    }
    let _ = cx;
}

struct Counting {
    inner: SampleFindSource,
    calls: Arc<AtomicUsize>,
}

impl FindSource for Counting {
    fn files(&self, root: &str) -> Result<FileList, FindError> {
        self.inner.files(root)
    }
    fn search(&self, root: &str, q: &core_vm::devices::inspect::SearchQuery, c: Arc<AtomicBool>) -> Result<SearchHits, FindError> {
        self.inner.search(root, q, c)
    }
    fn is_repo(&self, root: &str) -> bool {
        self.inner.is_repo(root)
    }
    fn marks(&self, root: &str) -> Vec<(String, GitChangeKind)> {
        self.calls.fetch_add(1, Ordering::SeqCst);
        self.inner.marks(root)
    }
}

#[gpui::test]
fn git_status_requests_coalesce_into_one_rerun(cx: &mut TestAppContext) {
    globals(cx, ThemeId::NeutralDark);
    let calls = Arc::new(AtomicUsize::new(0));
    let src = Arc::new(Counting { inner: SampleFindSource::default(), calls: calls.clone() });
    let (view, vcx) = cx.add_window_view(|_, cx| {
        let mut v = FilesView::new("/r".into(), Arc::new(SampleFileSource), cx);
        v.set_find_source(src, cx);
        v
    });
    vcx.run_until_parked();
    assert_eq!(calls.load(Ordering::SeqCst), 1);
    view.update(vcx, |v, cx| {
        for _ in 0..6 {
            v.load_marks(cx);
        }
        assert!(v.marks_running());
    });
    vcx.run_until_parked();
    assert_eq!(calls.load(Ordering::SeqCst), 3, "one run plus one coalesced rerun, not six");
    assert!(!view.read_with(vcx, |v, _| v.marks_running()));
    view.update(vcx, |v, cx| v.load_marks(cx));
    vcx.run_until_parked();
    assert_eq!(calls.load(Ordering::SeqCst), 4);
}

fn long_text(n: usize) -> String {
    (0..n).map(|i| format!("let line_{i} = {i};\n")).collect()
}

#[gpui::test]
fn the_editor_scrollbar_is_14_wide_proportional_and_draggable(cx: &mut TestAppContext) {
    cx.update(|cx| cx.set_global(Theme::load(ThemeId::NeutralDark)));
    let (v, vcx) = cx.add_window_view(|_, cx| CodeEditor::new("a.rs", &long_text(400), cx));
    vcx.simulate_resize(size(px(600.0), px(400.0)));
    draw_twice(&v, 600.0, 400.0, vcx);
    let track = bounds(vcx, "ce-sb");
    let thumb = bounds(vcx, "ce-sb-thumb");
    near("track width", track.size.width, 14.0);
    near("track right", track.right(), 600.0);
    let content = 400.0 * 19.0;
    let view_h = f32::from(track.size.height);
    near("thumb len", thumb.size.height, view_h * view_h / content);
    near("thumb starts at top", thumb.top(), f32::from(track.top()));
    let before = v.read_with(vcx, |e, _| e.visible().start);
    let to = thumb.center() + point(px(0.0), px(100.0));
    vcx.simulate_mouse_move(thumb.center(), None, Modifiers::none());
    vcx.simulate_mouse_down(thumb.center(), gpui::MouseButton::Left, Modifiers::none());
    vcx.simulate_mouse_move(to, gpui::MouseButton::Left, Modifiers::none());
    vcx.simulate_mouse_up(to, gpui::MouseButton::Left, Modifiers::none());
    draw_twice(&v, 600.0, 400.0, vcx);
    let after = v.read_with(vcx, |e, _| e.visible().start);
    assert!(after > before + 20, "dragging 100px moved from {before} to {after}");
    let moved = bounds(vcx, "ce-sb-thumb");
    near("thumb followed the drag", moved.top() - thumb.top(), 100.0);
}

#[gpui::test]
fn a_short_file_has_no_scrollbar(cx: &mut TestAppContext) {
    cx.update(|cx| cx.set_global(Theme::load(ThemeId::NeutralLight)));
    let (v, vcx) = cx.add_window_view(|_, cx| CodeEditor::new("a.rs", &long_text(5), cx));
    vcx.simulate_resize(size(px(600.0), px(400.0)));
    draw_twice(&v, 600.0, 400.0, vcx);
    assert!(vcx.debug_bounds("ce-sb").is_none());
}

fn draw_twice<V: gpui::Render>(view: &Entity<V>, w: f32, h: f32, cx: &mut VisualTestContext) {
    for _ in 0..2 {
        cx.run_until_parked();
        let v = view.clone();
        cx.draw(point(px(0.0), px(0.0)), size(px(w), px(h)), move |_, _| gpui::IntoElement::into_any_element(v));
    }
    cx.run_until_parked();
}

#[gpui::test]
fn shortcut_rows_share_one_height_and_one_width_with_headers_as_rows(cx: &mut TestAppContext) {
    use orrery_win::app::settings_win::{about_info, shortcut_items};
    use orrery_win::features::settings::SettingsView;
    cx.update(|cx| {
        install_globals(&StartOpts { prefs: false, ..Default::default() }, false, cx);
        cx.set_global(Theme::load(ThemeId::NeutralLight));
    });
    let (v, vcx) = cx.add_window_view(|_, cx| SettingsView::new(SettingsPage::Shortcuts, shortcut_items(), about_info(), cx));
    vcx.simulate_resize(size(px(1280.0), px(800.0)));
    draw_twice(&v, 1280.0, 800.0, vcx);
    let (a, b, c) = (bounds(vcx, "set-key-1"), bounds(vcx, "set-key-2"), bounds(vcx, "set-key-3"));
    near("row height", a.size.height, 44.0);
    near("row height", b.size.height, 44.0);
    near("same width", a.size.width, f32::from(c.size.width));
    near("stacked", b.top() - a.bottom(), 0.0);
    assert!(f32::from(a.size.width) > 400.0, "rows fill the column: {:?}", a.size);
}
