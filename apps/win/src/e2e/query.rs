use e2e_proto::{Bounds, ErrorBody, ErrorCode, NodeInfo};

pub fn glob(pattern: &str, text: &str) -> bool {
    let parts: Vec<&str> = pattern.split('*').collect();
    if parts.len() == 1 {
        return pattern == text;
    }
    let mut rest = text;
    for (i, part) in parts.iter().enumerate() {
        if i == 0 {
            let Some(r) = rest.strip_prefix(part) else { return false };
            rest = r;
        } else if i == parts.len() - 1 {
            return rest.ends_with(part);
        } else {
            let Some(at) = rest.find(part) else { return false };
            rest = &rest[at + part.len()..];
        }
    }
    true
}

pub fn contains(outer: &Bounds, inner: &Bounds) -> bool {
    inner.x >= outer.x - 0.5 && inner.y >= outer.y - 0.5 && inner.x + inner.w <= outer.x + outer.w + 0.5 && inner.y + inner.h <= outer.y + outer.h + 0.5
}

fn area(b: &Bounds) -> f64 {
    b.w * b.h
}

pub fn forest(flat: Vec<NodeInfo>) -> Vec<NodeInfo> {
    let n = flat.len();
    let mut parent: Vec<Option<usize>> = vec![None; n];
    for i in 0..n {
        let mut best: Option<usize> = None;
        for j in 0..n {
            if i == j || !contains(&flat[j].bounds, &flat[i].bounds) {
                continue;
            }
            let (aj, ai) = (area(&flat[j].bounds), area(&flat[i].bounds));
            if aj < ai || (aj == ai && j > i) {
                continue;
            }
            if best.is_none_or(|b| area(&flat[j].bounds) < area(&flat[b].bounds)) {
                best = Some(j);
            }
        }
        parent[i] = best;
    }
    let mut slots: Vec<Option<NodeInfo>> = flat.into_iter().map(Some).collect();
    let mut order: Vec<usize> = (0..n).collect();
    order.sort_by_key(|&i| depth_of(&parent, i));
    order.reverse();
    for i in order {
        if let Some(p) = parent[i]
            && let Some(node) = slots[i].take()
            && let Some(par) = slots[p].as_mut()
        {
            par.children.push(node);
        }
    }
    let mut roots: Vec<NodeInfo> = slots.into_iter().flatten().collect();
    for r in &mut roots {
        sort_children(r);
    }
    roots
}

fn depth_of(parent: &[Option<usize>], mut i: usize) -> usize {
    let mut d = 0;
    while let Some(p) = parent[i] {
        d += 1;
        i = p;
        if d > parent.len() {
            break;
        }
    }
    d
}

fn sort_children(n: &mut NodeInfo) {
    n.children.sort_by(|a, b| (a.bounds.y, a.bounds.x).partial_cmp(&(b.bounds.y, b.bounds.x)).unwrap_or(std::cmp::Ordering::Equal));
    for c in &mut n.children {
        sort_children(c);
    }
}

pub fn window_node(window: Bounds, children: Vec<NodeInfo>) -> NodeInfo {
    NodeInfo { id: "window".into(), role: "window".into(), label: String::new(), value: String::new(), bounds: window, enabled: true, focused: false, visible: true, children }
}

pub fn prune(n: &mut NodeInfo, depth: u32, visible_only: bool) {
    if visible_only {
        n.children.retain(|c| c.visible);
    }
    if depth == 0 {
        n.children.clear();
        return;
    }
    for c in &mut n.children {
        prune(c, depth - 1, visible_only);
    }
}

pub fn find_in<'a>(n: &'a NodeInfo, id: &str) -> Option<&'a NodeInfo> {
    if n.id == id {
        return Some(n);
    }
    n.children.iter().find_map(|c| find_in(c, id))
}

pub fn tree(flat: Vec<NodeInfo>, window: Bounds, root: Option<&str>, depth: Option<u32>, visible: bool) -> Result<NodeInfo, ErrorBody> {
    let top = window_node(window, forest(flat));
    let mut start = match root {
        Some(id) if id != "window" => find_in(&top, id).cloned().ok_or_else(|| not_found(format!("no node {id}")))?,
        _ => top,
    };
    prune(&mut start, depth.unwrap_or(u32::MAX), visible);
    Ok(start)
}

pub fn not_found(msg: impl Into<String>) -> ErrorBody {
    ErrorBody::new(ErrorCode::NotFound, msg)
}

pub struct Filter<'a> {
    pub id: Option<&'a str>,
    pub role: Option<&'a str>,
    pub text: Option<&'a str>,
    pub within: Option<&'a str>,
    pub all: bool,
}

pub fn flat_matches(flat: &[NodeInfo], f: &Filter) -> Result<Vec<NodeInfo>, ErrorBody> {
    let scope = match f.within {
        Some(w) => Some(flat.iter().find(|n| n.id == w).ok_or_else(|| not_found(format!("no within node {w}")))?.bounds),
        None => None,
    };
    let hits = flat
        .iter()
        .filter(|n| f.id.is_none_or(|p| glob(p, &n.id)))
        .filter(|n| f.role.is_none_or(|r| n.role == r))
        .filter(|n| f.text.is_none_or(|t| n.label.contains(t) || n.value.contains(t)))
        .filter(|n| scope.is_none_or(|s| Some(n.id.as_str()) != f.within && contains(&s, &n.bounds)))
        .cloned()
        .collect();
    Ok(hits)
}

