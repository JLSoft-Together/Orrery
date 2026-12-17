use crate::ui::theme::Theme;
use core_vm::graph::{GraphRow, MAX_LANES};
use gpui::{Bounds, Hsla, PathBuilder, Window, canvas, fill, point, prelude::*, px, size};

pub const ROW_H: f32 = 24.0;
pub const LANE_W: f32 = 11.0;
pub const GRAPH_PAD: f32 = 11.0;
pub const DOT_R: f32 = 3.5;
pub const STROKE: f32 = 1.5;
pub const PALETTE: usize = 5;
pub const HEAD_R: f32 = 6.5;
pub const HEAD_DOT_R: f32 = 1.5;
pub const MERGE_R: f32 = 4.5;
pub const MERGE_HOLE_R: f32 = 2.0;
pub const CURVE_STEPS: usize = 8;

pub fn lane_x(i: usize) -> f32 {
    GRAPH_PAD + i.min(MAX_LANES - 1) as f32 * LANE_W
}

pub fn graph_width(lanes: usize) -> f32 {
    GRAPH_PAD * 2.0 + (lanes.clamp(1, MAX_LANES) - 1) as f32 * LANE_W
}

pub fn color_slot(color: u32) -> usize {
    color as usize % PALETTE
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Seg {
    pub x0: f32,
    pub y0: f32,
    pub x1: f32,
    pub y1: f32,
    pub slot: usize,
}

impl Seg {
    pub fn straight(&self) -> bool {
        (self.x0 - self.x1).abs() < f32::EPSILON
    }

    pub fn points(&self) -> Vec<(f32, f32)> {
        if self.straight() {
            return vec![(self.x0, self.y0), (self.x1, self.y1)];
        }
        let mid = (self.y0 + self.y1) / 2.0;
        (0..=CURVE_STEPS)
            .map(|i| {
                let t = i as f32 / CURVE_STEPS as f32;
                let u = 1.0 - t;
                let (a, b, c, d) = (u * u * u, 3.0 * u * u * t, 3.0 * u * t * t, t * t * t);
                (a * self.x0 + b * self.x0 + c * self.x1 + d * self.x1, a * self.y0 + b * mid + c * mid + d * self.y1)
            })
            .collect()
    }
}

pub fn segments(row: &GraphRow, height: f32) -> Vec<Seg> {
    let mut seen: Vec<(i32, i32, bool, usize)> = Vec::new();
    let mut out = Vec::new();
    for e in &row.edges {
        let top = e.half == core_vm::graph::Half::Top;
        let (y0, y1) = if top { (0.0, height / 2.0) } else { (height / 2.0, height) };
        let (x0, x1, slot) = (lane_x(e.from), lane_x(e.to), color_slot(e.color));
        let key = ((x0 * 10.0) as i32, (x1 * 10.0) as i32, top, slot);
        if seen.contains(&key) {
            continue;
        }
        seen.push(key);
        out.push(Seg { x0, y0, x1, y1, slot });
    }
    out
}

pub fn palette(th: &Theme) -> [Hsla; PALETTE] {
    let e = &th.extra;
    [e.graph_1, e.graph_2, e.graph_3, e.graph_4, e.graph_5]
}

pub fn graph_cell(row: GraphRow, lanes: usize, colors: [Hsla; PALETTE], head: bool, merge: bool, inner: Hsla) -> impl IntoElement {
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
            if head {
                dot(HEAD_R, ring, window);
                dot(HEAD_DOT_R, inner, window);
            } else if merge {
                dot(MERGE_R, ring, window);
                dot(MERGE_HOLE_R, inner, window);
            } else {
                dot(DOT_R, ring, window);
            }
        },
    )
    .w(px(graph_width(lanes)))
    .h(px(ROW_H))
    .flex_none()
}
