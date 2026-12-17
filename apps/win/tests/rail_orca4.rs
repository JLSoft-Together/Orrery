mod rail_orca4_support;

use core_vm::motion::Mode;
use gpui::{Modifiers, TestAppContext, px};
use orrery_win::features::rail::rows::RowKind;
use orrery_win::ui::kit::indent;
use orrery_win::ui::theme::ThemeId;
use orrery_win::ui::tokens::Space;
use orrery_win::vm::prefs::RailMode;
use rail_orca4_support::{bounds, key_of, near, rail_of, row, stage};

fn is_session(k: &RowKind, want: &str) -> bool {
    matches!(k, RowKind::Session { id, .. } if id == want)
}

#[gpui::test]
fn the_tree_is_280_wide_with_28_projects_and_24_agents(cx: &mut TestAppContext) {
    let (root, cx) = stage(ThemeId::NeutralDark, Mode::Off, cx);
    let rail = rail_of(&root, cx);
    near("width", bounds(cx, "rail").size.width, 280.0);
    for (what, want, pick) in [
        ("machine", 32.0, (|k| matches!(k, RowKind::Machine { .. })) as fn(&RowKind) -> bool),
        ("project", 28.0, |k| matches!(k, RowKind::Project { .. })),
        ("session", 24.0, |k| matches!(k, RowKind::Session { .. })),
        ("agent", 24.0, |k| matches!(k, RowKind::Agent { .. })),
    ] {
        let key = key_of(&rail, cx, pick);
        near(what, row(cx, &key).size.height, want);
    }
}

#[gpui::test]
fn the_tree_still_steps_by_ten(cx: &mut TestAppContext) {
    assert_eq!(Space::TREE_INDENT, px(10.0));
    let (root, cx) = stage(ThemeId::NeutralDark, Mode::Off, cx);
    let rail = rail_of(&root, cx);
    let left = bounds(cx, "rail").origin.x;
    let project = key_of(&rail, cx, |k| matches!(k, RowKind::Project { .. }));
    let card = key_of(&rail, cx, |k| matches!(k, RowKind::Worktree { .. }));
    let agent = key_of(&rail, cx, |k| matches!(k, RowKind::Agent { .. }));
    for (part, key, depth) in [("lead", project, 1), ("lead", card, 2), ("mark", "s:t-rail".to_owned(), 3), ("mark", agent, 4)] {
        let lead = bounds(cx, &format!("rail.{part}.{key}"));
        near(&key, lead.origin.x - left, f32::from(indent(depth)));
    }
}

#[gpui::test]
fn the_worktree_card_is_one_line_open_and_two_lines_folded(cx: &mut TestAppContext) {
    let (root, cx) = stage(ThemeId::NeutralLight, Mode::Off, cx);
    let rail = rail_of(&root, cx);
    let key = key_of(&rail, cx, |k| matches!(k, RowKind::Worktree { .. }));
    let open = row(cx, &key);
    near("open", open.size.height, 33.0);
    near("margin", open.origin.x - bounds(cx, "rail").origin.x, 8.0);
    cx.simulate_click(open.center(), Modifiers::none());
    cx.run_until_parked();
    near("folded", row(cx, &key).size.height, 54.0);
    assert!(cx.debug_bounds("rail-tree.card.meta").is_some());
}

#[gpui::test]
fn the_nav_rows_the_group_label_and_the_foot_match(cx: &mut TestAppContext) {
    let (_root, cx) = stage(ThemeId::NeutralDark, Mode::Off, cx);
    for id in ["rail-search"] {
        near(id, bounds(cx, id).size.height, 32.0);
        near(id, bounds(cx, id).origin.x - bounds(cx, "rail").origin.x, 8.0);
    }
    near("group", bounds(cx, "rail-tree.group").size.height, 32.0);
    near("foot", bounds(cx, "rail-tree.foot").size.height, 45.0);
    near("foot end", bounds(cx, "rail-tree.foot").bottom() - bounds(cx, "rail").bottom(), 0.0);
}

