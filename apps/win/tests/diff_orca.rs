use super::kit_orca_support;

use gpui::{Hsla, IntoElement, Rgba, TestAppContext, div, prelude::*, px};
use kit_orca_support::{bounds, near, stage, wh};
use orrery_win::ui::kit::{self, CodeLine, LineExt, LineTone};
use orrery_win::ui::theme::{Theme, ThemeId, contrast_ratio, mix};

fn rgb(c: Hsla) -> [f32; 3] {
    let c = Rgba::from(c);
    [c.r, c.g, c.b]
}

fn close(a: Hsla, b: Hsla, what: &str) {
    for (x, y) in rgb(a).into_iter().zip(rgb(b)) {
        assert!((x - y).abs() <= 0.012, "{what}: {a:?} vs {b:?}");
    }
}

fn hex(h: u32) -> Hsla {
    Rgba { r: ((h >> 16) & 255) as f32 / 255.0, g: ((h >> 8) & 255) as f32 / 255.0, b: (h & 255) as f32 / 255.0, a: 1.0 }.into()
}

#[test]
fn neutral_diff_levels_are_the_three_orca_tints() {
    for (id, add, del, pcts) in [
        (ThemeId::NeutralLight, 0x587c0c, 0xad0707, [(0.13, 0.26, 0.15), (0.11, 0.22, 0.15)]),
        (ThemeId::NeutralDark, 0x81b88b, 0xc74e39, [(0.16, 0.30, 0.20), (0.18, 0.32, 0.20)]),
    ] {
        let th = Theme::load(id);
        for (tone, color, (row_p, gut_p, word_p)) in [(LineTone::Added, add, pcts[0]), (LineTone::Removed, del, pcts[1])] {
            let fill = kit::diff_fill(tone, false, &th);
            let row = mix(th.surface, hex(color), row_p);
            close(fill.row.expect("row"), row, &format!("{} {tone:?} row", id.as_str()));
            close(fill.gutter.expect("gutter"), mix(th.surface, hex(color), gut_p), &format!("{} {tone:?} gutter", id.as_str()));
            close(kit::diff_word(tone, &th).expect("word"), mix(row, hex(color), word_p), &format!("{} {tone:?} word", id.as_str()));
        }
    }
}

#[test]
fn levels_step_up_and_text_stays_readable_on_every_theme() {
    for id in ThemeId::ALL {
        let th = Theme::load(id);
        let far = |c: Hsla| {
            let (a, b) = (Rgba::from(c), Rgba::from(th.surface));
            (a.r - b.r).abs() + (a.g - b.g).abs() + (a.b - b.b).abs()
        };
        for tone in [LineTone::Added, LineTone::Removed] {
            let fill = kit::diff_fill(tone, false, &th);
            let (row, gutter, word) = (fill.row.expect("row"), fill.gutter.expect("gutter"), kit::diff_word(tone, &th).expect("word"));
            assert!(far(gutter) > far(row), "{} {tone:?} gutter above row", id.as_str());
            assert!(far(word) > far(row), "{} {tone:?} word above row", id.as_str());
            for (what, bg) in [("row", row), ("word", word)] {
                let c = contrast_ratio(th.ink, bg);
                assert!(c >= 4.5, "{} {tone:?} ink on {what}: {c}", id.as_str());
            }
        }
        assert!(kit::diff_fill(LineTone::Plain, false, &th).row.is_none());
    }
}

#[gpui::test]
fn diff_lines_are_19_tall_full_width_and_touch(cx: &mut TestAppContext) {
    let cx = stage(ThemeId::NeutralDark, cx, |_, cx| {
        let one = |id: &'static str, tone, cx: &gpui::App| {
            let g = [Some(1), Some(1)];
            kit::diff_code_line(id, CodeLine::plain(&g, "let x = 1;", tone), LineExt::default(), cx).debug_selector(move || id.into())
        };
        div()
            .w(px(600.0))
            .flex()
            .flex_col()
            .child(one("l-add", LineTone::Added, cx))
            .child(one("l-del", LineTone::Removed, cx))
            .child(one("l-ctx", LineTone::Plain, cx))
            .into_any_element()
    });
    assert_eq!(wh(cx, "l-add"), (600.0, 19.0));
    let rows = ["l-add", "l-del", "l-ctx"].map(|s| bounds(cx, s));
    for (i, r) in rows.iter().enumerate() {
        near("height", r.size.height, 19.0);
        near("width", r.size.width, 600.0);
        if i > 0 {
            near("gap", r.origin.y - (rows[i - 1].origin.y + rows[i - 1].size.height), 0.0);
        }
    }
}

#[test]
fn log_graph_uses_the_orca_lanes_nodes_and_five_colours() {
    use orrery_win::ui::kit::log_graph::{DOT_R, GRAPH_PAD, HEAD_DOT_R, HEAD_R, LANE_W, MERGE_HOLE_R, MERGE_R, PALETTE, ROW_H, STROKE, graph_width, lane_x, palette};
    assert_eq!((ROW_H, LANE_W, DOT_R, STROKE), (24.0, 11.0, 3.5, 1.5));
    assert_eq!((HEAD_R, HEAD_DOT_R, MERGE_R, MERGE_HOLE_R), (6.5, 1.5, 4.5, 2.0));
    assert_eq!((lane_x(0), lane_x(1), GRAPH_PAD, graph_width(1)), (11.0, 22.0, 11.0, 22.0));
    assert_eq!(PALETTE, 5);
    for id in [ThemeId::NeutralLight, ThemeId::NeutralDark] {
        let th = Theme::load(id);
        let p = palette(&th);
        let e = &th.extra;
        assert_eq!(p, [e.graph_1, e.graph_2, e.graph_3, e.graph_4, e.graph_5]);
        for (i, a) in p.iter().enumerate() {
            for b in &p[i + 1..] {
                assert_ne!(a, b, "{}", id.as_str());
            }
        }
    }
}
