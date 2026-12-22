use super::rail_orca4_support;

use core_vm::motion::Mode;
use gpui::{Entity, VisualTestContext};
use orrery_win::app::root::{Page, Root};
use orrery_win::ui::theme::ThemeId;
use rail_orca4_support::{bounds, near, stage};

fn open(root: &Entity<Root>, ids: &[&str], split: Option<&str>, cx: &mut VisualTestContext) {
    cx.update(|window, cx| {
        root.update(cx, |r, cx| {
            r.show_page(Page::Workspace, window, cx);
            let ws = r.workspace().clone();
            ws.update(cx, |w, cx| {
                for id in ids {
                    w.open_session(id, window, cx);
                }
                if let Some(id) = split {
                    w.open_session_split(id, window, cx);
                }
            });
        })
    });
    cx.run_until_parked();
}

fn has(cx: &mut VisualTestContext, selector: &str) -> bool {
    let name: &'static str = Box::leak(selector.to_owned().into_boxed_str());
    cx.debug_bounds(name).is_some()
}

#[gpui::test]
fn strip_tabs_and_header_use_the_orca_sizes(cx: &mut gpui::TestAppContext) {
    let (root, cx) = stage(ThemeId::NeutralDark, Mode::Off, cx);
    open(&root, &["t-rail", "t-log"], Some("t-review"), cx);
    let strip = bounds(cx, "ws.strip.0");
    near("strip", strip.size.height, 36.0);
    let (a, b) = (bounds(cx, "ws.tab.0.0"), bounds(cx, "ws.tab.0.1"));
    for (n, t) in [("tab a", a), ("tab b", b)] {
        near(n, t.size.height, 26.0);
        assert!(f32::from(t.size.width) >= 87.5 && f32::from(t.size.width) <= 220.5, "{n} width {:?}", t.size.width);
        near(n, t.top() - strip.top(), 5.0);
    }
    near("strip pad", a.left() - strip.left(), 6.0);
    near("tab gap", b.left() - a.right(), 6.0);
    let head = bounds(cx, "ws.head.0");
    near("header", head.size.height, 24.0);
    near("header under strip", head.top() - strip.bottom(), 0.0);
    let close = bounds(cx, "ws.tab.0.1.close");
    near("close w", close.size.width, 16.0);
    near("close h", close.size.height, 16.0);
    let add = bounds(cx, "ws.add.0");
    near("add w", add.size.width, 26.0);
    near("add h", add.size.height, 26.0);
}

#[gpui::test]
fn the_agent_bar_lives_inside_the_one_header(cx: &mut gpui::TestAppContext) {
    let (root, cx) = stage(ThemeId::NeutralLight, Mode::Off, cx);
    open(&root, &["t-rail"], None, cx);
    let head = bounds(cx, "ws.head.0");
    near("header", head.size.height, 24.0);
    let tools = bounds(cx, "ws.head.0.agent");
    assert!(tools.top() >= head.top() && tools.bottom() <= head.bottom(), "{tools:?} not in {head:?}");
    let body = bounds(cx, "ws.body.0");
    near("body starts under header", body.top() - head.bottom(), 0.0);
}

#[gpui::test]
fn groups_split_by_a_one_pixel_seam_without_outer_padding(cx: &mut gpui::TestAppContext) {
    let (root, cx) = stage(ThemeId::NeutralDark, Mode::Off, cx);
    open(&root, &["t-rail"], Some("t-review"), cx);
    let seam = bounds(cx, "ws.seam.0");
    near("seam", seam.size.width, 1.0);
    let (ws, shell) = (bounds(cx, "workspace"), bounds(cx, "ws-shell"));
    near("no pad left", shell.left() - ws.left(), 0.0);
    near("no pad top", shell.top() - ws.top(), 0.0);
    near("no pad right", ws.right() - shell.right(), 0.0);
    let (left, right) = (bounds(cx, "ws.strip.0"), bounds(cx, "ws.strip.1"));
    near("left group ends at seam", seam.left() - left.right(), 0.0);
    near("right group starts after seam", right.left() - seam.right(), 0.0);
    assert!(has(cx, "ws.head.1"));
}

#[gpui::test]
fn chat_column_is_736_at_most(cx: &mut gpui::TestAppContext) {
    let (root, cx) = stage(ThemeId::NeutralDark, Mode::Off, cx);
    open(&root, &["t-rail"], None, cx);
    cx.update(|window, cx| {
        root.update(cx, |r, cx| {
            let ws = r.workspace().clone();
            ws.update(cx, |w, cx| w.toggle_view(window, cx));
        })
    });
    cx.run_until_parked();
    let col = bounds(cx, "chat-column");
    assert!(f32::from(col.size.width) <= 736.5, "{:?}", col.size.width);
    let field = bounds(cx, "chat-composer");
    assert!(f32::from(field.size.width) <= 736.5, "{:?}", field.size.width);
    let user = bounds(cx, "chat-user");
    assert!(f32::from(user.size.width) <= f32::from(col.size.width) * 0.8 + 0.5);
}