pub fn pick_one(mut hits: Vec<NodeInfo>, what: &str) -> Result<NodeInfo, ErrorBody> {
    match hits.len() {
        0 => Err(not_found(format!("no node {what}"))),
        1 => Ok(hits.remove(0)),
        n => Err(ErrorBody::new(ErrorCode::Ambiguous, format!("{n} nodes match {what}"))),
    }
}

pub fn center(b: &Bounds) -> (f64, f64) {
    (b.x + b.w / 2.0, b.y + b.h / 2.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn n(id: &str, x: f64, y: f64, w: f64, h: f64) -> NodeInfo {
        NodeInfo { id: id.into(), role: "button".into(), label: id.into(), value: String::new(), bounds: Bounds { x, y, w, h }, enabled: true, focused: false, visible: true, children: vec![] }
    }

    #[test]
    fn glob_star_matches_segments() {
        assert!(glob("kit.button.*", "kit.button.save"));
        assert!(glob("*.save", "kit.button.save"));
        assert!(glob("kit.*.save", "kit.button.save"));
        assert!(!glob("kit.button.*", "kit.chip.save"));
        assert!(glob("kit.button.save", "kit.button.save"));
        assert!(!glob("kit.button.save", "kit.button.save2"));
    }

    #[test]
    fn forest_nests_by_containment() {
        let flat = vec![n("outer", 0.0, 0.0, 100.0, 100.0), n("inner", 10.0, 10.0, 20.0, 20.0), n("deep", 12.0, 12.0, 4.0, 4.0), n("side", 200.0, 0.0, 10.0, 10.0)];
        let roots = forest(flat);
        assert_eq!(roots.len(), 2);
        let outer = roots.iter().find(|r| r.id == "outer").unwrap();
        assert_eq!(outer.children[0].id, "inner");
        assert_eq!(outer.children[0].children[0].id, "deep");
    }

    #[test]
    fn tree_root_depth_and_visible() {
        let mut off = n("off", 500.0, 500.0, 5.0, 5.0);
        off.visible = false;
        let flat = vec![n("a", 0.0, 0.0, 50.0, 50.0), n("b", 1.0, 1.0, 5.0, 5.0), off];
        let win = Bounds { x: 0.0, y: 0.0, w: 100.0, h: 100.0 };
        let full = tree(flat.clone(), win, None, None, false).unwrap();
        assert_eq!(full.children.len(), 2);
        let vis = tree(flat.clone(), win, None, None, true).unwrap();
        assert_eq!(vis.children.len(), 1);
        let shallow = tree(flat.clone(), win, None, Some(0), false).unwrap();
        assert!(shallow.children.is_empty());
        assert_eq!(tree(flat.clone(), win, Some("a"), None, false).unwrap().children[0].id, "b");
        assert_eq!(tree(flat, win, Some("zz"), None, false).unwrap_err().code, ErrorCode::NotFound);
    }

    #[test]
    fn find_filters_and_ambiguity() {
        let flat = vec![n("kit.button.a", 0.0, 0.0, 10.0, 10.0), n("kit.button.b", 0.0, 20.0, 10.0, 10.0), n("kit.chip.c", 0.0, 40.0, 10.0, 10.0)];
        let f = Filter { id: Some("kit.button.*"), role: None, text: None, within: None, all: true };
        assert_eq!(flat_matches(&flat, &f).unwrap().len(), 2);
        let hits = flat_matches(&flat, &Filter { all: false, ..f }).unwrap();
        assert_eq!(pick_one(hits, "x").unwrap_err().code, ErrorCode::Ambiguous);
        let one = flat_matches(&flat, &Filter { id: None, role: None, text: Some("chip"), within: None, all: false }).unwrap();
        assert_eq!(pick_one(one, "x").unwrap().id, "kit.chip.c");
        let none = flat_matches(&flat, &Filter { id: Some("nope"), role: None, text: None, within: None, all: false }).unwrap();
        assert_eq!(pick_one(none, "nope").unwrap_err().code, ErrorCode::NotFound);
    }

    #[test]
    fn within_limits_to_descendants() {
        let flat = vec![n("box", 0.0, 0.0, 100.0, 100.0), n("in", 5.0, 5.0, 10.0, 10.0), n("out", 300.0, 0.0, 10.0, 10.0)];
        let f = Filter { id: None, role: None, text: None, within: Some("box"), all: true };
        let ids: Vec<String> = flat_matches(&flat, &f).unwrap().into_iter().map(|x| x.id).collect();
        assert_eq!(ids, vec!["in".to_owned()]);
    }

    #[test]
    fn center_is_midpoint() {
        assert_eq!(center(&Bounds { x: 10.0, y: 20.0, w: 30.0, h: 40.0 }), (25.0, 40.0));
    }
}
