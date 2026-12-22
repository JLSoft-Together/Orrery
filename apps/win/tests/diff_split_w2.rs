#[allow(dead_code)]
use super::diff_splitsel_kit;

use core_vm::diff::{DiffLayout, Side};
use diff_splitsel_kit::*;
use gpui::{Bounds, Modifiers, MouseButton, MouseDownEvent, Pixels, TestAppContext, VisualTestContext, px};
use orrery_win::features::changes::ChangesView;
use orrery_win::ui::tokens::parts::CodeView;
use std::rc::Rc;
use std::sync::{Arc, Mutex};

fn long_text() -> String {
    let long = "word ".repeat(80);
    format!("diff --git a/f.txt b/f.txt\n--- a/f.txt\n+++ b/f.txt\n@@ -1,3 +1,3 @@\n keep\n-short old\n+{long}\n tail\n")
}

fn bounds(cx: &mut VisualTestContext, name: &'static str) -> Bounds<Pixels> {
    cx.debug_bounds(name).unwrap_or_else(|| panic!("{name} not painted"))
}

fn wrapped<'a>(cx: &'a mut TestAppContext, text: &str) -> (gpui::Entity<ChangesView>, &'a mut VisualTestContext) {
    let (view, cx) = open(cx, Fixed::new(text));
    view.update(cx, |v, cx| v.toggle_wrap(cx));
    paint(&view, cx);
    (view, cx)
}

#[gpui::test]
fn wrapped_pairs_take_the_height_of_the_taller_side_and_never_leave_the_view(cx: &mut TestAppContext) {
    let (view, cx) = wrapped(cx, &long_text());
    assert_eq!(view.read_with(cx, |v, _| v.split_pairs().to_vec()), vec![(Some(0), Some(0)), (Some(1), Some(1)), (Some(2), Some(2))]);
    let (l, r) = (bounds(cx, "chg-wrap-l-1"), bounds(cx, "chg-wrap-r-1"));
    assert_eq!(l.size.height, r.size.height);
    assert!(l.size.height > CodeView::ROW * 2.0, "{l:?}");
    assert_eq!(l.origin.y, r.origin.y);
    assert!(r.origin.x + r.size.width <= px(1280.0));
    let next = bounds(cx, "chg-wrap-l-2");
    assert_eq!(next.origin.y, l.origin.y + l.size.height);
}

#[gpui::test]
fn a_wrapped_drag_takes_whole_lines_of_one_column(cx: &mut TestAppContext) {
    let (view, cx) = wrapped(cx, TEXT);
    let (a, b) = (bounds(cx, "chg-wrap-l-1").center(), bounds(cx, "chg-wrap-l-2").center());
    cx.simulate_event(MouseDownEvent { position: a, modifiers: Modifiers::none(), button: MouseButton::Left, click_count: 1, first_mouse: false });
    cx.simulate_mouse_move(b, MouseButton::Left, Modifiers::none());
    cx.simulate_mouse_up(b, MouseButton::Left, Modifiers::none());
    assert_eq!(copied(&view, cx).as_deref(), Some("old alpha\nold beta"));
    assert_eq!(view.read_with(cx, |v, _| v.text_selection_side()), Some(Side::Left));
}

#[gpui::test]
fn a_real_click_on_a_column_opens_the_note_box_for_that_side(cx: &mut TestAppContext) {
    let (view, cx) = open(cx, Fixed::new(TEXT));
    let ix = row(&view, cx, Side::Left, "old beta");
    let at = spot(&view, cx, Side::Left, ix, Col::End);
    cx.simulate_click(at, Modifiers::none());
    paint(&view, cx);
    let draft = view.read_with(cx, |v, _| v.draft_for_selection()).expect("draft");
    assert_eq!((draft.start_line, draft.side, draft.snippet), (Some(3), Some(Side::Left), vec!["old beta".to_owned()]));
    assert!(cx.debug_bounds("chg-composer").is_some());
}

#[gpui::test]
fn notes_map_each_column_to_its_own_lines_and_stay_fresh(cx: &mut TestAppContext) {
    let (view, cx) = open(cx, Fixed::new(TEXT));
    let pick = |view: &gpui::Entity<ChangesView>, cx: &mut VisualTestContext, side: Side, text: &str, extend: bool| {
        let ix = row(view, cx, side, text);
        let src = view.read_with(cx, |v, _| if side == Side::Left { v.state().diff.split_src.0[ix] } else { v.state().diff.split_src.1[ix] });
        view.update_in(cx, |v, window, cx| v.split_line_click(side, src, None, extend, window, cx));
    };
    pick(&view, cx, Side::Left, "old alpha", false);
    pick(&view, cx, Side::Left, "mid line", true);
    let left = view.read_with(cx, |v, _| v.draft_for_selection()).expect("left");
    assert_eq!(left.snippet, ["old alpha", "old beta", "mid line"]);
    assert_eq!((left.start_line, left.end_line, left.side), (Some(2), Some(4), Some(Side::Left)));
    pick(&view, cx, Side::Right, "new beta", true);
    let right = view.read_with(cx, |v, _| v.draft_for_selection()).expect("right");
    assert_eq!((right.start_line, right.end_line, right.snippet.clone()), (Some(3), Some(3), vec!["new beta".to_owned()]));
    pick(&view, cx, Side::Left, "old alpha", false);
    pick(&view, cx, Side::Left, "mid line", true);
    view.update(cx, |v, cx| {
        v.set_comment_text("why", cx);
        v.save_comment(cx);
    });
    view.update(cx, |v, cx| v.refresh(cx));
    cx.run_until_parked();
    view.read_with(cx, |v, _| {
        assert_eq!(v.state().comments.len(), 1);
        assert!(!v.state().comments[0].stale);
    });
}

