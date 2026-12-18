use crate::ui::theme::Theme;
use core_vm::graph::{GraphRow, MAX_LANES};
use gpui::{Bounds, Hsla, PathBuilder, Pixels, Window, canvas, fill, point, prelude::*, px, size};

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
pub const BOUNDARY_R: f32 = 6.5;
pub const BOUNDARY_GAP_R: f32 = 4.5;
pub const BOUNDARY_RING_W: f32 = 0.5;
pub const BOUNDARY_DASH: [f32; 2] = [4.0, 2.0];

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
pub enum Node {
    Plain,
    Head,
    Merge,
    Incoming,
    Outgoing,
}

pub fn node_kind(head: bool, merge: bool, incoming: bool, outgoing: bool) -> Node {
    if head {
        Node::Head
    } else if incoming {
        Node::Incoming
    } else if outgoing {
        Node::Outgoing
    } else if merge {
        Node::Merge
    } else {
        Node::Plain
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Cmd {
    Move(f32, f32),
    Line(f32, f32),
    Arc { r: f32, sweep: bool, x: f32, y: f32 },
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Seg {
    pub x0: f32,
    pub y0: f32,
    pub x1: f32,
    pub y1: f32,
    pub slot: usize,
    pub top: bool,
}

impl Seg {
    pub fn straight(&self) -> bool {
        (self.x0 - self.x1).abs() < f32::EPSILON
    }

    pub fn radius(&self) -> f32 {
        (self.x1 - self.x0).abs().min(LANE_W).min((self.y1 - self.y0).abs())
    }

    pub fn path(&self) -> Vec<Cmd> {
        let mut out = vec![Cmd::Move(self.x0, self.y0)];
        if self.straight() {
            out.push(Cmd::Line(self.x1, self.y1));
            return out;
        }
        let (r, dir) = (self.radius(), (self.x1 - self.x0).signum());
        let line = |out: &mut Vec<Cmd>, x: f32, y: f32| {
            if let Some(Cmd::Move(lx, ly) | Cmd::Line(lx, ly) | Cmd::Arc { x: lx, y: ly, .. }) = out.last().copied()
                && (lx - x).abs() < 1e-3
                && (ly - y).abs() < 1e-3
            {
                return;
            }
            out.push(Cmd::Line(x, y));
        };
        if self.top {
            line(&mut out, self.x0, self.y1 - r);
            out.push(Cmd::Arc { r, sweep: dir < 0.0, x: self.x0 + dir * r, y: self.y1 });
            line(&mut out, self.x1, self.y1);
        } else {
            line(&mut out, self.x1 - dir * r, self.y0);
            out.push(Cmd::Arc { r, sweep: dir > 0.0, x: self.x1, y: self.y0 + r });
            line(&mut out, self.x1, self.y1);
        }
        out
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
        out.push(Seg { x0, y0, x1, y1, slot, top });
    }
    out
}

pub fn palette(th: &Theme) -> [Hsla; PALETTE] {
    let e = &th.extra;
    [e.graph_1, e.graph_2, e.graph_3, e.graph_4, e.graph_5]
}

fn paint_cmds(cmds: &[Cmd], origin: gpui::Point<Pixels>, color: Hsla, window: &mut Window) {
    let mut p = PathBuilder::stroke(px(STROKE));
    for c in cmds {
        match *c {
            Cmd::Move(x, y) => p.move_to(point(origin.x + px(x), origin.y + px(y))),
            Cmd::Line(x, y) => p.line_to(point(origin.x + px(x), origin.y + px(y))),
            Cmd::Arc { r, sweep, x, y } => p.arc_to(point(px(r), px(r)), px(0.0), false, sweep, point(origin.x + px(x), origin.y + px(y))),
        }
    }
    if let Ok(path) = p.build() {
        window.paint_path(path, color);
    }
}

fn dashed_ring(cx: Pixels, cy: Pixels, r: f32, color: Hsla, window: &mut Window) {
    let mut p = PathBuilder::stroke(px(BOUNDARY_RING_W)).dash_array(&[px(BOUNDARY_DASH[0]), px(BOUNDARY_DASH[1])]);
    p.move_to(point(cx - px(r), cy));
    p.arc_to(point(px(r), px(r)), px(0.0), false, true, point(cx + px(r), cy));
    p.arc_to(point(px(r), px(r)), px(0.0), false, true, point(cx - px(r), cy));
    if let Ok(path) = p.build() {
        window.paint_path(path, color);
    }
}

pub fn graph_cell(row: GraphRow, lanes: usize, colors: [Hsla; PALETTE], node: Node, inner: Hsla) -> impl IntoElement {
    canvas(
        |_, _, _| (),
        move |b, _, window, _| {
            for s in segments(&row, ROW_H) {
                paint_cmds(&s.path(), b.origin, colors[s.slot], window);
            }
            let ring = colors[color_slot(row.color)];
            let (cx, cy) = (b.origin.x + px(lane_x(row.lane)), b.origin.y + px(ROW_H / 2.0));
            let dot = |r: f32, c: Hsla, window: &mut Window| {
                let rect = Bounds { origin: point(cx - px(r), cy - px(r)), size: size(px(r * 2.0), px(r * 2.0)) };
                window.paint_quad(fill(rect, c).corner_radii(px(r)));
            };
            match node {
                Node::Head => {
                    dot(HEAD_R, ring, window);
                    dot(HEAD_DOT_R, inner, window);
                }
                Node::Incoming | Node::Outgoing => {
                    dot(BOUNDARY_R, ring, window);
                    dot(BOUNDARY_GAP_R, inner, window);
                    dashed_ring(cx, cy, BOUNDARY_GAP_R, ring, window);
                }
                Node::Merge => {
                    dot(MERGE_R, ring, window);
                    dot(MERGE_HOLE_R, inner, window);
                }
                Node::Plain => dot(DOT_R, ring, window),
            }
        },
    )
    .w(px(graph_width(lanes)))
    .h(px(ROW_H))
    .flex_none()
}
