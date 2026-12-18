mod files_select14_kit;

use gpui::{Entity, TestAppContext, VisualTestContext, point, px, size};
use orrery_win::boot::args::StartOpts;
use orrery_win::features::files::FilesView;
use orrery_win::ui::kit::{CodeEditor, gutter_width};
use orrery_win::ui::theme::{Theme, ThemeId};
use orrery_win::vm::channels::{ChannelHub, Channels, FakeChannels};
use orrery_win::vm::explorer_tabs::ExplorerTab;
use orrery_win::vm::files::{LocalFileSource, SampleFileSource};
use orrery_win::vm::find_sample::SampleFindSource;
use orrery_win::window::main_win::install_globals;
use serde_json::json;
use std::sync::Arc;

fn globals(cx: &mut TestAppContext, theme: ThemeId) {
    cx.update(|cx| {
        install_globals(&StartOpts { prefs: false, ..Default::default() }, false, cx);
        cx.set_global(Theme::load(theme));
    });
}

fn draw<V: gpui::Render>(view: &Entity<V>, w: f32, h: f32, cx: &mut VisualTestContext) {
    let v = view.clone();
    cx.draw(point(px(0.0), px(0.0)), size(px(w), px(h)), move |_, _| gpui::IntoElement::into_any_element(v));
}

fn twice<V: gpui::Render>(view: &Entity<V>, w: f32, h: f32, cx: &mut VisualTestContext) {
    cx.run_until_parked();
    draw(view, w, h, cx);
    cx.run_until_parked();
    draw(view, w, h, cx);
}

fn leak(id: String) -> &'static str {
    Box::leak(id.into_boxed_str())
}

fn bounds(cx: &mut VisualTestContext, id: &'static str) -> gpui::Bounds<gpui::Pixels> {
    cx.debug_bounds(id).unwrap_or_else(|| panic!("{id} not on screen"))
}

fn num(p: gpui::Pixels) -> f32 {
    f32::from(p)
}

fn near(what: &str, got: f32, want: f32, tol: f32) {
    assert!((got - want).abs() <= tol, "{what}: {got} vs {want}");
}

fn marked(cx: &mut TestAppContext, theme: ThemeId) -> (Entity<FilesView>, &mut VisualTestContext) {
    globals(cx, theme);
    let (view, vcx) = cx.add_window_view(|_, cx| {
        let mut v = FilesView::new("/r".into(), Arc::new(SampleFileSource), cx);
        v.set_find_source(Arc::new(SampleFindSource::default()), cx);
        v
    });
    twice(&view, 1100.0, 760.0, vcx);
    (view, vcx)
}

#[gpui::test]
fn git_status_letters_sit_at_the_right_edge_of_changed_rows_only(cx: &mut TestAppContext) {
    for theme in [ThemeId::NeutralDark, ThemeId::NeutralLight] {
        let (_view, vcx) = marked(cx, theme);
        for (ix, shown) in [(0, false), (1, true), (2, true), (3, false), (4, true), (5, true)] {
            let present = vcx.debug_bounds(leak(format!("ft-mark-{ix}"))).is_some();
            assert_eq!(present, shown, "{} row {ix}", theme.as_str());
        }
        for ix in [1usize, 4, 5] {
            let row = bounds(vcx, leak(format!("ft-row-{ix}")));
            let mark = bounds(vcx, leak(format!("ft-mark-{ix}")));
            near("mark right gap", num(row.right() - mark.right()), 16.0, 2.0);
            assert!(num(mark.size.height) <= 18.0, "mark text is 10px: {:?}", mark.size);
        }
    }
}

#[gpui::test]
fn the_row_name_is_not_pushed_out_by_the_status_letter(cx: &mut TestAppContext) {
    let (_view, vcx) = marked(cx, ThemeId::NeutralDark);
    let row = bounds(vcx, "ft-row-4");
    let mark = bounds(vcx, "ft-mark-4");
    assert!(mark.left() > row.left() + px(40.0) && mark.right() <= row.right());
}

fn searched(cx: &mut TestAppContext) -> (Entity<FilesView>, &mut VisualTestContext) {
    globals(cx, ThemeId::NeutralDark);
    let (view, vcx) = cx.add_window_view(|_, cx| {
        let mut v = FilesView::new("/r".into(), Arc::new(SampleFileSource), cx);
        v.set_find_source(Arc::new(SampleFindSource::default()), cx);
        v
    });
    vcx.run_until_parked();
    view.update(vcx, |v, cx| {
        v.set_tab(ExplorerTab::Search, cx);
        v.set_search("todo", cx);
    });
    vcx.run_until_parked();
    vcx.executor().advance_clock(std::time::Duration::from_millis(300));
    twice(&view, 1100.0, 760.0, vcx);
    (view, vcx)
}

#[gpui::test]
fn search_file_rows_are_28_and_match_rows_20_tall(cx: &mut TestAppContext) {
    let (_view, vcx) = searched(cx);
    let (tab, n) = _view.read_with(vcx, |v, _| (v.tab(), v.search_model().rows.len()));
    assert_eq!((tab, n), (ExplorerTab::Search, 6));
    let file = bounds(vcx, "fs-file-0");
    near("file row", num(file.size.height), 28.0, 0.5);
    let hit = bounds(vcx, "fs-match-1");
    near("match row", num(hit.size.height), 20.0, 0.5);
    near("match under file", num(hit.origin.y - file.origin.y), 28.0, 0.5);
}

