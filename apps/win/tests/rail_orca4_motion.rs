use super::rail_orca4_support;

use core_vm::motion::Mode;
use gpui::{Entity, TestAppContext, VisualTestContext};
use orrery_win::features::rail::rows::RowKind;
use orrery_win::features::rail::{BLUR_SLEEP, RailView, STEP, quiet_ink};
use orrery_win::ui::i18n::t;
use orrery_win::ui::theme::{Theme, ThemeId, contrast_ratio, mix};
use orrery_win::vm::status::Status;
use rail_orca4_support::{bounds, key_of, loaded, near, rail_of, row, stage};
use std::cell::Cell;
use std::rc::Rc;
use std::time::Duration;

fn renders_in(rail: &Entity<RailView>, span: Duration, cx: &mut VisualTestContext) -> usize {
    let seen = Rc::new(Cell::new(0));
    let sink = seen.clone();
    let sub = cx.update(|_, cx| cx.observe(rail, move |_, _| sink.set(sink.get() + 1)));
    let steps = (span.as_millis() / STEP.as_millis()) as usize;
    for _ in 0..steps {
        cx.executor().advance_clock(STEP);
        cx.run_until_parked();
    }
    drop(sub);
    seen.get()
}

const SECOND: Duration = Duration::from_secs(1);

#[gpui::test]
fn one_beat_turns_every_working_mark_twelve_times_a_second(cx: &mut TestAppContext) {
    let (root, cx) = loaded(40, 4, Mode::Full, cx);
    let rail = rail_of(&root, cx);
    let working = rail.read_with(cx, |r, _| r.rows().iter().filter(|x| matches!(x.kind, RowKind::Session { status: Status::Working, .. } | RowKind::Agent { status: Status::Working, .. })).count());
    assert!(working > 5, "{working}");
    let n = renders_in(&rail, SECOND, cx);
    assert_eq!(n, 12, "{working} working rows");
}

#[gpui::test]
fn reduced_motion_and_off_never_redraw(cx: &mut TestAppContext) {
    for mode in [Mode::Reduced, Mode::Off] {
        let (root, cx) = loaded(10, 2, mode, cx);
        let rail = rail_of(&root, cx);
        assert_eq!(renders_in(&rail, SECOND, cx), 0);
        assert!(!rail.read_with(cx, |r, _| r.is_beating()));
    }
}

#[gpui::test]
fn no_working_row_on_screen_stops_the_beat(cx: &mut TestAppContext) {
    let (root, cx) = loaded(10, 2, Mode::Full, cx);
    let rail = rail_of(&root, cx);
    assert!(rail.read_with(cx, |r, _| r.is_beating()));
    rail.update(cx, |r, cx| {
        r.set_mode(orrery_win::vm::prefs::RailMode::Compact, cx);
        r.set_status_filter(orrery_win::vm::orbit::StatusFilter::Needs, cx);
    });
    cx.run_until_parked();
    assert!(rail.read_with(cx, |r, _| !r.rows().is_empty()));
    let rest = renders_in(&rail, SECOND, cx);
    assert!(rest <= 1, "{rest}");
    assert!(!rail.read_with(cx, |r, _| r.is_beating()));
    rail.update(cx, |r, cx| r.set_status_filter(orrery_win::vm::orbit::StatusFilter::All, cx));
    cx.run_until_parked();
    assert_eq!(renders_in(&rail, SECOND, cx), 12);
}

#[gpui::test]
fn a_rail_that_is_not_drawn_stops_the_beat(cx: &mut TestAppContext) {
    let (root, cx) = loaded(10, 2, Mode::Full, cx);
    let rail = rail_of(&root, cx);
    assert_eq!(renders_in(&rail, SECOND, cx), 12);
    cx.dispatch_action(orrery_win::app::keymap::ToggleCompact);
    cx.run_until_parked();
    assert!(cx.debug_bounds("rail").is_none());
    assert!(renders_in(&rail, SECOND, cx) <= 1);
    assert!(!rail.read_with(cx, |r, _| r.is_beating()));
    cx.dispatch_action(orrery_win::app::keymap::ToggleCompact);
    cx.run_until_parked();
    assert_eq!(renders_in(&rail, SECOND, cx), 12);
}

#[gpui::test]
fn the_beat_sleeps_after_a_long_blur_and_wakes_on_focus(cx: &mut TestAppContext) {
    let (root, cx) = loaded(10, 2, Mode::Full, cx);
    let rail = rail_of(&root, cx);
    cx.update(|window, _| window.activate_window());
    cx.run_until_parked();
    cx.deactivate_window();
    assert_eq!(renders_in(&rail, SECOND, cx), 12);
    renders_in(&rail, BLUR_SLEEP, cx);
    assert_eq!(renders_in(&rail, SECOND * 2, cx), 0);
    cx.update(|window, _| window.activate_window());
    cx.run_until_parked();
    assert_eq!(renders_in(&rail, SECOND, cx), 12);
}

#[gpui::test]
fn opening_a_branch_grows_and_then_settles(cx: &mut TestAppContext) {
    let (root, cx) = stage(ThemeId::NeutralDark, Mode::Full, cx);
    let rail = rail_of(&root, cx);
    let key = key_of(&rail, cx, |k| matches!(k, RowKind::Project { .. }));
    let click = |cx: &mut VisualTestContext| {
        let at = row(cx, &key).center();
        cx.simulate_click(at, gpui::Modifiers::none());
        cx.run_until_parked();
    };
    let before = row(cx, "s:t-rail");
    click(cx);
    assert!(cx.debug_bounds("rail.row.s:t-rail").is_none());
    click(cx);
    std::thread::sleep(Duration::from_millis(220));
    rail.update(cx, |_, cx| cx.notify());
    cx.run_until_parked();
    near("settled", row(cx, "s:t-rail").origin.y, f32::from(before.origin.y));
}

#[gpui::test]
fn a_waiting_session_says_so_in_words(cx: &mut TestAppContext) {
    let (root, cx) = stage(ThemeId::NeutralDark, Mode::Off, cx);
    let rail = rail_of(&root, cx);
    let waits = key_of(&rail, cx, |k| matches!(k, RowKind::Session { status: Status::Waiting, .. }));
    let (label, line) = (bounds(cx, "rail.state.status.waiting"), row(cx, &waits));
    assert!(label.size.width > gpui::px(10.0) && line.contains(&label.center()), "{label:?} {line:?}");
    cx.update(|_, cx| {
        for s in [Status::Waiting, Status::Error, Status::Working, Status::Idle, Status::Done, Status::Stale, Status::Unknown] {
            assert!(!t(cx, s.key()).is_empty());
        }
    });
}

#[test]
fn tree_text_is_readable_on_every_fill() {
    for id in ThemeId::CORE {
        let th = Theme::load(id);
        let over = |bg, c: gpui::Hsla| mix(bg, gpui::Hsla { a: 1.0, ..c }, c.a);
        let card = over(th.chrome, th.extra.rail_selected);
        let picked = over(card, th.extra.rail_selected);
        for (what, bg) in [("rail", th.chrome), ("hover", over(th.chrome, th.extra.rail_hover)), ("card", card), ("row hover", over(card, th.fill)), ("picked", picked)] {
            let soft = if what == "picked" { over(bg, th.ink.opacity(0.8)) } else { quiet_ink(&th) };
            for (ink_name, ink) in [("lead", over(bg, th.ink.opacity(0.8))), ("age", soft), ("ink", th.ink)] {
                let got = contrast_ratio(ink, bg);
                assert!(got >= 4.5, "{} {what} {ink_name}: {got}", id.as_str());
            }
        }
    }
}