#[gpui::test]
fn leaving_split_forgets_which_column_the_note_came_from(cx: &mut TestAppContext) {
    let (view, cx) = open(cx, Fixed::new(TEXT));
    let ix = row(&view, cx, Side::Right, "new beta");
    let src = view.read_with(cx, |v, _| v.state().diff.split_src.1[ix]);
    view.update_in(cx, |v, window, cx| v.split_line_click(Side::Right, src, None, false, window, cx));
    view.update(cx, |v, cx| v.set_layout(DiffLayout::Inline, cx));
    cx.run_until_parked();
    assert!(view.read_with(cx, |v, _| v.state().sel_side.is_none() && v.state().sel.is_some()));
}

#[gpui::test]
fn review_runs_only_on_click_for_the_repo_of_this_pane(cx: &mut TestAppContext) {
    let (view, cx) = open(cx, Fixed::new(TEXT));
    let asked = Arc::new(Mutex::new(Vec::<String>::new()));
    let log = asked.clone();
    let missing = view.update(cx, |v, cx| {
        v.set_review(Rc::new(move |repo, _| log.lock().expect("log").push(repo.to_owned())), Arc::new(|| false), cx);
        v.review_reason()
    });
    assert_eq!(missing, None);
    cx.run_until_parked();
    assert_eq!(view.read_with(cx, |v, _| v.review_hint()), "changes.review.noCodex");
    paint(&view, cx);
    assert!(asked.lock().expect("log").is_empty());
    let at = bounds(cx, "chg-review").center();
    cx.simulate_click(at, Modifiers::none());
    cx.run_until_parked();
    assert_eq!(*asked.lock().expect("log"), ["/r/orrery"]);
}

#[gpui::test]
fn twenty_thousand_wrapped_rows_pair_once_and_paint_only_what_shows(cx: &mut TestAppContext) {
    let mut text = String::from("diff --git a/f.txt b/f.txt\n--- a/f.txt\n+++ b/f.txt\n@@ -1,10000 +1,10000 @@\n");
    for i in 0..10_000 {
        text.push_str(&format!("-old{i}\n"));
    }
    for i in 0..10_000 {
        text.push_str(&format!("+new{i}\n"));
    }
    let (view, cx) = wrapped(cx, &text);
    let first = view.read_with(cx, |v, _| v.split_pairs().as_ptr() as usize);
    paint(&view, cx);
    assert_eq!(view.read_with(cx, |v, _| (v.split_pairs().as_ptr() as usize, v.split_pairs().len())), (first, 10_000));
    assert!(cx.debug_bounds("chg-wrap-l-0").is_some());
    assert!(cx.debug_bounds("chg-wrap-l-5000").is_none());
}

fn far_text() -> String {
    let mut text = String::from("diff --git a/f.txt b/f.txt\n--- a/f.txt\n+++ b/f.txt\n@@ -1,600 +1,602 @@\n+first\n");
    for i in 0..600 {
        text.push_str(&format!(" ctx{i}\n"));
    }
    text.push_str("+last\n");
    text
}

fn jump_to_last_block(view: &gpui::Entity<ChangesView>, cx: &mut VisualTestContext) {
    view.update_in(cx, |v, window, cx| {
        v.split_click(Some(1), window, cx);
        v.reveal_current();
        cx.notify();
    });
    paint(view, cx);
}

fn open_unfolded(cx: &mut TestAppContext) -> (gpui::Entity<ChangesView>, &mut VisualTestContext) {
    let (view, cx) = open(cx, Fixed::new(&far_text()));
    view.update(cx, |v, cx| v.set_opts(core_vm::diff::DiffOpts { collapse: false, ..v.opts() }, cx));
    cx.run_until_parked();
    paint(&view, cx);
    (view, cx)
}

#[gpui::test]
fn jumping_to_a_far_block_lands_on_it_in_wrapped_split_and_inline(cx: &mut TestAppContext) {
    let (view, cx) = open_unfolded(cx);
    view.update(cx, |v, cx| v.toggle_wrap(cx));
    paint(&view, cx);
    jump_to_last_block(&view, cx);
    assert!(view.read_with(cx, |v, cx| v.first_visible_row(cx)) > 500);
    view.update(cx, |v, cx| v.set_layout(DiffLayout::Inline, cx));
    cx.run_until_parked();
    paint(&view, cx);
    jump_to_last_block(&view, cx);
    assert!(view.read_with(cx, |v, cx| v.first_visible_row(cx)) > 500);
}

#[gpui::test]
fn turning_wrap_on_keeps_the_current_block_in_view(cx: &mut TestAppContext) {
    let (view, cx) = open_unfolded(cx);
    view.update_in(cx, |v, window, cx| v.split_click(Some(1), window, cx));
    view.update(cx, |v, cx| v.toggle_wrap(cx));
    paint(&view, cx);
    assert!(view.read_with(cx, |v, cx| v.first_visible_row(cx)) > 500);
}