#[gpui::test]
fn the_open_session_paints_its_whole_card(cx: &mut TestAppContext) {
    let (root, cx) = stage(ThemeId::NeutralDark, Mode::Off, cx);
    let rail = rail_of(&root, cx);
    assert!(cx.debug_bounds("rail-tree.card.active").is_none());
    rail.update(cx, |r, cx| r.select(Some("t-rail".into()), cx));
    cx.run_until_parked();
    let (card, session) = (bounds(cx, "rail-tree.card.active"), row(cx, "s:t-rail"));
    let head = key_of(&rail, cx, |k| matches!(k, RowKind::Worktree { .. }));
    near("top", card.origin.y - row(cx, &head).origin.y, 0.0);
    assert!(card.contains(&session.center()) && session.right() < card.right() && session.origin.x > card.origin.x);
}

#[gpui::test]
fn only_rows_on_screen_are_drawn_and_end_scrolls_to_the_last(cx: &mut TestAppContext) {
    let (root, cx) = rail_orca4_support::loaded(60, 3, Mode::Off, cx);
    let rail = rail_of(&root, cx);
    let keys: Vec<String> = rail.read_with(cx, |r, _| r.rows().iter().map(|x| x.key.clone()).collect());
    let seen = |cx: &mut gpui::VisualTestContext| keys.iter().filter(|k| cx.debug_bounds(Box::leak(format!("rail.row.{k}").into_boxed_str())).is_some()).count();
    let n = seen(cx);
    assert!(n > 8 && n < 40, "{n} of {} rows drawn", keys.len());
    cx.dispatch_action(orrery_win::app::keymap::FocusRail);
    cx.simulate_keystrokes("end");
    cx.run_until_parked();
    let last = rail.read_with(cx, |r, _| r.selected().map(str::to_owned)).expect("selected");
    let (list, at) = (bounds(cx, "rail-tree.list"), row(cx, &format!("s:{last}")));
    assert!(at.origin.y >= list.origin.y && at.bottom() <= list.bottom() + px(0.5), "{at:?} {list:?}");
    cx.simulate_keystrokes("home");
    cx.run_until_parked();
    let first = rail.read_with(cx, |r, _| r.selected().map(str::to_owned)).expect("selected");
    let at = row(cx, &format!("s:{first}"));
    assert!(at.origin.y >= list.origin.y && at.bottom() <= list.bottom(), "{at:?} {list:?}");
    assert!(seen(cx) < 40);
}

#[gpui::test]
fn the_wheel_moves_the_tree_and_shows_new_rows(cx: &mut TestAppContext) {
    let (root, cx) = rail_orca4_support::loaded(60, 3, Mode::Off, cx);
    let rail = rail_of(&root, cx);
    let list = bounds(cx, "rail-tree.list");
    let thumb = bounds(cx, "rail-tree.thumb");
    cx.simulate_event(gpui::ScrollEvent { position: list.center(), delta: gpui::ScrollDelta::Pixels(gpui::point(px(0.0), px(-1000.0))), ..Default::default() });
    cx.run_until_parked();
    assert!(bounds(cx, "rail-tree.thumb").origin.y > thumb.origin.y);
    let keys: Vec<String> = rail.read_with(cx, |r, _| r.rows().iter().map(|x| x.key.clone()).collect());
    let shown: Vec<_> = keys.iter().filter_map(|k| cx.debug_bounds(Box::leak(format!("rail.row.{k}").into_boxed_str()))).collect();
    assert!(shown.first().is_some_and(|b| b.origin.y <= list.origin.y + px(8.0)), "{shown:?}");
    assert!(shown.last().is_some_and(|b| b.bottom() >= list.bottom() - px(8.0)));
}

#[gpui::test]
fn the_icon_mode_keeps_one_square_per_session(cx: &mut TestAppContext) {
    let (root, cx) = stage(ThemeId::NeutralDark, Mode::Off, cx);
    let rail = rail_of(&root, cx);
    rail.update(cx, |r, cx| r.set_mode(RailMode::Icons, cx));
    cx.run_until_parked();
    near("width", bounds(cx, "rail").size.width, 48.0);
    let key = key_of(&rail, cx, |k| is_session(k, "t-rail"));
    near("row", row(cx, &key).size.height, 28.0);
}

