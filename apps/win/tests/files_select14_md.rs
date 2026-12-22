use super::files_select14_kit;

use files_select14_kit::*;
use gpui::{Entity, Modifiers, Point, Pixels, TestAppContext, VisualTestContext};
use orrery_win::features::files::FilesView;

const SEL_ALL: &str = if cfg!(target_os = "macos") { "cmd-a" } else { "ctrl-a" };
const COPY: &str = if cfg!(target_os = "macos") { "cmd-c" } else { "ctrl-c" };

const DOC: &str = "# Title\n\nHello **bold** world with [a link](docs/n.md) end.\n\nSecond para\n\n- item one\n- item two\n\n```\ncode a\ncode b\n```\n\n| h1 | h2 |\n|---|---|\n| c1 | c2 |\n";
const PARA: &str = "Hello bold world with a link end.";
const PLAIN_ALL: &str = "Title\n\nHello bold world with a link end.\n\nSecond para\n\nitem one\nitem two\n\ncode a\ncode b\n\nh1\th2\nc1\tc2";

fn opened<'a>(cx: &'a mut TestAppContext, f: &std::sync::Arc<orrery_win::vm::channels::FakeChannels>) -> (Entity<FilesView>, &'a mut VisualTestContext) {
    f.set("ccm:read-file", text(DOC));
    let (view, cx) = setup(f, cx);
    open(&view, "/r/a.md", cx);
    (view, cx)
}

fn at(view: &Entity<FilesView>, cx: &VisualTestContext, row: usize, col: usize) -> Point<Pixels> {
    view.read_with(cx, |v, _| v.md_point_at(row, col)).expect("row painted")
}

fn select(view: &Entity<FilesView>, cx: &mut VisualTestContext, from: (usize, usize), to: (usize, usize)) {
    let (a, b) = (at(view, cx, from.0, from.1), at(view, cx, to.0, to.1));
    down_at(cx, a, 1, Modifiers::none());
    drag_to(cx, b);
    up(cx);
}

#[gpui::test]
fn dragging_inside_one_block_copies_plain_words_without_markup(cx: &mut TestAppContext) {
    let f = fake();
    let (view, cx) = opened(cx, &f);
    assert!(view.read_with(cx, |v, _| v.md_on()));
    select(&view, cx, (1, 6), (1, 10));
    assert_eq!(copied(&view, cx).as_deref(), Some("bold"));
    select(&view, cx, (1, 0), (1, PARA.len()));
    assert_eq!(copied(&view, cx).as_deref(), Some(PARA));
}

#[gpui::test]
fn dragging_across_blocks_copies_every_row_with_a_blank_line_between_blocks(cx: &mut TestAppContext) {
    let f = fake();
    let (view, cx) = opened(cx, &f);
    select(&view, cx, (1, 6), (2, 6));
    assert_eq!(copied(&view, cx).as_deref(), Some("bold world with a link end.\n\nSecond"));
    select(&view, cx, (3, 0), (6, 6));
    assert_eq!(copied(&view, cx).as_deref(), Some("item one\nitem two\n\ncode a\ncode b"));
}

#[gpui::test]
fn select_all_and_ctrl_c_copy_the_whole_preview_as_plain_text(cx: &mut TestAppContext) {
    let f = fake();
    let (view, cx) = opened(cx, &f);
    let p = at(&view, cx, 1, 0);
    down_at(cx, p, 1, Modifiers::none());
    up(cx);
    cx.simulate_keystrokes(SEL_ALL);
    assert_eq!(copied(&view, cx).as_deref(), Some(PLAIN_ALL));
    cx.simulate_keystrokes(COPY);
    assert_eq!(clipboard(cx).as_deref(), Some(PLAIN_ALL));
}

#[gpui::test]
fn double_click_picks_a_word_and_triple_click_a_whole_block_line(cx: &mut TestAppContext) {
    let f = fake();
    let (view, cx) = opened(cx, &f);
    let p = at(&view, cx, 2, 8);
    down_at(cx, p, 2, Modifiers::none());
    up(cx);
    assert_eq!(copied(&view, cx).as_deref(), Some("para"));
    down_at(cx, p, 3, Modifiers::none());
    up(cx);
    assert_eq!(copied(&view, cx).as_deref(), Some("Second para"));
}

#[gpui::test]
fn a_plain_click_on_a_link_opens_it_but_dragging_over_a_link_does_not(cx: &mut TestAppContext) {
    let f = fake();
    let (view, cx) = opened(cx, &f);
    let link = PARA.find("a link").expect("link text");
    let reads = f.called("ccm:read-file");
    select(&view, cx, (1, 0), (1, link + 3));
    select(&view, cx, (1, link + 2), (1, link + 4));
    cx.run_until_parked();
    assert_eq!(f.called("ccm:read-file"), reads, "dragging across or from a link never opens it");
    assert_eq!(copied(&view, cx).as_deref(), Some("li"));
    let p = at(&view, cx, 1, link + 2);
    down_at(cx, p, 1, Modifiers::none());
    up(cx);
    cx.run_until_parked();
    assert_eq!(f.called("ccm:read-file"), reads + 1, "a click opens the target once");
}

#[gpui::test]
fn the_selection_goes_away_when_the_view_switches_to_source(cx: &mut TestAppContext) {
    let f = fake();
    let (view, cx) = opened(cx, &f);
    select(&view, cx, (1, 0), (2, 3));
    assert!(view.read_with(cx, |v, _| v.has_text_selection()));
    view.update(cx, |v, cx| v.set_doc_mode(orrery_win::features::files::ViewMode::Source, cx));
    assert!(view.read_with(cx, |v, _| v.text_selection().is_none()));
}
