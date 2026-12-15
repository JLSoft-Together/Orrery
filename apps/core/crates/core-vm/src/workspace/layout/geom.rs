use serde::{Deserialize, Serialize};

use super::groups::has_groups;
use super::node::{FocusDir, LayoutNode, SplitDir, SplitNode};
use super::node::Edge;

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct LBox {
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
}

pub const UNIT: LBox = LBox { x: 0.0, y: 0.0, w: 1.0, h: 1.0 };

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Size {
    pub w: f64,
    pub h: f64,
}

pub const MIN_PANE: Size = Size { w: 220.0, h: 140.0 };
pub const GROUP_CHROME_HEAD: f64 = 30.0;
pub const GROUP_CHROME_PAD: f64 = 4.0;

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Rect {
    pub left: f64,
    pub top: f64,
    pub right: f64,
    pub bottom: f64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Divider {
    pub path: String,
    pub dir: SplitDir,
    pub ratio: f64,
    #[serde(rename = "box")]
    pub area: LBox,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub group: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct DockSpot {
    pub key: String,
    pub dir: SplitDir,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct DropTarget {
    pub key: String,
    pub edge: Edge,
}

pub fn viewport_fits(w: f64, h: f64) -> bool {
    w >= MIN_PANE.w && h >= MIN_PANE.h
}

fn child_boxes(dir: SplitDir, ratio: f64, b: LBox) -> (LBox, LBox) {
    match dir {
        SplitDir::Row => {
            let w = b.w * ratio;
            (LBox { w, ..b }, LBox { x: b.x + w, w: b.w - w, ..b })
        }
        SplitDir::Col => {
            let h = b.h * ratio;
            (LBox { h, ..b }, LBox { y: b.y + h, h: b.h - h, ..b })
        }
    }
}

fn set_box(out: &mut Vec<(String, LBox)>, key: &str, b: LBox) {
    match out.iter_mut().find(|(k, _)| k == key) {
        Some(slot) => slot.1 = b,
        None => out.push((key.to_string(), b)),
    }
}

pub fn boxes(n: &LayoutNode) -> Vec<(String, LBox)> {
    let mut out = Vec::new();
    boxes_in(n, UNIT, &mut out);
    out
}

fn boxes_in(n: &LayoutNode, b: LBox, out: &mut Vec<(String, LBox)>) {
    match n {
        LayoutNode::Pane { pane } => set_box(out, pane, b),
        LayoutNode::Group(g) => boxes_in(&g.node, b, out),
        LayoutNode::Split(s) => {
            let (ba, bb) = child_boxes(s.dir, s.ratio, b);
            boxes_in(&s.a, ba, out);
            boxes_in(&s.b, bb, out);
        }
    }
}

pub fn group_boxes(n: &LayoutNode) -> Vec<(String, LBox)> {
    let mut out = Vec::new();
    group_boxes_in(n, UNIT, &mut out);
    out
}

fn group_boxes_in(n: &LayoutNode, b: LBox, out: &mut Vec<(String, LBox)>) {
    match n {
        LayoutNode::Group(g) => set_box(out, &g.group, b),
        LayoutNode::Split(s) => {
            let (ba, bb) = child_boxes(s.dir, s.ratio, b);
            group_boxes_in(&s.a, ba, out);
            group_boxes_in(&s.b, bb, out);
        }
        LayoutNode::Pane { .. } => {}
    }
}

pub fn dividers(n: &LayoutNode) -> Vec<Divider> {
    let mut out = Vec::new();
    dividers_in(n, UNIT, String::new(), None, &mut out);
    out
}

fn dividers_in(n: &LayoutNode, b: LBox, path: String, group: Option<&str>, out: &mut Vec<Divider>) {
    match n {
        LayoutNode::Pane { .. } => {}
        LayoutNode::Group(g) => dividers_in(&g.node, b, path, Some(&g.group), out),
        LayoutNode::Split(s) => {
            let (ba, bb) = child_boxes(s.dir, s.ratio, b);
            out.push(Divider { path: path.clone(), dir: s.dir, ratio: s.ratio, area: b, group: group.map(str::to_string) });
            dividers_in(&s.a, ba, format!("{path}a"), group, out);
            dividers_in(&s.b, bb, format!("{path}b"), group, out);
        }
    }
}

const EPS: f64 = 1e-6;

pub fn neighbor(n: &LayoutNode, from: &str, dir: FocusDir) -> Option<String> {
    let all = boxes(n);
    let src = all.iter().find(|(k, _)| k == from)?.1;
    let mut best = None;
    let mut best_dist = f64::INFINITY;
    let horizontal = matches!(dir, FocusDir::Left | FocusDir::Right);
    for (key, b) in &all {
        if key == from {
            continue;
        }
        let overlaps = if horizontal { b.y < src.y + src.h - EPS && b.y + b.h > src.y + EPS } else { b.x < src.x + src.w - EPS && b.x + b.w > src.x + EPS };
        if !overlaps {
            continue;
        }
        let dist = match dir {
            FocusDir::Right => b.x - (src.x + src.w),
            FocusDir::Left => src.x - (b.x + b.w),
            FocusDir::Down => b.y - (src.y + src.h),
            FocusDir::Up => src.y - (b.y + b.h),
        };
        if dist < -EPS {
            continue;
        }
        let center = if horizontal { (b.y + b.h / 2.0 - (src.y + src.h / 2.0)).abs() } else { (b.x + b.w / 2.0 - (src.x + src.w / 2.0)).abs() };
        let score = dist + center * 1e-3;
        if score < best_dist {
            best_dist = score;
            best = Some(key.clone());
        }
    }
    best
}

pub fn dock_spot(n: &LayoutNode, prefer: Option<&str>, size: Size, min: Size) -> Option<DockSpot> {
    let all = boxes(n);
    let area = |b: &LBox| b.w * b.h;
    let mut order: Vec<&(String, LBox)> = Vec::with_capacity(all.len());
    for item in &all {
        let mut at = order.len();
        while at > 0 {
            let prev = order[at - 1];
            let d = area(&item.1) - area(&prev.1);
            let before = if d.abs() > 1e-6 { d > 0.0 } else { Some(item.0.as_str()) == prefer && Some(prev.0.as_str()) != prefer };
            if !before {
                break;
            }
            at -= 1;
        }
        order.insert(at, item);
    }
    for (key, b) in order {
        if size.w == 0.0 || size.h == 0.0 || size.w.is_nan() || size.h.is_nan() {
            return Some(DockSpot { key: key.clone(), dir: SplitDir::Row });
        }
        let w = b.w * size.w;
        let h = b.h * size.h;
        let want = if w >= h * 1.4 { SplitDir::Row } else { SplitDir::Col };
        let fits = |d: SplitDir| if d == SplitDir::Row { w / 2.0 >= min.w } else { h / 2.0 >= min.h };
        if fits(want) {
            return Some(DockSpot { key: key.clone(), dir: want });
        }
        if fits(want.other()) {
            return Some(DockSpot { key: key.clone(), dir: want.other() });
        }
    }
    None
}

pub fn edge_at(r: &Rect, x: f64, y: f64) -> Edge {
    let w = (r.right - r.left).max(1.0);
    let h = (r.bottom - r.top).max(1.0);
    let d = [(Edge::Left, (x - r.left) / w), (Edge::Right, (r.right - x) / w), (Edge::Top, (y - r.top) / h), (Edge::Bottom, (r.bottom - y) / h)];
    let mut best = d[0];
    for cur in &d[1..] {
        if cur.1 < best.1 {
            best = *cur;
        }
    }
    best.0
}

pub fn drop_target_at(rects: &[(String, Rect)], x: f64, y: f64, exclude: Option<&str>) -> Option<DropTarget> {
    for (key, r) in rects {
        if x < r.left || x > r.right || y < r.top || y > r.bottom {
            continue;
        }
        return if Some(key.as_str()) == exclude { None } else { Some(DropTarget { key: key.clone(), edge: edge_at(r, x, y) }) };
    }
    None
}

fn all_folded(n: &LayoutNode) -> bool {
    match n {
        LayoutNode::Group(g) => g.meta.folded == Some(true),
        LayoutNode::Split(s) => all_folded(&s.a) && all_folded(&s.b),
        LayoutNode::Pane { .. } => false,
    }
}

fn fold_count(n: &LayoutNode, dir: SplitDir) -> f64 {
    match n {
        LayoutNode::Split(s) if s.dir == dir => fold_count(&s.a, dir) + fold_count(&s.b, dir),
        _ => 1.0,
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Folded {
    pub root: LayoutNode,
    pub locked: Vec<String>,
}

pub fn fold_layout(n: &LayoutNode, size: Size, strip: Size) -> Folded {
    let mut locked = Vec::new();
    let unsized_ = size.w == 0.0 || size.h == 0.0 || size.w.is_nan() || size.h.is_nan();
    if !has_groups(n) || unsized_ {
        return Folded { root: n.clone(), locked };
    }
    let root = fold_walk(n, LBox { x: 0.0, y: 0.0, w: size.w, h: size.h }, String::new(), strip, &mut locked);
    Folded { root, locked }
}

fn fold_walk(m: &LayoutNode, b: LBox, path: String, strip: Size, locked: &mut Vec<String>) -> LayoutNode {
    let LayoutNode::Split(s) = m else { return m.clone() };
    let fa = all_folded(&s.a);
    let fb = all_folded(&s.b);
    let mut ratio = s.ratio;
    if fa != fb {
        let span = if s.dir == SplitDir::Row { b.w } else { b.h };
        let unit = if s.dir == SplitDir::Row { strip.w } else { strip.h };
        let px = unit * fold_count(if fa { &s.a } else { &s.b }, s.dir);
        let part = 0.9f64.min(0.01f64.max(px / span.max(1.0)));
        ratio = if fa { part } else { 1.0 - part };
        locked.push(path.clone());
    }
    let (ba, bb) = child_boxes(s.dir, ratio, b);
    LayoutNode::Split(SplitNode {
        dir: s.dir,
        ratio,
        a: Box::new(fold_walk(&s.a, ba, format!("{path}a"), strip, locked)),
        b: Box::new(fold_walk(&s.b, bb, format!("{path}b"), strip, locked)),
    })
}