#[gpui::test]
fn every_shown_label_stays_inside_the_tree(cx: &mut TestAppContext) {
    for mode in [RailMode::Full, RailMode::Compact] {
        let (root, cx) = stage(ThemeId::NeutralDark, Mode::Off, cx);
        let rail = rail_of(&root, cx);
        rail.update(cx, |r, cx| r.set_mode(mode, cx));
        cx.run_until_parked();
        let right = bounds(cx, "rail").right();
        let keys: Vec<String> = rail.read_with(cx, |r, _| r.rows().iter().map(|x| x.key.clone()).collect());
        for k in keys {
            if let Some(b) = cx.debug_bounds(Box::leak(format!("rail.row.{k}").into_boxed_str())) {
                assert!(b.right() <= right, "{k} {b:?}");
            }
        }
    }
}

#[gpui::test]
fn a_long_name_is_cut_in_the_row_and_whole_in_the_tooltip(cx: &mut TestAppContext) {
    use orrery_win::vm::dto::{Event, Terminal};
    use orrery_win::vm::source::SourceMsg;
    let (root, cx) = stage(ThemeId::NeutralDark, Mode::Off, cx);
    let vm = root.read_with(cx, |r, _| r.vm().clone());
    let title = "một tên session rất dài để chắc chắn không vừa trong hàng của cây bên trái".to_owned();
    vm.update(cx, |m, cx| {
        let mut snap = m.state.to_snapshot();
        snap.terminals.push(Terminal { id: "t-long".into(), title, cwd: Some("/a/long".into()), status: "idle".into(), ..Default::default() });
        m.apply_batch(vec![SourceMsg::Events(vec![Event::Snapshot(Box::new(snap))])], cx);
    });
    cx.run_until_parked();
    let (line, rail) = (row(cx, "s:t-long"), bounds(cx, "rail"));
    near("height", line.size.height, 24.0);
    assert!(line.right() < rail.right());
    cx.simulate_mouse_move(line.center(), None, Modifiers::none());
    cx.executor().advance_clock(std::time::Duration::from_millis(590));
    cx.run_until_parked();
    assert!(cx.debug_bounds("kit.tooltip").is_none());
    cx.executor().advance_clock(std::time::Duration::from_millis(20));
    cx.run_until_parked();
    assert!(bounds(cx, "kit.tooltip").size.width > line.size.width);
}

#[gpui::test]
fn the_tree_leaves_inbox_orbit_and_settings_to_the_app_rail(cx: &mut TestAppContext) {
    for mode in [RailMode::Full, RailMode::Compact, RailMode::Icons] {
        let (root, cx) = stage(ThemeId::NeutralDark, Mode::Off, cx);
        let rail = rail_of(&root, cx);
        rail.update(cx, |r, cx| r.set_mode(mode, cx));
        cx.run_until_parked();
        for id in ["rail-inbox", "rail-orbit", "rail-settings"] {
            assert!(cx.debug_bounds(id).is_none(), "{id} is still in the tree in {mode:?}");
        }
        for id in ["app-rail.inbox", "app-rail.orbit", "app-rail.settings"] {
            assert!(cx.debug_bounds(id).is_some(), "{id} is missing in {mode:?}");
        }
    }
}

#[gpui::test]
fn the_tree_filter_sits_right_under_the_search_row(cx: &mut TestAppContext) {
    let (_root, cx) = stage(ThemeId::NeutralDark, Mode::Off, cx);
    let (search, group) = (bounds(cx, "rail-search"), bounds(cx, "rail-tree.group"));
    assert!(group.origin.y > search.bottom(), "{search:?} {group:?}");
    assert!(f32::from(group.origin.y - search.bottom()) < 120.0, "{search:?} {group:?}");
}
