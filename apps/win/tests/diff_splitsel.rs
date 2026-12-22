use super::diff_splitsel_kit;

use core_vm::diff::{DiffLayout, Side};
use diff_splitsel_kit::*;
use gpui::{Modifiers, MouseButton, MouseDownEvent, TestAppContext, VisualTestContext, point, px};
use orrery_win::ui::kit::{DiffSel, TextPos};
use orrery_win::ui::tokens::parts::CodeView;
use orrery_win::ui::tokens::Size;
use std::rc::Rc;
use std::sync::Arc;

const COPY: &str = if cfg!(target_os = "macos") { "cmd-c" } else { "ctrl-c" };

#[gpui::test]
fn dragging_across_rows_of_one_column_copies_only_that_column_without_padding(cx: &mut TestAppContext) {
    let (view, cx) = open(cx, Fixed::new(TEXT));
    let (a, b) = (row(&view, cx, Side::Left, "old alpha"), row(&view, cx, Side::Left, "old beta"));
    down(&view, cx, Side::Left, a, Col::Start, 1, Modifiers::none());
    drag(&view, cx, Side::Left, b, Col::End);
    up(&view, cx);
    assert_eq!(copied(&view, cx).as_deref(), Some("old alpha\nold beta"));
    assert_eq!(view.read_with(cx, |v, _| v.text_selection_side()), Some(Side::Left));
    let (c, d) = (row(&view, cx, Side::Left, "keep one"), row(&view, cx, Side::Left, "tail"));
    down(&view, cx, Side::Left, c, Col::Start, 1, Modifiers::none());
    drag(&view, cx, Side::Left, d, Col::End);
    up(&view, cx);
    assert_eq!(copied(&view, cx).as_deref(), Some(LEFT_ALL));
}

#[gpui::test]
fn a_drag_never_leaves_its_column_and_a_press_in_the_other_column_starts_fresh(cx: &mut TestAppContext) {
    let (view, cx) = open(cx, Fixed::new(TEXT));
    let (a, b) = (row(&view, cx, Side::Left, "old alpha"), row(&view, cx, Side::Right, "new beta"));
    down(&view, cx, Side::Left, a, Col::Start, 1, Modifiers::none());
    drag(&view, cx, Side::Left, a, Col::End);
    drag(&view, cx, Side::Right, b, Col::End);
    up(&view, cx);
    assert_eq!(copied(&view, cx).as_deref(), Some("old alpha"));
    down(&view, cx, Side::Right, b, Col::Start, 1, Modifiers::none());
    drag(&view, cx, Side::Right, b, Col::End);
    up(&view, cx);
    assert_eq!(copied(&view, cx).as_deref(), Some("new beta"));
    assert_eq!(view.read_with(cx, |v, _| v.text_selection_side()), Some(Side::Right));
}

#[gpui::test]
fn double_click_selects_a_word_triple_click_a_line_and_shift_click_grows(cx: &mut TestAppContext) {
    let (view, cx) = open(cx, Fixed::new(TEXT));
    let (a, b) = (row(&view, cx, Side::Left, "old alpha"), row(&view, cx, Side::Left, "old beta"));
    down(&view, cx, Side::Left, a, Col::End, 2, Modifiers::none());
    up(&view, cx);
    assert_eq!(copied(&view, cx).as_deref(), Some("alpha"));
    down(&view, cx, Side::Left, b, Col::End, 1, Modifiers::shift());
    up(&view, cx);
    assert_eq!(copied(&view, cx).as_deref(), Some("alpha\nold beta"));
    down(&view, cx, Side::Left, b, Col::Start, 3, Modifiers::none());
    up(&view, cx);
    assert_eq!(copied(&view, cx).as_deref(), Some("old beta"));
}

#[gpui::test]
fn combining_marks_stay_whole_when_a_word_is_picked(cx: &mut TestAppContext) {
    let (view, cx) = open(cx, Fixed::new(TEXT));
    let ix = row(&view, cx, Side::Right, "new alpha Vie\u{0302}\u{0323}t");
    down(&view, cx, Side::Right, ix, Col::End, 2, Modifiers::none());
    up(&view, cx);
    assert_eq!(copied(&view, cx).as_deref(), Some("Vie\u{0302}\u{0323}t"));
}

