use crate::vm::status::Status;
use crate::vm::tree::{Provider, RailTree};
use std::collections::HashSet;

#[derive(Clone, Debug, PartialEq)]
pub enum RowKind {
    Machine { label_count: usize },
    Project { name: String },
    Worktree { branch: Option<String>, count: usize },
    Session { id: String, title: String, status: Status, provider: Provider, model: Option<String>, age: Option<String> },
    Agent { label: String, status: Status, tool: Option<String> },
}

#[derive(Clone, Debug, PartialEq)]
pub struct RailRow {
    pub key: String,
    pub depth: u8,
    pub foldable: bool,
    pub open: bool,
    pub kind: RowKind,
}

pub const MACHINE_KEY: &str = "m:local";

pub fn flatten(tree: &RailTree, folded: &HashSet<String>) -> Vec<RailRow> {
    let mut out = Vec::new();
    let open = |k: &str| !folded.contains(k);
    let m_open = open(MACHINE_KEY);
    out.push(RailRow { key: MACHINE_KEY.into(), depth: 0, foldable: true, open: m_open, kind: RowKind::Machine { label_count: tree.session_count } });
    if !m_open {
        return out;
    }
    for p in &tree.projects {
        let pk = format!("p:{}", p.path);
        let p_open = open(&pk);
        out.push(RailRow { key: pk.clone(), depth: 1, foldable: true, open: p_open, kind: RowKind::Project { name: p.name.clone() } });
        if !p_open {
            continue;
        }
        for w in &p.worktrees {
            let wk = format!("w:{}#{}", p.path, w.branch.as_deref().unwrap_or(""));
            let w_open = open(&wk);
            out.push(RailRow { key: wk.clone(), depth: 2, foldable: true, open: w_open, kind: RowKind::Worktree { branch: w.branch.clone(), count: w.sessions.len() } });
            if !w_open {
                continue;
            }
            for s in &w.sessions {
                let sk = format!("s:{}", s.id);
                let s_open = open(&sk);
                out.push(RailRow {
                    key: sk.clone(),
                    depth: 3,
                    foldable: !s.agents.is_empty(),
                    open: s_open,
                    kind: RowKind::Session { id: s.id.clone(), title: s.title.clone(), status: s.status, provider: s.provider, model: s.model.clone(), age: s.age.clone() },
                });
                if !s_open {
                    continue;
                }
                for a in &s.agents {
                    out.push(RailRow {
                        key: format!("a:{}", a.id),
                        depth: 4 + a.depth.min(2),
                        foldable: false,
                        open: false,
                        kind: RowKind::Agent { label: a.label.clone(), status: a.status, tool: a.tool.clone() },
                    });
                }
            }
        }
    }
    out
}

pub fn toggle(folded: &mut HashSet<String>, key: &str) {
    if !folded.remove(key) {
        folded.insert(key.to_owned());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::vm::fixture;
    use crate::vm::state::MonitorState;
    use crate::vm::tree::build;

    fn tree() -> RailTree {
        let now = jiff::Timestamp::now();
        build(&MonitorState::from_snapshot(fixture::snapshot(now)), now)
    }

    #[test]
    fn flatten_shows_full_hierarchy() {
        let rows = flatten(&tree(), &HashSet::new());
        assert!(matches!(rows[0].kind, RowKind::Machine { label_count: 6 }));
        assert_eq!(rows.iter().filter(|r| matches!(r.kind, RowKind::Session { .. })).count(), 6);
        assert_eq!(rows.iter().filter(|r| matches!(r.kind, RowKind::Agent { .. })).count(), 1);
        let agent = rows.iter().find(|r| matches!(r.kind, RowKind::Agent { .. })).expect("agent");
        assert_eq!(agent.depth, 4);
    }

    #[test]
    fn folding_hides_children() {
        let t = tree();
        let all = flatten(&t, &HashSet::new());
        let mut folded = HashSet::new();
        let proj = all.iter().find(|r| matches!(&r.kind, RowKind::Project { name } if name == "orrery")).expect("proj").key.clone();
        toggle(&mut folded, &proj);
        let fewer = flatten(&t, &folded);
        assert!(fewer.len() < all.len());
        assert!(fewer.iter().any(|r| r.key == proj && !r.open));
        toggle(&mut folded, &proj);
        assert_eq!(flatten(&t, &folded).len(), all.len());
        toggle(&mut folded, MACHINE_KEY);
        assert_eq!(flatten(&t, &folded).len(), 1);
    }
}
