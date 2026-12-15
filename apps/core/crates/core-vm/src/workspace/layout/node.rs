use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::workspace::num::{write_f64, write_opt_f64};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SplitDir {
    Row,
    Col,
}

impl SplitDir {
    pub fn other(self) -> SplitDir {
        match self {
            SplitDir::Row => SplitDir::Col,
            SplitDir::Col => SplitDir::Row,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Edge {
    Left,
    Right,
    Top,
    Bottom,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum FocusDir {
    Left,
    Right,
    Up,
    Down,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct GroupMeta {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none", serialize_with = "write_opt_f64")]
    pub tone: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub folded: Option<bool>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GroupNode {
    #[serde(flatten)]
    pub meta: GroupMeta,
    pub group: String,
    pub node: Box<LayoutNode>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SplitNode {
    pub dir: SplitDir,
    #[serde(serialize_with = "write_f64")]
    pub ratio: f64,
    pub a: Box<LayoutNode>,
    pub b: Box<LayoutNode>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum LayoutNode {
    Pane { pane: String },
    Group(GroupNode),
    Split(SplitNode),
}

pub const MIN_RATIO: f64 = 0.15;
pub const MAX_RATIO: f64 = 0.85;
pub const GROUP_TONES: f64 = 8.0;
pub const GROUP_NAME_MAX: usize = 40;

pub fn leaf(key: &str) -> LayoutNode {
    LayoutNode::Pane { pane: key.to_string() }
}

pub fn split(dir: SplitDir, ratio: f64, a: LayoutNode, b: LayoutNode) -> LayoutNode {
    LayoutNode::Split(SplitNode { dir, ratio, a: Box::new(a), b: Box::new(b) })
}

pub fn group(meta: GroupMeta, project: &str, node: LayoutNode) -> LayoutNode {
    LayoutNode::Group(GroupNode { meta, group: project.to_string(), node: Box::new(node) })
}

pub fn clamp_ratio(r: f64) -> f64 {
    let r = if r.is_finite() { r } else { 0.5 };
    MAX_RATIO.min(MIN_RATIO.max(r))
}

impl LayoutNode {
    pub fn is_leaf(&self) -> bool {
        matches!(self, LayoutNode::Pane { .. })
    }

    pub fn is_group(&self) -> bool {
        matches!(self, LayoutNode::Group(_))
    }

    pub fn is_split(&self) -> bool {
        matches!(self, LayoutNode::Split(_))
    }
}

pub fn leaves(n: &LayoutNode) -> Vec<String> {
    let mut out = Vec::new();
    push_leaves(n, &mut out);
    out
}

fn push_leaves(n: &LayoutNode, out: &mut Vec<String>) {
    match n {
        LayoutNode::Pane { pane } => out.push(pane.clone()),
        LayoutNode::Group(g) => push_leaves(&g.node, out),
        LayoutNode::Split(s) => {
            push_leaves(&s.a, out);
            push_leaves(&s.b, out);
        }
    }
}

pub fn split_leaf(n: &LayoutNode, target: &str, added: &str, dir: SplitDir) -> LayoutNode {
    match n {
        LayoutNode::Pane { pane } if pane == target => split(dir, 0.5, n.clone(), leaf(added)),
        LayoutNode::Pane { .. } => n.clone(),
        LayoutNode::Group(g) => LayoutNode::Group(GroupNode { node: Box::new(split_leaf(&g.node, target, added, dir)), ..g.clone() }),
        LayoutNode::Split(s) => LayoutNode::Split(SplitNode { a: Box::new(split_leaf(&s.a, target, added, dir)), b: Box::new(split_leaf(&s.b, target, added, dir)), ..s.clone() }),
    }
}

pub fn remove_leaf(n: &LayoutNode, target: &str) -> Option<LayoutNode> {
    match n {
        LayoutNode::Pane { pane } => (pane != target).then(|| n.clone()),
        LayoutNode::Group(g) => remove_leaf(&g.node, target).map(|inner| LayoutNode::Group(GroupNode { node: Box::new(inner), ..g.clone() })),
        LayoutNode::Split(s) => match (remove_leaf(&s.a, target), remove_leaf(&s.b, target)) {
            (None, b) => b,
            (a, None) => a,
            (Some(a), Some(b)) => Some(LayoutNode::Split(SplitNode { a: Box::new(a), b: Box::new(b), ..s.clone() })),
        },
    }
}

pub(crate) fn beside(near: LayoutNode, sub: LayoutNode, edge: Edge) -> LayoutNode {
    let first = matches!(edge, Edge::Left | Edge::Top);
    let dir = if matches!(edge, Edge::Left | Edge::Right) { SplitDir::Row } else { SplitDir::Col };
    if first {
        split(dir, 0.5, sub, near)
    } else {
        split(dir, 0.5, near, sub)
    }
}

pub fn dock_tree(n: &LayoutNode, target: &str, sub: &LayoutNode, edge: Edge) -> LayoutNode {
    match n {
        LayoutNode::Pane { pane } if pane == target => beside(n.clone(), sub.clone(), edge),
        LayoutNode::Pane { .. } => n.clone(),
        LayoutNode::Group(g) => LayoutNode::Group(GroupNode { node: Box::new(dock_tree(&g.node, target, sub, edge)), ..g.clone() }),
        LayoutNode::Split(s) => LayoutNode::Split(SplitNode { a: Box::new(dock_tree(&s.a, target, sub, edge)), b: Box::new(dock_tree(&s.b, target, sub, edge)), ..s.clone() }),
    }
}

pub fn move_pane(n: &LayoutNode, src: &str, target: &str, edge: Edge) -> LayoutNode {
    let keys = leaves(n);
    if src == target || !keys.iter().any(|k| k == src) || !keys.iter().any(|k| k == target) {
        return n.clone();
    }
    match remove_leaf(n, src) {
        Some(rest) => dock_tree(&rest, target, &leaf(src), edge),
        None => n.clone(),
    }
}

pub fn swap_panes(n: &LayoutNode, a: &str, b: &str) -> LayoutNode {
    let keys = leaves(n);
    if a == b || !keys.iter().any(|k| k == a) || !keys.iter().any(|k| k == b) {
        return n.clone();
    }
    map_leaves(n, &|k| if k == a { b.to_string() } else if k == b { a.to_string() } else { k.to_string() })
}

pub fn set_ratio(n: &LayoutNode, path: &str, ratio: f64) -> LayoutNode {
    match n {
        LayoutNode::Pane { .. } => n.clone(),
        LayoutNode::Group(g) => LayoutNode::Group(GroupNode { node: Box::new(set_ratio(&g.node, path, ratio)), ..g.clone() }),
        LayoutNode::Split(s) => {
            let mut out = s.clone();
            match path.chars().next() {
                None => out.ratio = clamp_ratio(ratio),
                Some('a') => out.a = Box::new(set_ratio(&s.a, &path[1..], ratio)),
                Some(c) => out.b = Box::new(set_ratio(&s.b, &path[c.len_utf8()..], ratio)),
            }
            LayoutNode::Split(out)
        }
    }
}

pub fn map_leaves(n: &LayoutNode, f: &dyn Fn(&str) -> String) -> LayoutNode {
    match n {
        LayoutNode::Pane { pane } => leaf(&f(pane)),
        LayoutNode::Group(g) => group(meta_of(&g.meta), &g.group, map_leaves(&g.node, f)),
        LayoutNode::Split(s) => split(s.dir, s.ratio, map_leaves(&s.a, f), map_leaves(&s.b, f)),
    }
}

fn clean_name(name: &str) -> String {
    let flat: String = name.chars().map(|c| if (c as u32) < 0x20 || c as u32 == 0x7f { ' ' } else { c }).collect();
    crate::js::cut_utf16(crate::js::js_trim(&flat), GROUP_NAME_MAX).to_string()
}

pub fn meta_of(g: &GroupMeta) -> GroupMeta {
    let name = g.name.as_deref().map(clean_name).filter(|n| !n.is_empty());
    let tone = g.tone.filter(|t| t.fract() == 0.0 && *t >= 0.0 && *t < GROUP_TONES);
    GroupMeta { name, tone, folded: (g.folded == Some(true)).then_some(true) }
}

pub fn clean_groups(n: &LayoutNode) -> LayoutNode {
    match n {
        LayoutNode::Pane { .. } => n.clone(),
        LayoutNode::Group(g) => group(meta_of(&g.meta), &g.group, clean_groups(&g.node)),
        LayoutNode::Split(s) => split(s.dir, clamp_ratio(s.ratio), clean_groups(&s.a), clean_groups(&s.b)),
    }
}

pub fn is_layout(v: &Value) -> bool {
    is_layout_at(v, 0)
}

fn is_layout_at(v: &Value, depth: usize) -> bool {
    let Some(n) = v.as_object() else { return false };
    if depth > 16 {
        return false;
    }
    if n.get("pane").is_some_and(Value::is_string) {
        return true;
    }
    if n.get("group").is_some_and(Value::is_string) {
        return n.get("node").is_some_and(|x| is_layout_at(x, depth + 1));
    }
    let dir = n.get("dir").and_then(Value::as_str);
    matches!(dir, Some("row" | "col"))
        && n.get("ratio").is_some_and(Value::is_number)
        && n.get("a").is_some_and(|x| is_layout_at(x, depth + 1))
        && n.get("b").is_some_and(|x| is_layout_at(x, depth + 1))
}

pub fn parse_layout(v: &Value) -> Option<LayoutNode> {
    if !is_layout(v) {
        return None;
    }
    serde_json::from_value(v.clone()).ok()
}