fn md_fixture<'a>(cx: &'a mut TestAppContext, doc: &str) -> (Entity<FilesView>, &'a mut VisualTestContext) {
    let f = Arc::new(FakeChannels::default().with("ccm:watch", json!(true)).with("ccm:unwatch", json!(true)).with("ccm:list-dir", json!([])).with("ccm:read-file", json!({"kind": "text", "text": doc})));
    let hub: Arc<dyn Channels> = f;
    cx.update(|cx| install_globals(&StartOpts { prefs: false, ..Default::default() }, false, cx));
    cx.update(|cx| cx.set_global(ChannelHub(hub)));
    let (view, vcx) = cx.add_window_view(|_, cx| FilesView::new("/r".into(), Arc::new(LocalFileSource), cx));
    vcx.simulate_resize(size(px(1000.0), px(800.0)));
    vcx.run_until_parked();
    view.update(vcx, |v, cx| v.open_file("/r/a.md", None, cx));
    twice(&view, 1000.0, 800.0, vcx);
    (view, vcx)
}

fn wide_table() -> String {
    let head: String = (0..12).map(|i| format!("| column {i} ")).collect::<String>() + "|\n";
    let sep = "|---".repeat(12) + "|\n";
    let row: String = (0..12).map(|i| format!("| v{i} ")).collect::<String>() + "|\n";
    format!("{head}{sep}{row}")
}

#[gpui::test]
fn a_wide_markdown_table_scrolls_inside_its_block_instead_of_widening_the_page(cx: &mut TestAppContext) {
    let (_view, vcx) = md_fixture(cx, &wide_table());
    let scroll = bounds(vcx, "md-hscroll-0");
    let inner = bounds(vcx, "md-inner-0");
    assert!(num(scroll.size.width) < 1000.0, "block fits the page: {:?}", scroll.size);
    assert!(num(inner.size.width) >= 12.0 * 120.0 - 1.0, "inner keeps min column widths: {:?}", inner.size);
    assert!(num(inner.size.width) > num(scroll.size.width));
}

#[gpui::test]
fn a_narrow_markdown_table_fills_the_block_without_scrolling(cx: &mut TestAppContext) {
    let (_view, vcx) = md_fixture(cx, "| a | b |\n|---|---|\n| 1 | 2 |\n");
    let scroll = bounds(vcx, "md-hscroll-0");
    let inner = bounds(vcx, "md-inner-0");
    near("inner width", num(inner.size.width), num(scroll.size.width), 1.0);
}

#[gpui::test]
fn code_blocks_use_14_by_18_padding_and_quotes_a_3px_bar(cx: &mut TestAppContext) {
    let (_view, vcx) = md_fixture(cx, "> quoted line\n\n```\nlet x = 1;\n```\n");
    let quote = bounds(vcx, "md-quote");
    let text = bounds(vcx, "md-quote-text");
    near("quote bar + pad", num(text.origin.x - quote.origin.x), 3.0 + 13.0, 1.0);
    near("quote top pad", num(text.origin.y - quote.origin.y), 6.5, 1.0);
    let code = bounds(vcx, "md-code-0");
    let line = bounds(vcx, "md-code-text-0");
    near("code left pad", num(line.origin.x - code.origin.x), 18.0 + 1.0, 1.0);
    near("code top pad", num(line.origin.y - code.origin.y), 14.0 + 1.0, 1.0);
}

#[gpui::test]
fn the_files_header_keeps_find_and_wrap_inside_when_the_window_is_narrow(cx: &mut TestAppContext) {
    globals(cx, ThemeId::NeutralDark);
    let (view, vcx) = cx.add_window_view(|_, cx| FilesView::new("/r".into(), Arc::new(SampleFileSource), cx));
    vcx.simulate_resize(size(px(400.0), px(760.0)));
    twice(&view, 400.0, 760.0, vcx);
    let head = bounds(vcx, "files-head");
    let find = bounds(vcx, "files-find");
    let wrap = bounds(vcx, "files-wrap");
    assert!(wrap.right() <= head.right() + px(0.5), "wrap {wrap:?} head {head:?}");
    assert!(find.right() <= wrap.left() + px(0.5), "find {find:?} wrap {wrap:?}");
    assert!(num(find.size.height) <= 26.5, "find box {:?}", find.size);
    assert!(find.top() >= head.top() && find.bottom() <= head.bottom());
}

#[gpui::test]
fn the_editor_draws_14px_text_on_19px_rows(cx: &mut TestAppContext) {
    cx.update(|cx| cx.set_global(Theme::load(ThemeId::NeutralDark)));
    let text: String = (0..100).map(|i| format!("let line_{i} = {i};\n")).collect();
    let (v, vcx) = cx.add_window_view(|_, cx| CodeEditor::new("a.rs", &text, cx));
    vcx.simulate_resize(size(px(600.0), px(196.0)));
    twice(&v, 600.0, 196.0, vcx);
    let rows = v.read_with(vcx, |e, _| e.visible());
    assert_eq!(rows, 0..10);
}

#[test]
fn the_line_number_column_grows_only_when_14px_digits_no_longer_fit() {
    assert_eq!(f32::from(gutter_width(9)), 44.0);
    assert_eq!(f32::from(gutter_width(9999)), 44.0);
    assert!(f32::from(gutter_width(10000)) > 44.0);
}
