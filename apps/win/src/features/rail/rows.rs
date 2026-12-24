use crate::vm::machines::{MachineReach, PeerRole};
use crate::vm::prefs::RailMode;
use crate::vm::status::Status;
use crate::vm::tree::{MachineNode, Provider, RailTree};
use std::collections::HashSet;

#[derive(Clone, Debug, PartialEq)]
pub enum RowKind {
    Machine { id: String, name: Option<String>, count: usize, role: Option<PeerRole>, reach: MachineReach },
    Project { name: String, machine: String, path: String, local: bool },
    Worktree { branch: Option<String>, count: usize, status: Status },
    Session { id: String, title: String, status: Status, provider: Provider, model: Option<String>, age: Option<String>, pinned: bool, snoozed: bool, note: bool },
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

pub fn machine_key(id: &str) -> String {
    format!("m:{id}")
}

pub fn project_key(machine: &str, path: &str) -> String {
    format!("p:{machine}:{path}")
}

fn machine_open(m: &MachineNode, folded: &HashSet<String>) -> bool {
    let toggled = folded.contains(&machine_key(&m.info.id));
    let closed_by_default = m.info.reach == MachineReach::Offline;
    toggled == closed_by_default
}

pub fn flatten(tree: &RailTree, folded: &HashSet<String>) -> Vec<RailRow> {
    let mut out = Vec::new();
    for m in &tree.machines {
        push_machine(m, folded, &mut out);
    }
    out
}

pub fn rollup(all: impl Iterator<Item = Status>) -> Status {
    all.min().unwrap_or(Status::Idle)
}

fn push_machine(m: &MachineNode, folded: &HashSet<String>, out: &mut Vec<RailRow>) {
    let open = |k: &str| !folded.contains(k);
    let m_open = machine_open(m, folded);
    let name = (!m.info.is_local()).then(|| m.info.name.clone());
    out.push(RailRow {
        key: machine_key(&m.info.id),
        depth: 0,
        foldable: true,
        open: m_open,
        kind: RowKind::Machine { id: m.info.id.clone(), name, count: m.session_count, role: m.info.role, reach: m.info.reach },
    });
    if !m_open {
        return;
    }
    for p in &m.projects {
        let pk = project_key(&m.info.id, &p.path);
        let p_open = open(&pk);
        out.push(RailRow { key: pk.clone(), depth: 1, foldable: true, open: p_open, kind: RowKind::Project { name: p.name.clone(), machine: m.info.id.clone(), path: p.path.clone(), local: m.info.is_local() } });
        if !p_open {
            continue;
        }
        for w in &p.worktrees {
            let wk = format!("w:{}:{}#{}", m.info.id, p.path, w.branch.as_deref().unwrap_or(""));
            let w_open = open(&wk);
            out.push(RailRow { key: wk.clone(), depth: 2, foldable: true, open: w_open, kind: RowKind::Worktree { branch: w.branch.clone(), count: w.sessions.len(), status: rollup(w.sessions.iter().map(|s| s.status)) } });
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
                    kind: RowKind::Session {
                        id: s.id.clone(),
                        title: s.title.clone(),
                        status: s.status,
                        provider: s.provider,
                        model: s.model.clone(),
                        age: s.age.clone(),
                        pinned: s.pinned,
                        snoozed: s.snoozed,
                        note: s.note.is_some(),
                    },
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
}

pub fn flatten_mode(tree: &RailTree, folded: &HashSet<String>, mode: RailMode) -> Vec<RailRow> {
    let rows = flatten(tree, folded);
    match mode {
        RailMode::Full => rows,
        RailMode::Compact => rows.into_iter().filter(|r| !matches!(r.kind, RowKind::Agent { .. })).collect(),
        RailMode::Icons => {
            flatten(tree, &HashSet::new()).into_iter().filter(|r| matches!(r.kind, RowKind::Session { .. })).map(|r| RailRow { depth: 0, foldable: false, ..r }).collect()
        }
    }
}

pub fn filter_status(rows: Vec<RailRow>, f: crate::vm::orbit::StatusFilter) -> Vec<RailRow> {
    if f == crate::vm::orbit::StatusFilter::All {
        return rows;
    }
    let mut out = Vec::new();
    let mut pending: Vec<RailRow> = Vec::new();
    let mut keep_agents = false;
    for r in rows {
        match &r.kind {
            RowKind::Session { status, .. } => {
                keep_agents = f.accepts(*status);
                if keep_agents {
                    out.append(&mut pending);
                    out.push(r);
                }
            }
            RowKind::Agent { .. } => {
                if keep_agents {
                    out.push(r);
                }
            }
            _ => {
                pending.retain(|h| h.depth < r.depth);
                pending.push(r);
            }
        }
    }
    out
}

pub fn session_ids(rows: &[RailRow]) -> Vec<&str> {
    rows.iter()
        .filter_map(|r| match &r.kind {
            RowKind::Session { id, .. } => Some(id.as_str()),
            _ => None,
        })
        .collect()
}

pub fn range_ids(rows: &[RailRow], from: &str, to: &str) -> Vec<String> {
    let ids = session_ids(rows);
    let (Some(a), Some(b)) = (ids.iter().position(|x| *x == from), ids.iter().position(|x| *x == to)) else { return vec![to.to_owned()] };
    let (lo, hi) = (a.min(b), a.max(b));
    ids[lo..=hi].iter().map(|s| (*s).to_owned()).collect()
}

pub struct SessionFit {
    pub avail: f32,
    pub title: f32,
    pub tag: f32,
    pub gap: f32,
}

pub fn show_model(f: &SessionFit) -> bool {
    f.tag > 0.0 && f.title + f.gap + f.tag <= f.avail
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ExternalParts {
    pub tag: bool,
    pub button: bool,
    pub age: bool,
}

pub fn external_parts(external: bool, calls: bool, hovered: bool) -> ExternalParts {
    let button = external && (calls || hovered);
    ExternalParts { tag: external && !button, button, age: !button }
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
    use crate::vm::fixture_peers;
    use crate::vm::state::MonitorState;
    use crate::vm::tree::build_all;

    fn tree() -> RailTree {
        let now = jiff::Timestamp::now();
        build_all(&MonitorState::from_snapshot(fixture::snapshot(now)), &fixture_peers::peers(now), now)
    }

    #[test]
    fn an_external_row_swaps_its_tag_for_the_button_on_hover_and_keeps_the_name_room() {
        assert_eq!(external_parts(true, false, false), ExternalParts { tag: true, button: false, age: true });
        assert_eq!(external_parts(true, false, true), ExternalParts { tag: false, button: true, age: false });
        assert_eq!(external_parts(true, true, false), ExternalParts { tag: false, button: true, age: false });
        assert_eq!(external_parts(false, true, true), ExternalParts { tag: false, button: false, age: true });
    }

    #[test]
    fn flatten_shows_full_hierarchy() {
        let rows = flatten(&tree(), &HashSet::new());
        assert!(matches!(rows[0].kind, RowKind::Machine { count: 3, name: None, .. }));
        assert_eq!(rows.iter().filter(|r| matches!(r.kind, RowKind::Session { .. })).count(), 7);
        assert_eq!(rows.iter().filter(|r| matches!(r.kind, RowKind::Agent { .. })).count(), 2);
        let machines: Vec<bool> = rows.iter().filter(|r| matches!(r.kind, RowKind::Machine { .. })).map(|r| r.open).collect();
        assert_eq!(machines, [true, true, false]);
        let agent = rows.iter().find(|r| matches!(r.kind, RowKind::Agent { .. })).expect("agent");
        assert_eq!(agent.depth, 4);
    }

    #[test]
    fn a_card_shows_its_most_urgent_session() {
        assert_eq!(rollup([Status::Done, Status::Working, Status::Waiting].into_iter()), Status::Waiting);
        assert_eq!(rollup([Status::Idle, Status::Error, Status::Working].into_iter()), Status::Error);
        assert_eq!(rollup([Status::Done, Status::Idle].into_iter()), Status::Idle);
        assert_eq!(rollup(std::iter::empty()), Status::Idle);
        let t = tree();
        let card = flatten(&t, &HashSet::new()).into_iter().find_map(|r| if let RowKind::Worktree { status, .. } = r.kind { Some(status) } else { None });
        assert_eq!(card, t.machines[0].projects[0].worktrees[0].sessions.iter().map(|s| s.status).min());
    }

    #[test]
    fn modes_and_ranges() {
        let t = tree();
        let full = flatten_mode(&t, &HashSet::new(), RailMode::Full);
        let compact = flatten_mode(&t, &HashSet::new(), RailMode::Compact);
        let icons = flatten_mode(&t, &HashSet::new(), RailMode::Icons);
        assert!(compact.len() < full.len() && compact.iter().all(|r| !matches!(r.kind, RowKind::Agent { .. })));
        assert_eq!(icons.len(), 7);
        assert!(icons.iter().all(|r| r.depth == 0));
        let ids = session_ids(&full);
        let span = range_ids(&full, ids[2], ids[0]);
        assert_eq!(span, ids[..3].iter().map(|s| (*s).to_owned()).collect::<Vec<_>>());
        assert_eq!(range_ids(&full, "nope", ids[1]), [ids[1].to_owned()]);
    }

    #[test]
    fn model_tag_hides_before_title_truncates() {
        let fit = |avail: f32, title: f32| SessionFit { avail, title, tag: 40.0, gap: 8.0 };
        assert!(show_model(&fit(200.0, 100.0)));
        assert!(show_model(&fit(148.0, 100.0)));
        assert!(!show_model(&fit(147.0, 100.0)));
        assert!(!show_model(&fit(90.0, 100.0)));
        assert!(!show_model(&SessionFit { avail: 500.0, title: 10.0, tag: 0.0, gap: 8.0 }));
    }

    #[test]
    fn folding_hides_children() {
        let t = tree();
        let all = flatten(&t, &HashSet::new());
        let mut folded = HashSet::new();
        let proj = all.iter().find(|r| matches!(&r.kind, RowKind::Project { name, .. } if name == "orrery")).expect("proj").key.clone();
        toggle(&mut folded, &proj);
        let fewer = flatten(&t, &folded);
        assert!(fewer.len() < all.len());
        assert!(fewer.iter().any(|r| r.key == proj && !r.open));
        toggle(&mut folded, &proj);
        assert_eq!(flatten(&t, &folded).len(), all.len());
        let before = flatten(&t, &folded).len();
        toggle(&mut folded, &machine_key("local"));
        assert!(flatten(&t, &folded).len() < before);
        toggle(&mut folded, &machine_key("win-pc"));
        assert!(flatten(&t, &folded).iter().any(|r| r.key == machine_key("win-pc") && r.open));
    }
}
