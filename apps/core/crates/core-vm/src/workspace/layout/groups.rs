use serde::{Deserialize, Serialize};

use super::geom::neighbor;
use super::node::{beside, dock_tree, group, leaf, leaves, meta_of, Edge, FocusDir, GroupMeta, GroupNode, LayoutNode, SplitNode};

pub type SameProject<'a> = &'a dyn Fn(&str, &str) -> bool;

pub fn strict(a: &str, b: &str) -> bool {
    a == b
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GroupInfo {
    #[serde(flatten)]
    pub meta: GroupMeta,
    pub project: String,
    pub keys: Vec<String>,
}

pub fn has_groups(n: &LayoutNode) -> bool {
    match n {
        LayoutNode::Group(_) => true,
        LayoutNode::Split(s) => has_groups(&s.a) || has_groups(&s.b),
        LayoutNode::Pane { .. } => false,
    }
}

pub fn group_nodes(n: &LayoutNode) -> Vec<&GroupNode> {
    let mut out = Vec::new();
    collect(n, &mut out);
    out
}

fn collect<'a>(n: &'a LayoutNode, out: &mut Vec<&'a GroupNode>) {
    match n {
        LayoutNode::Group(g) => out.push(g),
        LayoutNode::Split(s) => {
            collect(&s.a, out);
            collect(&s.b, out);
        }
        LayoutNode::Pane { .. } => {}
    }
}

pub fn groups_of(n: &LayoutNode) -> Vec<GroupInfo> {
    group_nodes(n).into_iter().map(|g| GroupInfo { meta: meta_of(&g.meta), project: g.group.clone(), keys: leaves(&g.node) }).collect()
}

pub fn group_of(n: &LayoutNode, key: &str) -> Option<String> {
    group_nodes(n).into_iter().find(|g| leaves(&g.node).iter().any(|k| k == key)).map(|g| g.group.clone())
}

fn find_index(n: &LayoutNode, project: &str, eq: SameProject) -> Option<usize> {
    group_nodes(n).iter().position(|g| eq(&g.group, project))
}

pub fn find_group<'a>(n: &'a LayoutNode, project: &str, eq: SameProject) -> Option<&'a GroupNode> {
    group_nodes(n).into_iter().find(|g| eq(&g.group, project))
}

fn swap_at(n: &LayoutNode, target: usize, by: &LayoutNode, seen: &mut usize) -> LayoutNode {
    match n {
        LayoutNode::Group(_) => {
            let me = *seen;
            *seen += 1;
            if me == target {
                by.clone()
            } else {
                n.clone()
            }
        }
        LayoutNode::Split(s) => {
            let a = swap_at(&s.a, target, by, seen);
            let b = swap_at(&s.b, target, by, seen);
            LayoutNode::Split(SplitNode { a: Box::new(a), b: Box::new(b), ..s.clone() })
        }
        LayoutNode::Pane { .. } => n.clone(),
    }
}

fn swap_node(n: &LayoutNode, target: usize, by: &LayoutNode) -> LayoutNode {
    if n.is_group() && target == 0 {
        return by.clone();
    }
    swap_at(n, target, by, &mut 0)
}

fn drop_at(n: &LayoutNode, target: usize, seen: &mut usize) -> Option<LayoutNode> {
    match n {
        LayoutNode::Group(_) => {
            let me = *seen;
            *seen += 1;
            (me != target).then(|| n.clone())
        }
        LayoutNode::Split(s) => {
            let a = drop_at(&s.a, target, seen);
            let b = drop_at(&s.b, target, seen);
            match (a, b) {
                (None, b) => b,
                (a, None) => a,
                (Some(a), Some(b)) => Some(LayoutNode::Split(SplitNode { a: Box::new(a), b: Box::new(b), ..s.clone() })),
            }
        }
        LayoutNode::Pane { .. } => Some(n.clone()),
    }
}

fn drop_node(n: &LayoutNode, target: usize) -> Option<LayoutNode> {
    drop_at(n, target, &mut 0)
}

