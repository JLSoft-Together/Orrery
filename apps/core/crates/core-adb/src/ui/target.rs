use super::{UiNode, tappable};

pub type Rect = (i32, i32, i32, i32);

fn area(r: Rect) -> i64 {
    let (l, t, rr, b) = r;
    (rr as i64 - l as i64).max(0) * (b as i64 - t as i64).max(0)
}

fn intersect(a: Rect, b: Rect) -> Option<Rect> {
    let r = (a.0.max(b.0), a.1.max(b.1), a.2.min(b.2), a.3.min(b.3));
    (r.2 > r.0 && r.3 > r.1).then_some(r)
}

fn contains(r: Rect, x: i32, y: i32) -> bool {
    x >= r.0 && x < r.2 && y >= r.1 && y < r.3
}

pub fn screen_of(nodes: &[UiNode]) -> Option<Rect> {
    let depth = nodes.iter().map(|n| n.path.matches('.').count()).min()?;
    let (mut r, mut b) = (0, 0);
    for n in nodes.iter().filter(|n| n.path.matches('.').count() == depth) {
        r = r.max(n.bounds.2);
        b = b.max(n.bounds.3);
    }
    (r > 0 && b > 0).then_some((0, 0, r, b))
}

pub fn visible_rect(n: &UiNode, screen: Option<Rect>) -> Option<Rect> {
    if !tappable(n) {
        return None;
    }
    match screen {
        Some(s) => intersect(n.bounds, s),
        None => Some(n.bounds),
    }
}

fn is_ancestor(a: &UiNode, b: &UiNode) -> bool {
    b.path.len() > a.path.len() && b.path.starts_with(&a.path) && b.path.as_bytes()[a.path.len()] == b'.'
}

fn mid(a: i32, b: i32) -> i32 {
    ((a as i64 + b as i64) / 2) as i32
}

pub fn tap_point(nodes: &[UiNode], n: &UiNode, screen: Option<Rect>) -> Option<(i32, i32)> {
    let vis = visible_rect(n, screen)?;
    let (l, t, r, b) = vis;
    let blockers: Vec<Rect> = nodes
        .iter()
        .filter(|c| (c.clickable || c.long_clickable) && is_ancestor(n, c))
        .filter_map(|c| intersect(c.bounds, vis))
        .filter(|c| area(*c) < area(vis))
        .collect();
    let candidates = [
        (mid(l, r), mid(t, b)),
        (mid(l, mid(l, r)), mid(t, b)),
        (mid(mid(l, r), r), mid(t, b)),
        (mid(l, r), mid(t, mid(t, b))),
        (mid(l, r), mid(mid(t, b), b)),
    ];
    candidates.iter().copied().find(|&(x, y)| !blockers.iter().any(|c| contains(*c, x, y))).or(Some(candidates[0]))
}

pub fn node_at(nodes: &[UiNode], x: i32, y: i32) -> Option<&UiNode> {
    let screen = screen_of(nodes);
    let hits: Vec<&UiNode> = nodes.iter().filter(|n| visible_rect(n, screen).is_some_and(|r| contains(r, x, y))).collect();
    let acting = hits.iter().copied().filter(|n| n.clickable || n.long_clickable).min_by_key(|n| area(n.bounds));
    acting.or_else(|| hits.iter().copied().min_by_key(|n| area(n.bounds)))
}

