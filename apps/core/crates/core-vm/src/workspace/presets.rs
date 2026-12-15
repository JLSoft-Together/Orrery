use serde::{Deserialize, Serialize};

use super::layout::{boxes, clamp_ratio, has_groups, leaf, leaves, split, GroupNode, LayoutNode, Size, SplitDir, MIN_PANE};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum LayoutPreset {
    #[serde(rename = "one")]
    One,
    #[serde(rename = "cols2")]
    Cols2,
    #[serde(rename = "cols3")]
    Cols3,
    #[serde(rename = "grid2")]
    Grid2,
    #[serde(rename = "mainCol")]
    MainCol,
    #[serde(rename = "topTwo")]
    TopTwo,
}

pub const LAYOUT_PRESETS: [LayoutPreset; 6] = [LayoutPreset::One, LayoutPreset::Cols2, LayoutPreset::Cols3, LayoutPreset::Grid2, LayoutPreset::MainCol, LayoutPreset::TopTwo];
pub const MAIN_RATIO: f64 = 0.6;

pub fn line_of(items: &[LayoutNode], dir: SplitDir) -> Option<LayoutNode> {
    match items.len() {
        0 => None,
        1 => Some(items[0].clone()),
        n => {
            let cut = n / 2;
            let a = line_of(&items[..cut], dir)?;
            let b = line_of(&items[cut..], dir)?;
            Some(split(dir, clamp_ratio(cut as f64 / n as f64), a, b))
        }
    }
}

pub fn chunk<T: Clone>(list: &[T], parts: usize) -> Vec<Vec<T>> {
    let n = parts.min(list.len()).max(1);
    let mut out = Vec::with_capacity(n);
    let mut at = 0;
    for i in 0..n {
        let size = (list.len() - at).div_ceil(n - i);
        out.push(list[at..(at + size).min(list.len())].to_vec());
        at += size;
    }
    out
}

fn leafs(keys: &[String]) -> Vec<LayoutNode> {
    keys.iter().map(|k| leaf(k)).collect()
}

fn columns(keys: &[String], n: usize) -> Option<LayoutNode> {
    let cols: Vec<LayoutNode> = chunk(keys, n).iter().filter_map(|c| line_of(&leafs(c), SplitDir::Col)).collect();
    line_of(&cols, SplitDir::Row)
}

fn rows_of(keys: &[String], per_row: usize) -> Option<LayoutNode> {
    let rows: Vec<LayoutNode> = keys.chunks(per_row).filter_map(|r| line_of(&leafs(r), SplitDir::Row)).collect();
    line_of(&rows, SplitDir::Col)
}

pub fn order_keys(keys: &[String], focus: Option<&str>) -> Vec<String> {
    match focus.filter(|f| !f.is_empty() && keys.iter().any(|k| k == f)) {
        Some(f) => std::iter::once(f.to_string()).chain(keys.iter().filter(|k| *k != f).cloned()).collect(),
        None => keys.to_vec(),
    }
}

pub fn preset_layout(preset: LayoutPreset, keys: &[String], focus: Option<&str>) -> Option<LayoutNode> {
    let mut list: Vec<String> = Vec::new();
    for k in keys {
        if !list.contains(k) {
            list.push(k.clone());
        }
    }
    match list.len() {
        0 => return None,
        1 => return Some(leaf(&list[0])),
        _ => {}
    }
    match preset {
        LayoutPreset::One => None,
        LayoutPreset::Cols2 => columns(&list, 2),
        LayoutPreset::Cols3 => columns(&list, 3),
        LayoutPreset::Grid2 => rows_of(&list, 2),
        LayoutPreset::MainCol => {
            let ordered = order_keys(&list, focus);
            let rest = line_of(&leafs(&ordered[1..]), SplitDir::Col)?;
            Some(split(SplitDir::Row, MAIN_RATIO, leaf(&ordered[0]), rest))
        }
        LayoutPreset::TopTwo => {
            let ordered = order_keys(&list, focus);
            let rest = line_of(&leafs(&ordered[1..]), SplitDir::Row)?;
            Some(split(SplitDir::Col, 0.5, leaf(&ordered[0]), rest))
        }
    }
}

fn weight(n: &LayoutNode, dir: SplitDir) -> f64 {
    match n {
        LayoutNode::Split(s) if s.dir == dir => weight(&s.a, dir) + weight(&s.b, dir),
        _ => 1.0,
    }
}

pub fn even_layout(n: &LayoutNode) -> LayoutNode {
    match n {
        LayoutNode::Pane { .. } => n.clone(),
        LayoutNode::Group(g) => LayoutNode::Group(GroupNode { node: Box::new(even_layout(&g.node)), ..g.clone() }),
        LayoutNode::Split(s) => {
            let wa = weight(&s.a, s.dir);
            let wb = weight(&s.b, s.dir);
            split(s.dir, clamp_ratio(wa / (wa + wb)), even_layout(&s.a), even_layout(&s.b))
        }
    }
}

pub fn preset_allowed(root: &LayoutNode) -> bool {
    !has_groups(root) && leaves(root).len() > 1
}

pub fn layout_fits(root: &LayoutNode, size: Size, min: Option<Size>, gap: Option<f64>) -> bool {
    let min = min.unwrap_or(MIN_PANE);
    let gap = gap.unwrap_or(8.0);
    if size.w == 0.0 || size.h == 0.0 || size.w.is_nan() || size.h.is_nan() {
        return true;
    }
    boxes(root).iter().all(|(_, b)| !(b.w * size.w - gap < min.w || b.h * size.h - gap < min.h))
}

pub fn same_layout(a: &LayoutNode, b: &LayoutNode) -> bool {
    a == b
}
