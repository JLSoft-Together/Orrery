use super::model::{DOT_R, PALETTE, ROW_H, STROKE, color_slot, graph_width, lane_x, segments};
use crate::ui::theme::{Theme, hsla_of};
use core_vm::graph::GraphRow;
use gpui::{Bounds, Hsla, PathBuilder, Window, canvas, fill, point, px, size, prelude::*};

pub fn palette(th: &Theme) -> [Hsla; PALETTE] {
    let t = th.tokens.as_ref();
    [t.model_1, t.model_2, t.model_3, t.model_4, t.model_5, t.model_6, t.model_7, t.model_8].map(hsla_of)
}

pub fn graph_cell(row: GraphRow, lanes: usize, colors: [Hsla; PALETTE], head: bool, inner: Hsla) -> impl IntoElement {
    canvas(
        |_, _, _| (),
        move |b, _, window, _| {
            for s in segments(&row, ROW_H) {
                let mut p = PathBuilder::stroke(px(STROKE));
                let pts = s.points();
                if let Some(first) = pts.first() {
                    p.move_to(point(b.origin.x + px(first.0), b.origin.y + px(first.1)));
                    for q in &pts[1..] {
                        p.line_to(point(b.origin.x + px(q.0), b.origin.y + px(q.1)));
                    }
                }
                if let Ok(path) = p.build() {
                    window.paint_path(path, colors[s.slot]);
                }
            }
            let ring = colors[color_slot(row.color)];
            let (cx, cy) = (b.origin.x + px(lane_x(row.lane)), b.origin.y + px(ROW_H / 2.0));
            let dot = |r: f32, c: Hsla, window: &mut Window| {
                let rect = Bounds { origin: point(cx - px(r), cy - px(r)), size: size(px(r * 2.0), px(r * 2.0)) };
                window.paint_quad(fill(rect, c).corner_radii(px(r)));
            };
            dot(DOT_R, ring, window);
            if head {
                dot(DOT_R - STROKE, inner, window);
            }
        },
    )
    .w(px(graph_width(lanes)))
    .h(px(ROW_H))
    .flex_none()
}
