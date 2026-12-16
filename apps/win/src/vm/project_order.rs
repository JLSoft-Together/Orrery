use super::model::VmModel;
use super::tree::RailTree;
use gpui::Context;

pub const ORDER_MAX: usize = 200;

pub fn key(machine: &str, path: &str) -> String {
    format!("{machine}|{path}")
}

pub fn apply(tree: &mut RailTree, order: &[String]) {
    if order.is_empty() {
        return;
    }
    for m in &mut tree.machines {
        let id = m.info.id.clone();
        m.projects.sort_by_key(|p| order.iter().position(|k| *k == key(&id, &p.path)).unwrap_or(usize::MAX));
    }
}

pub fn cap_keep(mut v: Vec<String>, keep: &str) -> Vec<String> {
    while v.len() > ORDER_MAX {
        let Some(i) = v.iter().rposition(|k| k != keep) else { break };
        v.remove(i);
    }
    v
}

pub fn shift(order: &[String], visible: &[String], id: &str, delta: isize) -> Option<Vec<String>> {
    let i = visible.iter().position(|k| k == id)?;
    let j = i as isize + delta;
    if j < 0 || j >= visible.len() as isize || delta == 0 {
        return None;
    }
    let mut next = visible.to_vec();
    next.swap(i, j as usize);
    next.extend(order.iter().filter(|k| !visible.contains(k)).cloned());
    Some(cap_keep(next, &visible[i]))
}

pub fn project_of(tree: &RailTree, session: &str) -> Option<(String, String)> {
    tree.machines
        .iter()
        .find_map(|m| m.projects.iter().find(|p| p.worktrees.iter().any(|w| w.sessions.iter().any(|s| s.id == session))).map(|p| (m.info.id.clone(), p.path.clone())))
}

pub fn visible(tree: &RailTree, machine: &str) -> Vec<String> {
    tree.machines.iter().filter(|m| m.info.id == machine).flat_map(|m| m.projects.iter().map(|p| key(machine, &p.path))).collect()
}

impl VmModel {
    pub fn set_project_order(&mut self, order: Vec<String>, cx: &mut Context<Self>) {
        self.project_order = order;
        self.after_local_change(cx);
    }

    pub fn move_project_of(&mut self, session: &str, delta: isize, cx: &mut Context<Self>) -> bool {
        let Some((machine, path)) = project_of(&self.tree, session) else { return false };
        let Some(next) = shift(&self.project_order, &visible(&self.tree, &machine), &key(&machine, &path), delta) else { return false };
        self.project_order = next.clone();
        super::prefs_store::update(cx, |p| p.project_order = next);
        self.after_local_change(cx);
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shift_swaps_neighbours_and_keeps_hidden_entries() {
        let vis = vec!["l|a".to_owned(), "l|b".to_owned(), "l|c".to_owned()];
        let order = vec!["p|x".to_owned()];
        assert_eq!(shift(&order, &vis, "l|b", -1), Some(vec!["l|b".into(), "l|a".into(), "l|c".into(), "p|x".into()]));
        assert_eq!(shift(&order, &vis, "l|a", -1), None);
        assert_eq!(shift(&order, &vis, "l|c", 1), None);
        assert_eq!(shift(&order, &vis, "l|z", 1), None);
    }

    #[test]
    fn apply_sorts_projects_and_unknown_keep_their_place() {
        let now: jiff::Timestamp = "2026-12-15T10:00:00Z".parse().expect("ts");
        let mut state = super::super::state::MonitorState::default();
        for (id, cwd) in [("s1", "/w/a"), ("s2", "/w/b"), ("s3", "/w/c")] {
            state.terminals.push(super::super::dto::Terminal { id: id.into(), cwd: Some(cwd.into()), status: "idle".into(), ..Default::default() });
        }
        let mut tree = super::super::tree::build(&state, now);
        let before = visible(&tree, "local");
        assert_eq!(before.len(), 3);
        let last = before.last().cloned().unwrap_or_default();
        apply(&mut tree, std::slice::from_ref(&last));
        let after = visible(&tree, "local");
        assert_eq!(after[0], last);
        assert_eq!(after[1..], before[..before.len() - 1]);
        let first_session = tree.machines[0].projects[0].worktrees[0].sessions[0].id.clone();
        assert_eq!(project_of(&tree, &first_session).map(|(_, p)| key("local", &p)), Some(last));
    }
}
