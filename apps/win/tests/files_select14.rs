use super::files_select14_kit;

use files_select14_kit::*;
use gpui::{Modifiers, TestAppContext, px};
use std::time::Duration;

const SEL_ALL: &str = if cfg!(target_os = "macos") { "cmd-a" } else { "ctrl-a" };
const COPY: &str = if cfg!(target_os = "macos") { "cmd-c" } else { "ctrl-c" };

const SRC: &str = "fn alpha() {}\nlet beta = gamma;\n    // Vie\u{0302}\u{0323}t và \u{1F468}\u{200D}\u{1F469} xong\nlast line\n";

fn opened<'a>(cx: &'a mut TestAppContext, body: &str) -> (gpui::Entity<orrery_win::features::files::FilesView>, &'a mut gpui::VisualTestContext) {
    let f = fake();
    f.set("ccm:read-file", text(body));
    let (view, cx) = setup(&f, cx);
    open(&view, "/r/a.txt", cx);
    (view, cx)
}

#[gpui::test]
fn dragging_across_rows_copies_the_text_without_line_numbers(cx: &mut TestAppContext) {
    let (view, cx) = opened(cx, SRC);
    down(&view, cx, 0, Col::Start, 1, Modifiers::none());
    drag(&view, cx, 1, Col::End);
    up(cx);
    assert_eq!(copied(&view, cx).as_deref(), Some("fn alpha() {}\nlet beta = gamma;"));
    down(&view, cx, 1, Col::Start, 1, Modifiers::none());
    drag(&view, cx, 3, Col::End);
    up(cx);
    assert_eq!(copied(&view, cx).as_deref(), Some("let beta = gamma;\n    // Vie\u{0302}\u{0323}t và \u{1F468}\u{200D}\u{1F469} xong\nlast line"));
}

#[gpui::test]
fn double_click_picks_a_word_triple_click_a_line_and_shift_click_grows(cx: &mut TestAppContext) {
    let (view, cx) = opened(cx, SRC);
    down(&view, cx, 1, Col::Start, 2, Modifiers::none());
    up(cx);
    assert_eq!(copied(&view, cx).as_deref(), Some("let"));
    down(&view, cx, 3, Col::End, 1, Modifiers::shift());
    up(cx);
    assert_eq!(copied(&view, cx).as_deref(), Some("let beta = gamma;\n    // Vie\u{0302}\u{0323}t và \u{1F468}\u{200D}\u{1F469} xong\nlast line"));
    down(&view, cx, 0, Col::Start, 3, Modifiers::none());
    up(cx);
    assert_eq!(copied(&view, cx).as_deref(), Some("fn alpha() {}"));
}

#[gpui::test]
fn combining_marks_and_emoji_are_never_cut(cx: &mut TestAppContext) {
    let (view, cx) = opened(cx, SRC);
    down(&view, cx, 2, Col::End, 2, Modifiers::none());
    up(cx);
    assert_eq!(copied(&view, cx).as_deref(), Some("xong"));
    down(&view, cx, 2, Col::Start, 3, Modifiers::none());
    up(cx);
    assert_eq!(copied(&view, cx).as_deref(), Some("    // Vie\u{0302}\u{0323}t và \u{1F468}\u{200D}\u{1F469} xong"));
}

#[gpui::test]
fn ctrl_a_takes_only_the_file_text_and_ctrl_c_puts_it_on_the_clipboard(cx: &mut TestAppContext) {
    let (view, cx) = opened(cx, SRC);
    down(&view, cx, 0, Col::Start, 1, Modifiers::none());
    up(cx);
    cx.simulate_keystrokes(SEL_ALL);
    assert_eq!(copied(&view, cx).as_deref(), Some(SRC));
    cx.simulate_keystrokes(COPY);
    assert_eq!(clipboard(cx).as_deref(), Some(SRC));
    cx.simulate_keystrokes("escape");
    assert!(view.read_with(cx, |v, _| v.text_selection().is_none()));
}

#[gpui::test]
fn dragging_past_the_bottom_edge_scrolls_and_extends_the_selection(cx: &mut TestAppContext) {
    let body: String = (0..20_000).map(|i| format!("line {i}\n")).collect();
    let (view, cx) = opened(cx, &body);
    let before = view.read_with(cx, |v, _| v.items_addr());
    down(&view, cx, 0, Col::Start, 1, Modifiers::none());
    let b = area(&view, cx);
    drag_to(cx, gpui::point(b.origin.x + px(80.0), b.origin.y + b.size.height + px(2.0)));
    for _ in 0..150 {
        cx.executor().advance_clock(Duration::from_millis(60));
        cx.run_until_parked();
    }
    up(cx);
    let head = view.read_with(cx, |v, _| v.text_selection().map(|s| s.head.item)).expect("selection");
    assert!(head > 60, "auto scroll moved the head to row {head}");
    assert_eq!(view.read_with(cx, |v, _| v.items_addr()), before, "dragging never rebuilt the data");
    let got = copied(&view, cx).expect("text");
    assert!(got.starts_with("line 0\nline 1\n") && got.lines().count() > 60);
}

#[gpui::test]
fn a_twenty_thousand_line_file_selects_all_in_one_copy(cx: &mut TestAppContext) {
    let body: String = (0..20_000).map(|i| format!("row {i}\n")).collect();
    let (view, cx) = opened(cx, &body);
    let before = view.read_with(cx, |v, _| v.items_addr());
    assert!(view.update(cx, |v, cx| v.select_all_text(cx)));
    paint(cx);
    assert_eq!(view.update(cx, |v, cx| v.copy_text_selection(cx)).map(|t| t.len()), Some(body.len()));
    assert_eq!(view.read_with(cx, |v, _| v.items_addr()), before);
}

#[gpui::test]
fn a_line_of_megabytes_shows_a_cut_but_copies_every_character(cx: &mut TestAppContext) {
    let long = "x".repeat(3 << 20);
    let body = format!("head\n{long}\ntail\n");
    let (view, cx) = opened(cx, &body);
    assert!(view.read_with(cx, |v, _| v.shown_len(1)) <= orrery_win::ui::kit::LINE_SHOW_MAX);
    assert_eq!(view.read_with(cx, |v, _| v.shown_len(0)), 4);
    down(&view, cx, 1, Col::Start, 3, Modifiers::none());
    up(cx);
    assert_eq!(copied(&view, cx).map(|t| t.len()), Some(long.len()));
    assert!(view.update(cx, |v, cx| v.select_all_text(cx)));
    paint(cx);
    assert_eq!(copied(&view, cx).map(|t| t.len()), Some(body.len()));
}
