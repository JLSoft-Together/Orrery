use super::*;

#[derive(Clone, Debug)]
pub(super) struct Node {
    pub(super) path: String,
    pub(super) before: Option<u64>,
    pub(super) after: Option<u64>,
    pub(super) depth: usize,
    pub(super) root: bool,
}

#[derive(Default)]
pub struct Compared {
    pub(super) nodes: HashMap<String, Node>,
    pub(super) children: HashMap<String, Vec<String>>,
    pub(super) roots: Vec<String>,
}

#[allow(clippy::too_many_arguments)]
pub(super) fn put(c: &mut Compared, key: &str, p: &str, after: bool, size: u64, depth: usize, parent: &str, root: bool) {
    if let Some(n) = c.nodes.get_mut(key) {
        if after {
            n.after = Some(size);
        } else {
            n.before = Some(size);
        }
        return;
    }
    let (before, after_v) = if after { (None, Some(size)) } else { (Some(size), None) };
    c.nodes.insert(key.to_owned(), Node { path: p.to_owned(), before, after: after_v, depth, root });
    if !root {
        c.children.entry(parent.to_owned()).or_default().push(key.to_owned());
    }
}

pub fn build_compared(base: &Snapshot, cur: &Snapshot, plat: Plat) -> Compared {
    let mut c = Compared::default();
    for root in &cur.roots {
        let rk = path_key(&root.path, plat);
        let Some(b) = base.roots.iter().find(|r| path_key(&r.path, plat) == rk) else { continue };
        c.roots.push(rk.clone());
        put(&mut c, &rk, &root.path, true, root.size, 0, "", true);
        put(&mut c, &rk, &b.path, false, b.size, 0, "", true);
        let mut depth_of: HashMap<String, usize> = HashMap::from([(rk.clone(), 0)]);
        for (after, dirs) in [(true, &root.dirs), (false, &b.dirs)] {
            for (p, size) in dirs {
                let key = path_key(p, plat);
                let parent = path_key(&parent_of(p), plat);
                let depth = depth_of.get(&parent).copied().unwrap_or(0) + 1;
                depth_of.insert(key.clone(), depth);
                put(&mut c, &key, p, after, *size, depth, &parent, false);
            }
        }
    }
    c
}

pub(super) fn row_of(n: &Node) -> Value {
    let before = n.before.unwrap_or(0) as i64;
    let after = n.after.unwrap_or(0) as i64;
    let state = if n.before.is_none() {
        "new"
    } else if n.after.is_none() {
        "gone"
    } else if after == before {
        "same"
    } else {
        "changed"
    };
    json!({ "path": n.path, "name": dir_name(&n.path), "before": before, "after": after, "delta": after - before, "state": state })
}

pub(super) fn delta(n: &Node) -> i64 {
    n.after.unwrap_or(0) as i64 - n.before.unwrap_or(0) as i64
}

pub(super) fn sort_rows(rows: &mut [Value]) {
    rows.sort_by(|a, b| b["delta"].as_i64().cmp(&a["delta"].as_i64()).then_with(|| a["path"].as_str().cmp(&b["path"].as_str())));
}

pub fn top_growth(c: &Compared) -> Vec<Value> {
    let mut out: Vec<Value> = c
        .nodes
        .iter()
        .filter(|(key, n)| {
            let d = delta(n);
            !n.root && d > 0 && !c.children.get(*key).into_iter().flatten().any(|k| c.nodes.get(k).is_some_and(|ch| delta(ch) as f64 >= d as f64 * 0.8))
        })
        .map(|(_, n)| row_of(n))
        .collect();
    sort_rows(&mut out);
    out.truncate(TOP);
    out
}

pub fn compare_at(c: &Compared, at: &str, plat: Plat, base: &Value) -> Value {
    let top = top_growth(c);
    if at.is_empty() {
        let mut rows: Vec<Value> = c.roots.iter().filter_map(|k| c.nodes.get(k)).map(row_of).collect();
        sort_rows(&mut rows);
        rows.truncate(ROWS_MAX);
        return json!({ "base": base, "path": "", "covered": true, "rows": rows, "top": top });
    }
    let key = path_key(at, plat);
    let covered = c.nodes.get(&key).is_some_and(|n| n.depth < DEPTH);
    let mut rows: Vec<Value> = if covered { c.children.get(&key).into_iter().flatten().filter_map(|k| c.nodes.get(k)).map(row_of).collect() } else { Vec::new() };
    sort_rows(&mut rows);
    rows.truncate(ROWS_MAX);
    json!({ "base": base, "path": at, "covered": covered, "rows": rows, "top": top })
}