#[gpui::test]
fn select_all_takes_the_column_last_used_and_never_the_padding_or_the_other_side(cx: &mut TestAppContext) {
    let (view, cx) = open(cx, Fixed::new(TEXT));
    assert!(view.update(cx, |v, cx| v.select_all_text(cx)));
    assert_eq!(copied(&view, cx).as_deref(), Some(RIGHT_ALL));
    let a = row(&view, cx, Side::Left, "old alpha");
    down(&view, cx, Side::Left, a, Col::Start, 1, Modifiers::none());
    up(&view, cx);
    assert!(view.update(cx, |v, cx| v.select_all_text(cx)));
    assert_eq!(copied(&view, cx).as_deref(), Some(LEFT_ALL));
    assert_eq!(view.update(cx, |v, cx| v.copy_text_selection(cx)).as_deref(), Some(LEFT_ALL));
    assert_eq!(cx.read_from_clipboard().and_then(|c| c.text()).as_deref(), Some(LEFT_ALL));
}

#[gpui::test]
fn layout_switch_file_reload_and_fold_drop_the_selection_but_an_identical_reload_keeps_it(cx: &mut TestAppContext) {
    let git = Fixed::new(TEXT);
    let (view, cx) = open(cx, git.clone());
    assert!(view.update(cx, |v, cx| v.select_all_text(cx)));
    view.update(cx, |v, cx| v.refresh(cx));
    cx.run_until_parked();
    assert_eq!(copied(&view, cx).as_deref(), Some(RIGHT_ALL));
    git.set(&TEXT.replace("new gamma", "new gamma two"));
    view.update(cx, |v, cx| v.refresh(cx));
    cx.run_until_parked();
    assert!(view.read_with(cx, |v, _| v.text_selection().is_none()));
    assert!(view.update(cx, |v, cx| v.select_all_text(cx)));
    view.update(cx, |v, cx| v.set_layout(DiffLayout::Inline, cx));
    cx.run_until_parked();
    assert!(view.read_with(cx, |v, _| v.text_selection().is_none() && !v.has_text_selection()));
    view.update(cx, |v, cx| v.set_layout(DiffLayout::Split, cx));
    cx.run_until_parked();
    assert!(view.read_with(cx, |v, _| v.text_selection().is_none()));
}

#[gpui::test]
fn a_stale_split_selection_is_never_copied_in_inline(cx: &mut TestAppContext) {
    let (view, cx) = open(cx, Fixed::new(TEXT));
    let sel = DiffSel { anchor: TextPos { item: 1, col: 0 }, head: TextPos { item: 2, col: 3 } };
    view.update(cx, |v, cx| v.set_split_selection(Side::Left, Some(sel), cx));
    assert!(view.read_with(cx, |v, _| v.has_text_selection()));
    view.update(cx, |v, cx| v.set_layout(DiffLayout::Inline, cx));
    cx.run_until_parked();
    assert!(view.read_with(cx, |v, _| !v.has_text_selection() && v.text_selection_string().is_none()));
}

#[gpui::test]
fn selecting_text_never_changes_the_block_or_the_revert_target(cx: &mut TestAppContext) {
    let (view, cx) = open(cx, Fixed::new(TEXT));
    view.update(cx, |v, cx| v.request_revert(0, cx));
    let fresh = view.read_with(cx, |v, _| format!("{:?}", v.state().confirm));
    view.update(cx, |v, cx| v.cancel_pending(cx));
    let before = view.read_with(cx, |v, _| (v.state().selected.clone(), v.state().side, v.state().current, v.state().sel_range()));
    let (a, b) = (row(&view, cx, Side::Right, "new alpha Vie\u{0302}\u{0323}t"), row(&view, cx, Side::Right, "mid line"));
    down(&view, cx, Side::Right, a, Col::Start, 1, Modifiers::none());
    drag(&view, cx, Side::Right, b, Col::End);
    up(&view, cx);
    assert!(view.read_with(cx, |v, _| v.has_text_selection()));
    let after = view.read_with(cx, |v, _| (v.state().selected.clone(), v.state().side, v.state().current, v.state().sel_range()));
    assert_eq!(before, after);
    assert!(view.read_with(cx, |v, _| v.state().confirm.is_none()));
    view.update(cx, |v, cx| v.request_revert(0, cx));
    assert_eq!(view.read_with(cx, |v, _| format!("{:?}", v.state().confirm)), fresh);
}

