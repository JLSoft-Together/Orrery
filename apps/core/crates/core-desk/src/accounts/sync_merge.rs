use std::collections::HashMap;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Node {
    Leaf(String),
    Map(Vec<(String, String)>),
}

pub(crate) type Snapshot = Vec<(String, Node)>;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum KeyPath {
    Top(String),
    Sub(String, String),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Op {
    Copy(KeyPath),
    Remove(KeyPath),
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Plan {
    pub to_d: Vec<Op>,
    pub to_h: Vec<Op>,
    pub conflicts: Vec<String>,
}

impl Plan {
    pub fn swapped(self) -> Self {
        Plan {
            to_d: self.to_h,
            to_h: self.to_d,
            conflicts: self.conflicts,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Take {
    D,
    H,
}

fn index<V>(entries: &[(String, V)]) -> HashMap<&str, &V> {
    entries.iter().map(|(k, v)| (k.as_str(), v)).collect()
}

fn union_keys<V>(lists: [&[(String, V)]; 3]) -> Vec<&str> {
    let mut seen = std::collections::HashSet::new();
    let mut out = Vec::new();
    for list in lists {
        for (k, _) in list {
            if seen.insert(k.as_str()) {
                out.push(k.as_str());
            }
        }
    }
    out
}

fn decide<V: PartialEq>(
    b: Option<&V>,
    d: Option<&V>,
    h: Option<&V>,
    d_newer: bool,
) -> Option<(Take, bool)> {
    if d == h {
        None
    } else if d == b {
        Some((Take::H, false))
    } else if h == b {
        Some((Take::D, false))
    } else if d_newer {
        Some((Take::D, true))
    } else {
        Some((Take::H, true))
    }
}

fn push(plan: &mut Plan, take: Take, present: bool, path: KeyPath) {
    let op = if present {
        Op::Copy(path)
    } else {
        Op::Remove(path)
    };
    match take {
        Take::D => plan.to_h.push(op),
        Take::H => plan.to_d.push(op),
    }
}

pub(crate) fn first_sync(src: &Snapshot, dst: &Snapshot) -> Plan {
    let mut plan = Plan::default();
    let s = index(src);
    let t = index(dst);
    for (k, v) in src {
        if t.get(k.as_str()) != Some(&v) {
            plan.to_h.push(Op::Copy(KeyPath::Top(k.clone())));
        }
    }
    for (k, _) in dst {
        if !s.contains_key(k.as_str()) {
            plan.to_h.push(Op::Remove(KeyPath::Top(k.clone())));
        }
    }
    plan
}

pub(crate) fn merge(base: &Snapshot, d: &Snapshot, h: &Snapshot, d_newer: bool) -> Plan {
    let mut plan = Plan::default();
    let (bi, di, hi) = (index(base), index(d), index(h));
    for k in union_keys([d, h, base]) {
        let (bv, dv, hv) = (bi.get(k).copied(), di.get(k).copied(), hi.get(k).copied());
        if let (Some(Node::Map(dm)), Some(Node::Map(hm))) = (dv, hv) {
            let empty = Vec::new();
            let bm = match bv {
                Some(Node::Map(m)) => m,
                _ => &empty,
            };
            merge_sub(&mut plan, k, bm, dm, hm, d_newer);
            continue;
        }
        if let Some((take, conflict)) = decide(bv, dv, hv, d_newer) {
            if conflict {
                plan.conflicts.push(k.to_string());
            }
            let present = match take {
                Take::D => dv.is_some(),
                Take::H => hv.is_some(),
            };
            push(&mut plan, take, present, KeyPath::Top(k.to_string()));
        }
    }
    plan
}

fn merge_sub(
    plan: &mut Plan,
    key: &str,
    base: &[(String, String)],
    d: &[(String, String)],
    h: &[(String, String)],
    d_newer: bool,
) {
    let (bi, di, hi) = (index(base), index(d), index(h));
    for sk in union_keys([d, h, base]) {
        let (bv, dv, hv) = (
            bi.get(sk).copied(),
            di.get(sk).copied(),
            hi.get(sk).copied(),
        );
        if let Some((take, conflict)) = decide(bv, dv, hv, d_newer) {
            if conflict {
                plan.conflicts.push(format!("{key}.{sk}"));
            }
            let present = match take {
                Take::D => dv.is_some(),
                Take::H => hv.is_some(),
            };
            push(
                plan,
                take,
                present,
                KeyPath::Sub(key.to_string(), sk.to_string()),
            );
        }
    }
}