pub fn ungrouped(n: &LayoutNode) -> LayoutNode {
    match n {
        LayoutNode::Group(g) => ungrouped(&g.node),
        LayoutNode::Split(s) => LayoutNode::Split(SplitNode { a: Box::new(ungrouped(&s.a)), b: Box::new(ungrouped(&s.b)), ..s.clone() }),
        LayoutNode::Pane { .. } => n.clone(),
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Settled {
    pub root: LayoutNode,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub project: Option<String>,
}

pub fn settle_groups(n: &LayoutNode, project_of: &dyn Fn(&str) -> String, eq: SameProject) -> Settled {
    let uniform = |m: &LayoutNode| -> Option<String> {
        let keys = leaves(m);
        let first = project_of(&keys[0]);
        keys.iter().all(|k| eq(&project_of(k), &first)).then_some(first)
    };
    if !has_groups(n) {
        if let Some(one) = uniform(n) {
            return Settled { root: n.clone(), project: Some(one) };
        }
    }
    fn wrap(m: &LayoutNode, uniform: &dyn Fn(&LayoutNode) -> Option<String>) -> LayoutNode {
        if let LayoutNode::Group(g) = m {
            return group(meta_of(&g.meta), &g.group, ungrouped(&g.node));
        }
        if !has_groups(m) {
            if let Some(one) = uniform(m) {
                return group(GroupMeta::default(), &one, m.clone());
            }
        }
        match m {
            LayoutNode::Split(s) => LayoutNode::Split(SplitNode { a: Box::new(wrap(&s.a, uniform)), b: Box::new(wrap(&s.b, uniform)), ..s.clone() }),
            _ => m.clone(),
        }
    }
    let mut root = wrap(n, &uniform);
    loop {
        let list = group_nodes(&root);
        let mut pair = None;
        for j in 1..list.len() {
            if let Some(i) = (0..j).find(|&i| eq(&list[i].group, &list[j].group)) {
                pair = Some((i, j));
                break;
            }
        }
        let Some((i, j)) = pair else { break };
        let keep = list[i].clone();
        let dup = list[j].clone();
        let Some(rest) = drop_node(&root, j) else { break };
        let last = leaves(&keep.node).pop().unwrap_or_default();
        let merged = group(meta_of(&keep.meta), &keep.group, dock_tree(&keep.node, &last, &dup.node, Edge::Right));
        root = swap_node(&rest, i, &merged);
    }
    let groups = group_nodes(&root);
    if groups.len() == 1 {
        return Settled { root: (*groups[0].node).clone(), project: Some(groups[0].group.clone()) };
    }
    Settled { root, project: None }
}

pub fn dock_group(n: &LayoutNode, home: &str, near: &str, project: &str, sub: &LayoutNode, edge: Edge, eq: SameProject) -> LayoutNode {
    let root = if has_groups(n) { n.clone() } else { group(GroupMeta::default(), home, n.clone()) };
    let flat = ungrouped(sub);
    if let Some(i) = find_index(&root, project, eq) {
        let own = group_nodes(&root)[i].clone();
        let last = leaves(&own.node).pop().unwrap_or_default();
        let side = if matches!(edge, Edge::Left | Edge::Right) { Edge::Right } else { Edge::Bottom };
        return swap_node(&root, i, &group(meta_of(&own.meta), &own.group, dock_tree(&own.node, &last, &flat, side)));
    }
    let list = group_nodes(&root);
    let Some(at) = list.iter().position(|g| leaves(&g.node).iter().any(|k| k == near)) else { return n.clone() };
    let near_node = LayoutNode::Group(list[at].clone());
    swap_node(&root, at, &beside(near_node, group(GroupMeta::default(), project, flat), edge))
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Taken {
    pub rest: Option<LayoutNode>,
    pub node: LayoutNode,
}

pub fn take_group(n: &LayoutNode, project: &str, eq: SameProject) -> Option<Taken> {
    let i = find_index(n, project, eq)?;
    let node = (*group_nodes(n)[i].node).clone();
    let rest = if n.is_group() { None } else { drop_node(n, i) };
    Some(Taken { rest, node })
}

pub fn move_group(n: &LayoutNode, project: &str, near: &str, edge: Edge, eq: SameProject) -> LayoutNode {
    let (Some(si), Some(di)) = (find_index(n, project, eq), find_index(n, near, eq)) else { return n.clone() };
    if si == di {
        return n.clone();
    }
    let list = group_nodes(n);
    let src = LayoutNode::Group(list[si].clone());
    let dst = LayoutNode::Group(list[di].clone());
    let Some(rest) = drop_node(n, si) else { return n.clone() };
    let di = if di > si { di - 1 } else { di };
    swap_node(&rest, di, &beside(dst, src, edge))
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct GroupMetaPatch {
    pub name: Option<Option<String>>,
    pub tone: Option<Option<f64>>,
    pub folded: Option<Option<bool>>,
}

pub fn set_group_meta(n: &LayoutNode, project: &str, patch: &GroupMetaPatch, eq: SameProject) -> LayoutNode {
    let Some(i) = find_index(n, project, eq) else { return n.clone() };
    let g = group_nodes(n)[i].clone();
    let base = meta_of(&g.meta);
    let merged = GroupMeta {
        name: patch.name.clone().unwrap_or(base.name),
        tone: patch.tone.unwrap_or(base.tone),
        folded: patch.folded.unwrap_or(base.folded),
    };
    swap_node(n, i, &group(meta_of(&merged), &g.group, *g.node))
}

fn skeleton(n: &LayoutNode) -> LayoutNode {
    match n {
        LayoutNode::Group(g) => leaf(&g.group),
        LayoutNode::Split(s) => LayoutNode::Split(SplitNode { a: Box::new(skeleton(&s.a)), b: Box::new(skeleton(&s.b)), ..s.clone() }),
        LayoutNode::Pane { .. } => n.clone(),
    }
}

pub fn neighbor_group(n: &LayoutNode, project: &str, dir: FocusDir) -> Option<String> {
    if has_groups(n) {
        neighbor(&skeleton(n), project, dir)
    } else {
        None
    }
}

pub fn folded_keys(n: &LayoutNode) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for k in group_nodes(n).into_iter().filter(|g| g.meta.folded == Some(true)).flat_map(|g| leaves(&g.node)) {
        if !out.contains(&k) {
            out.push(k);
        }
    }
    out
}