#[gpui::test]
fn twenty_thousand_rows_are_not_rebuilt_while_the_mouse_moves(cx: &mut TestAppContext) {
    let mut text = String::from("diff --git a/f.txt b/f.txt\n--- a/f.txt\n+++ b/f.txt\n@@ -1,20000 +1,20000 @@\n");
    for i in 0..20_000 {
        text.push_str(&format!("-old{i}\n"));
    }
    for i in 0..20_000 {
        text.push_str(&format!("+new{i}\n"));
    }
    let (view, cx) = open(cx, Fixed::new(&text));
    let ptrs = |cx: &VisualTestContext| view.read_with(cx, |v, _| (Rc::as_ptr(&v.state().diff) as usize, Arc::as_ptr(&v.state().diff.split_items) as usize, Arc::as_ptr(&v.state().diff.split) as usize));
    let before = ptrs(cx);
    assert!(view.read_with(cx, |v, _| v.state().diff.split_items.0.len() >= 20_000));
    down(&view, cx, Side::Left, 0, Col::Start, 1, Modifiers::none());
    for i in 0..300 {
        drag(&view, cx, Side::Left, 1 + i % 20, if i % 2 == 0 { Col::End } else { Col::Start });
    }
    up(&view, cx);
    assert_eq!(ptrs(cx), before);
    assert!(view.read_with(cx, |v, _| v.has_text_selection()));
    assert!(view.update(cx, |v, cx| v.select_all_text(cx)));
    let all = copied(&view, cx).expect("text");
    assert_eq!(all.lines().count(), 20_000);
    assert!(all.starts_with("old0\nold1\n") && all.ends_with("old19999"));
    assert_eq!(ptrs(cx), before);
}


#[gpui::test]
fn folded_rows_are_never_copied_and_opening_a_fold_drops_the_selection(cx: &mut TestAppContext) {
    let mut text = String::from("diff --git a/f.txt b/f.txt\n--- a/f.txt\n+++ b/f.txt\n@@ -1,25 +1,25 @@\n");
    for i in 1..=12 {
        text.push_str(&format!(" ctx{i:02}\n"));
    }
    text.push_str("-old\n+new\n");
    for i in 13..=24 {
        text.push_str(&format!(" ctx{i:02}\n"));
    }
    let (view, cx) = open(cx, Fixed::new(&text));
    let key = view.read_with(cx, |v, _| {
        v.state().diff.split.left.iter().find_map(|r| match r {
            core_vm::diff::SplitRow::Fold { key, .. } => Some(key.clone()),
            _ => None,
        })
    });
    let key = key.expect("a fold row");
    assert!(view.update(cx, |v, cx| v.select_all_text(cx)));
    let folded = copied(&view, cx).expect("text");
    assert!(folded.lines().count() < 25 && !folded.contains("ctx01") && folded.contains("new"));
    view.update(cx, |v, cx| v.expand_split_fold(&key, cx));
    assert!(view.read_with(cx, |v, _| v.text_selection().is_none()));
    assert!(view.update(cx, |v, cx| v.select_all_text(cx)));
    let opened = copied(&view, cx).expect("text");
    assert!(opened.lines().count() > folded.lines().count() && opened.contains("ctx01"));
    assert!(!opened.contains("\u{22EF}"));
}

#[gpui::test]
fn a_click_that_ends_a_text_selection_does_not_move_the_current_block(cx: &mut TestAppContext) {
    let (view, cx) = open(cx, Fixed::new(TEXT));
    let before = view.read_with(cx, |v, _| v.state().current);
    let (a, b) = (row(&view, cx, Side::Right, "new beta"), row(&view, cx, Side::Right, "mid line"));
    down(&view, cx, Side::Right, a, Col::Start, 1, Modifiers::none());
    drag(&view, cx, Side::Right, b, Col::End);
    up(&view, cx);
    view.update_in(cx, |v, window, cx| v.split_click(Some(0), window, cx));
    assert_eq!(view.read_with(cx, |v, _| v.state().current), before);
    assert!(view.read_with(cx, |v, _| v.has_text_selection()));
    view.update(cx, |v, cx| v.clear_text_selection(cx));
    view.update_in(cx, |v, window, cx| v.split_click(Some(0), window, cx));
    assert_eq!(view.read_with(cx, |v, _| v.state().current), Some(0));
}


#[gpui::test]
fn a_real_drag_then_ctrl_c_puts_the_column_text_on_the_clipboard(cx: &mut TestAppContext) {
    let (view, cx) = open(cx, Fixed::new(TEXT));
    let (a, b) = (row(&view, cx, Side::Left, "old alpha"), row(&view, cx, Side::Left, "old beta"));
    down(&view, cx, Side::Left, a, Col::Start, 1, Modifiers::none());
    drag(&view, cx, Side::Left, b, Col::End);
    up(&view, cx);
    cx.simulate_keystrokes(COPY);
    assert_eq!(cx.read_from_clipboard().and_then(|c| c.text()).as_deref(), Some("old alpha\nold beta"));
}

#[gpui::test]
fn a_real_drag_into_the_other_column_keeps_the_first_column(cx: &mut TestAppContext) {
    let (view, cx) = open(cx, Fixed::new(TEXT));
    let (a, b) = (row(&view, cx, Side::Left, "old alpha"), row(&view, cx, Side::Right, "new beta"));
    down(&view, cx, Side::Left, a, Col::Start, 1, Modifiers::none());
    drag(&view, cx, Side::Left, a, Col::End);
    drag(&view, cx, Side::Right, b, Col::End);
    up(&view, cx);
    assert_eq!(copied(&view, cx).as_deref(), Some("old alpha"));
    assert_eq!(view.read_with(cx, |v, _| v.text_selection_side()), Some(Side::Left));
}

