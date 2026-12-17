use gpui::{Entity, TestAppContext, VisualTestContext, point, px, size};
use orrery_win::boot::args::StartOpts;
use orrery_win::features::files::{FilesView, heading_scale};
use orrery_win::features::quickopen::QuickOpenView;
use orrery_win::ui::theme::{Theme, ThemeId};
use orrery_win::vm::files::SampleFileSource;
use orrery_win::vm::find_sample::SampleFindSource;
use orrery_win::window::main_win::install_globals;
use std::sync::Arc;

fn globals(cx: &mut TestAppContext, theme: ThemeId) {
    cx.update(|cx| {
        install_globals(&StartOpts { prefs: false, ..Default::default() }, false, cx);
        cx.set_global(Theme::load(theme));
    });
}

fn draw<V: gpui::Render>(view: &Entity<V>, w: f32, cx: &mut VisualTestContext) {
    let v = view.clone();
    cx.draw(point(px(0.0), px(0.0)), size(px(w), px(760.0)), move |_, _| gpui::IntoElement::into_any_element(v));
}

fn twice<V: gpui::Render>(view: &Entity<V>, w: f32, cx: &mut VisualTestContext) {
    cx.run_until_parked();
    draw(view, w, cx);
    cx.run_until_parked();
    draw(view, w, cx);
}

fn bounds(cx: &mut VisualTestContext, id: &'static str) -> gpui::Bounds<gpui::Pixels> {
    cx.debug_bounds(id).unwrap_or_else(|| panic!("{id} not on screen"))
}

fn num(p: gpui::Pixels) -> f32 {
    f32::from(p)
}

fn files(cx: &mut TestAppContext, theme: ThemeId) -> (Entity<FilesView>, &mut VisualTestContext) {
    globals(cx, theme);
    let (view, vcx) = cx.add_window_view(|_, cx| FilesView::new("/r".into(), Arc::new(SampleFileSource), cx));
    twice(&view, 1100.0, vcx);
    (view, vcx)
}

#[gpui::test]
fn tree_rows_are_26_tall_with_12px_icons(cx: &mut TestAppContext) {
    for theme in [ThemeId::NeutralDark, ThemeId::NeutralLight] {
        let (view, vcx) = files(cx, theme);
        let row = bounds(vcx, "ft-row-0");
        assert!((num(row.size.height) - 26.0).abs() <= 0.5, "{} row {:?}", theme.as_str(), row.size);
        let next = bounds(vcx, "ft-row-1");
        assert!((num(next.origin.y - row.origin.y) - 26.0).abs() <= 0.5, "rows are not contiguous");
        let fold = bounds(vcx, "ft-fold-0");
        assert!((num(fold.size.width) - 12.0).abs() <= 0.5, "fold slot {:?}", fold.size);
        drop(view);
    }
}

#[gpui::test]
fn tree_row_text_starts_after_chevron_icon_and_gap(cx: &mut TestAppContext) {
    let (_view, vcx) = files(cx, ThemeId::NeutralDark);
    let row = bounds(vcx, "ft-row-0");
    let fold = bounds(vcx, "ft-fold-0");
    assert!((num(fold.origin.x - row.origin.x) - 8.0).abs() <= 1.5, "left pad {}", num(fold.origin.x - row.origin.x));
}

#[gpui::test]
fn tree_toolbar_is_28_tall(cx: &mut TestAppContext) {
    let (_view, vcx) = files(cx, ThemeId::NeutralDark);
    let bar = bounds(vcx, "files-toolbar");
    assert!((num(bar.size.height) - 28.0).abs() <= 0.5, "toolbar {:?}", bar.size);
}

#[gpui::test]
fn editor_header_is_32_tall_with_14px_side_padding(cx: &mut TestAppContext) {
    for theme in [ThemeId::NeutralDark, ThemeId::NeutralLight] {
        let (_view, vcx) = files(cx, theme);
        let head = bounds(vcx, "files-head");
        assert!((num(head.size.height) - 32.0).abs() <= 0.5, "{} head {:?}", theme.as_str(), head.size);
        let first = bounds(vcx, "files-side");
        assert!((num(first.origin.x - head.origin.x) - 14.0).abs() <= 0.5, "left pad {}", num(first.origin.x - head.origin.x));
    }
}

#[test]
fn markdown_headings_follow_orca_scale() {
    let got: Vec<f32> = (1..=6).map(heading_scale).collect();
    assert_eq!(got, [1.85, 1.4, 1.15, 1.0, 0.92, 0.92]);
}

#[gpui::test]
fn quick_open_is_660_wide_with_28px_rows_and_36px_field(cx: &mut TestAppContext) {
    for theme in [ThemeId::NeutralDark, ThemeId::NeutralLight] {
        globals(cx, theme);
        let (view, vcx) = cx.add_window_view(|_, cx| QuickOpenView::new(Some("/r".into()), Arc::new(SampleFindSource::default()), Vec::new(), cx));
        twice(&view, 1100.0, vcx);
        let frame = bounds(vcx, "quick-open");
        assert!((num(frame.size.width) - 660.0).abs() <= 0.5, "{} frame {:?}", theme.as_str(), frame.size);
        let field = bounds(vcx, "quick-field");
        assert!((num(field.size.height) - 36.0).abs() <= 0.5, "field {:?}", field.size);
        let row = bounds(vcx, "qo-row-0");
        assert!((num(row.size.height) - 28.0).abs() <= 0.5, "row {:?}", row.size);
        let next = bounds(vcx, "qo-row-1");
        assert!((num(next.origin.y - row.origin.y) - 28.0).abs() <= 0.5, "rows are not contiguous");
        let foot = bounds(vcx, "quick-foot");
        assert!(num(foot.origin.y) >= num(row.origin.y + row.size.height), "footer above the rows");
    }
}

#[gpui::test]
fn quick_open_is_90_percent_of_a_narrow_window(cx: &mut TestAppContext) {
    globals(cx, ThemeId::NeutralDark);
    let (view, vcx) = cx.add_window_view(|_, cx| QuickOpenView::new(Some("/r".into()), Arc::new(SampleFindSource::default()), Vec::new(), cx));
    vcx.simulate_resize(size(px(500.0), px(700.0)));
    twice(&view, 500.0, vcx);
    let frame = bounds(vcx, "quick-open");
    assert!(num(frame.size.width) <= 450.5, "frame {:?}", frame.size);
}