pub fn rank<'a>(nodes: &[UiNode], found: Vec<&'a UiNode>) -> Vec<&'a UiNode> {
    let screen = screen_of(nodes);
    let acts = |n: &UiNode| n.clickable || n.long_clickable || nodes.iter().any(|a| (a.clickable || a.long_clickable) && is_ancestor(a, n));
    let mut keyed: Vec<(u8, &UiNode)> = found
        .into_iter()
        .filter(|n| visible_rect(n, screen).is_some())
        .map(|n| {
            let full = screen.is_none_or(|s| intersect(n.bounds, s) == Some(n.bounds));
            (u8::from(!acts(n)) * 2 + u8::from(!full), n)
        })
        .collect();
    keyed.sort_by_key(|(k, _)| *k);
    keyed.into_iter().map(|(_, n)| n).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn n(path: &str, bounds: Rect, clickable: bool) -> UiNode {
        UiNode {
            path: path.into(),
            index: 0,
            text: String::new(),
            resource_id: String::new(),
            desc: String::new(),
            class: "android.view.View".into(),
            package: "p".into(),
            bounds,
            clickable,
            long_clickable: false,
            checkable: false,
            enabled: true,
            checked: false,
            focused: false,
            scrollable: false,
            selected: false,
            password: false,
            focusable: None,
        }
    }

    #[test]
    fn screen_from_max_bounds() {
        let all = vec![n("0", (0, 0, 1080, 2400), false), n("0.0", (0, 2300, 1080, 2600), true)];
        assert_eq!(screen_of(&all), Some((0, 0, 1080, 2400)));
        assert_eq!(screen_of(&[]), None);
    }

    #[test]
    fn tap_point_clamps_to_screen() {
        let all = vec![n("0", (0, 0, 1000, 2000), false), n("0.0", (0, 1800, 1000, 2400), true)];
        let s = Some((0, 0, 1000, 2000));
        assert_eq!(tap_point(&all, &all[1], s), Some((500, 1900)));
        let off = n("0.1", (0, 2100, 1000, 2400), true);
        assert_eq!(tap_point(&all, &off, s), None);
    }

    #[test]
    fn tap_point_avoids_inner_button() {
        let all = vec![n("0", (0, 0, 1000, 400), true), n("0.0", (400, 100, 600, 300), true)];
        assert_eq!(tap_point(&all, &all[0], screen_of(&all)), Some((250, 200)));
        let free = vec![n("0", (0, 0, 1000, 400), true), n("0.0", (0, 0, 100, 100), true)];
        assert_eq!(tap_point(&free, &free[0], screen_of(&free)), Some((500, 200)));
    }

    #[test]
    fn node_at_prefers_smallest_clickable() {
        let all = vec![
            n("0", (0, 0, 1000, 2000), false),
            n("0.0", (0, 0, 1000, 500), true),
            n("0.0.0", (100, 100, 300, 200), false),
            n("0.0.1", (600, 100, 800, 200), true),
        ];
        assert_eq!(node_at(&all, 150, 150).map(|x| x.path.as_str()), Some("0.0"));
        assert_eq!(node_at(&all, 700, 150).map(|x| x.path.as_str()), Some("0.0.1"));
        assert_eq!(node_at(&all, 500, 1500).map(|x| x.path.as_str()), Some("0"));
        assert!(node_at(&all, 5000, 5000).is_none());
    }

    fn real(json: &str, desc: &str) -> (String, (i32, i32), Option<String>) {
        let all: Vec<UiNode> = serde_json::from_str(json).unwrap();
        let screen = screen_of(&all);
        let found = rank(&all, all.iter().filter(|n| n.desc == desc).collect());
        let node = found.iter().find(|n| tap_point(&all, n, screen).is_some()).unwrap();
        let p = tap_point(&all, node, screen).unwrap();
        (node.path.clone(), p, node_at(&all, p.0, p.1).map(|n| n.path.clone()))
    }

    #[test]
    fn real_device_trees_tap_play_store() {
        let g8 = real(include_str!("../../tests/fixtures/agent-g8-sdk30.json"), "Cửa hàng Play");
        assert_eq!(g8, ("0.0.0.0.0.0.0.1.3".into(), (888, 1669), Some("0.0.0.0.0.0.0.1.3".into())));
        let vivo = real(include_str!("../../tests/fixtures/agent-vivo-sdk36.json"), "Cửa hàng Play");
        assert_eq!(vivo, ("0.0.0.0.2.2.1.0.2".into(), (630, 2625), Some("0.0.0.0.2.2.1.0.2".into())));
    }

    #[test]
    fn rank_prefers_actionable_and_fully_visible() {
        let all = vec![
            n("0", (0, 0, 1000, 2000), false),
            n("0.0", (0, 1900, 1000, 2100), true),
            n("0.1", (0, 100, 1000, 200), false),
            n("0.2", (0, 300, 1000, 400), true),
            n("0.3", (0, 3000, 1000, 3100), true),
        ];
        let found: Vec<&UiNode> = all.iter().skip(1).collect();
        let got: Vec<&str> = rank(&all, found).iter().map(|x| x.path.as_str()).collect();
        assert_eq!(got, ["0.2", "0.0", "0.1"]);
        let label_in_row = vec![n("0", (0, 0, 1000, 2000), false), n("0.0", (0, 0, 1000, 200), true), n("0.0.0", (10, 10, 200, 50), false)];
        let found: Vec<&UiNode> = vec![&label_in_row[2]];
        assert_eq!(rank(&label_in_row, found).len(), 1);
    }
}