#[gpui::test]
fn a_real_single_click_still_moves_the_current_block(cx: &mut TestAppContext) {
    let (view, cx) = open(cx, Fixed::new(TEXT));
    let (a, g) = (row(&view, cx, Side::Left, "old alpha"), row(&view, cx, Side::Left, "gone line"));
    down(&view, cx, Side::Left, a, Col::End, 1, Modifiers::none());
    up(&view, cx);
    assert_eq!(view.read_with(cx, |v, _| v.state().current), Some(0));
    down(&view, cx, Side::Left, g, Col::End, 1, Modifiers::none());
    up(&view, cx);
    assert_eq!(view.read_with(cx, |v, _| v.state().current), Some(1));
    assert!(view.read_with(cx, |v, _| v.text_selection().is_none()));
}

#[gpui::test]
fn a_real_click_on_the_revert_button_asks_to_revert_and_starts_no_text_selection(cx: &mut TestAppContext) {
    let (view, cx) = open(cx, Fixed::new(TEXT));
    let a = row(&view, cx, Side::Right, "new alpha Vie\u{0302}\u{0323}t");
    let b = view.read_with(cx, |v, _| v.split_pane_bounds(Side::Right));
    let at = point(b.origin.x + Size::GUTTER + CodeView::ROW / 2.0, b.origin.y + px(f32::from(CodeView::ROW) * (a as f32 + 0.5)));
    LAST.with(|l| l.set(at));
    cx.simulate_event(MouseDownEvent { position: at, modifiers: Modifiers::none(), button: MouseButton::Left, click_count: 1, first_mouse: false });
    cx.simulate_mouse_up(at, MouseButton::Left, Modifiers::none());
    assert!(view.read_with(cx, |v, _| v.state().confirm.is_some()));
    assert!(view.read_with(cx, |v, _| v.text_selection().is_none() && !v.has_text_selection()));
}

#[gpui::test]
fn a_real_wheel_scroll_over_the_list_still_moves_it(cx: &mut TestAppContext) {
    let mut text = String::from("diff --git a/f.txt b/f.txt\n--- a/f.txt\n+++ b/f.txt\n@@ -1,200 +1,200 @@\n");
    for i in 0..200 {
        text.push_str(&format!("-old{i}\n"));
    }
    for i in 0..200 {
        text.push_str(&format!("+new{i}\n"));
    }
    let (view, cx) = open(cx, Fixed::new(&text));
    let at = spot(&view, cx, Side::Left, 3, Col::End);
    cx.simulate_mouse_move(at, None, Modifiers::none());
    cx.simulate_event(gpui::ScrollEvent { position: at, delta: gpui::ScrollDelta::Pixels(point(px(0.0), px(-300.0))), modifiers: Modifiers::none(), touch_phase: gpui::TouchPhase::Moved, source: Default::default() });
    paint(&view, cx);
    assert!(view.read_with(cx, |v, _| v.split_scroll_top(Side::Left)) > 100.0);
}

#[gpui::test]
fn dragging_below_the_column_autoscrolls_and_extends_the_selection(cx: &mut TestAppContext) {
    let mut text = String::from("diff --git a/f.txt b/f.txt\n--- a/f.txt\n+++ b/f.txt\n@@ -1,300 +1,300 @@\n");
    for i in 0..300 {
        text.push_str(&format!("-old{i}\n"));
    }
    for i in 0..300 {
        text.push_str(&format!("+new{i}\n"));
    }
    let (view, cx) = open(cx, Fixed::new(&text));
    down(&view, cx, Side::Left, 2, Col::Start, 1, Modifiers::none());
    drag(&view, cx, Side::Left, 5, Col::End);
    let b = view.read_with(cx, |v, _| v.split_pane_bounds(Side::Left));
    let below = point(b.origin.x + px(120.0), b.origin.y + b.size.height - px(1.0));
    cx.simulate_mouse_move(below, MouseButton::Left, Modifiers::none());
    for _ in 0..40 {
        cx.executor().advance_clock(std::time::Duration::from_millis(60));
        cx.run_until_parked();
    }
    paint(&view, cx);
    let head = view.read_with(cx, |v, _| v.text_selection().map(|s| s.head.item)).expect("selection");
    assert!(head > 40, "head {head}");
    assert!(view.read_with(cx, |v, _| v.split_scroll_top(Side::Left)) > 100.0);
    up(&view, cx);
}
