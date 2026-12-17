use crate::vm::fold::{fold, matches};
use crate::vm::launch_prefs::{MruEntry, mru_key, order_keys};
use crate::vm::tree::RailTree;
use core_vm::entities::dir_key;
use core_vm::shortcuts::mru::mru_start;
use std::collections::HashSet;

pub const PAGE: usize = 8;
pub const VISIBLE: usize = 40;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SwitchEntry {
    pub machine: String,
    pub path: String,
    pub name: String,
    pub branch: Option<String>,
    pub sessions: usize,
    pub needs: usize,
    pub open: bool,
}

pub fn entries_from(tree: &RailTree, open: &HashSet<String>) -> Vec<SwitchEntry> {
    entries_ordered(tree, open, &[], None)
}

pub fn entries_ordered(tree: &RailTree, open: &HashSet<String>, mru: &[MruEntry], current: Option<(&str, &str)>) -> Vec<SwitchEntry> {
    let mut seen = HashSet::new();
    let mut out: Vec<SwitchEntry> = Vec::new();
    for m in tree.machines.iter().filter(|m| m.info.can_open_pane()) {
        for p in m.projects.iter().filter(|p| !p.path.is_empty()) {
            if !seen.insert((m.info.id.clone(), p.path.clone())) {
                continue;
            }
            let sessions: Vec<_> = p.worktrees.iter().flat_map(|w| &w.sessions).collect();
            out.push(SwitchEntry {
                machine: m.info.id.clone(),
                path: p.path.clone(),
                name: p.name.clone(),
                branch: p.worktrees.iter().find_map(|w| w.branch.clone()),
                sessions: sessions.len(),
                needs: sessions.iter().filter(|s| s.status.needs_owner()).count(),
                open: m.info.is_local() && sessions.iter().any(|s| open.contains(&s.id)),
            });
        }
    }
    out.sort_by_key(|e| !e.open);
    if mru.is_empty() && current.is_none() {
        return out;
    }
    let keys: Vec<String> = out.iter().map(|e| mru_key(&e.machine, &e.path)).collect();
    let cur = current.map(|(m, p)| mru_key(m, p));
    let order = order_keys(&keys, cur.as_deref(), mru);
    let mut by_key: Vec<Option<SwitchEntry>> = out.into_iter().map(Some).collect();
    order.iter().filter_map(|k| keys.iter().position(|x| x == k)).filter_map(|i| by_key[i].take()).collect()
}

pub fn current_project(entries: &[SwitchEntry], machine: &str, cwd: &str) -> Option<(String, String)> {
    let c = dir_key(cwd);
    entries
        .iter()
        .filter(|e| e.machine == machine)
        .filter(|e| {
            let d = dir_key(&e.path);
            !d.is_empty() && (c == d || c.starts_with(&format!("{d}\\")))
        })
        .max_by_key(|e| e.path.len())
        .map(|e| (e.machine.clone(), e.path.clone()))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Esc {
    Cleared,
    Close,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Switcher {
    entries: Vec<SwitchEntry>,
    query: String,
    selected: usize,
}

impl Switcher {
    pub fn new(entries: Vec<SwitchEntry>) -> Switcher {
        Switcher { entries, query: String::new(), selected: 0 }
    }

    pub fn after_current(entries: Vec<SwitchEntry>, has_current: bool) -> Switcher {
        let selected = if has_current && entries.len() > 1 { usize::try_from(mru_start(entries.len().cast_signed() as i64, 1)).unwrap_or(0) } else { 0 };
        Switcher { entries, query: String::new(), selected }
    }

    pub fn total(&self) -> usize {
        self.entries.len()
    }

    pub fn query(&self) -> &str {
        &self.query
    }

    pub fn set_query(&mut self, q: &str) {
        if self.query != q {
            q.clone_into(&mut self.query);
            self.selected = 0;
        }
    }

    pub fn filtered(&self) -> Vec<&SwitchEntry> {
        let q = fold(self.query.trim());
        self.entries.iter().filter(|e| matches(&q, &fold(&format!("{} {}", e.name, e.path)))).collect()
    }

    pub fn selected(&self) -> usize {
        self.selected.min(self.filtered().len().saturating_sub(1))
    }

    pub fn current(&self) -> Option<&SwitchEntry> {
        let list = self.filtered();
        list.get(self.selected.min(list.len().saturating_sub(1))).copied()
    }

    pub fn move_by(&mut self, delta: isize) {
        let n = self.filtered().len();
        if n == 0 {
            return;
        }
        let cur = self.selected().cast_signed();
        self.selected = (cur + delta).clamp(0, n.cast_signed() - 1).cast_unsigned();
    }

    pub fn page(&mut self, down: bool) {
        let d = PAGE.cast_signed();
        self.move_by(if down { d } else { -d });
    }

    pub fn step(&mut self, back: bool) {
        let n = self.filtered().len();
        if n == 0 {
            return;
        }
        let cur = self.selected();
        self.selected = if back { (cur + n - 1) % n } else { (cur + 1) % n };
    }

    pub fn escape(&mut self) -> Esc {
        if self.query.is_empty() {
            Esc::Close
        } else {
            self.query.clear();
            self.selected = 0;
            Esc::Cleared
        }
    }

    pub fn window(&self) -> std::ops::Range<usize> {
        let n = self.filtered().len();
        let start = self.selected().saturating_sub(VISIBLE / 2).min(n.saturating_sub(VISIBLE));
        start..(start + VISIBLE).min(n)
    }

    pub fn empty_kind(&self) -> Option<&'static str> {
        if self.entries.is_empty() {
            Some("switch.none")
        } else if self.filtered().is_empty() {
            Some("switch.noMatch")
        } else {
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(name: &str, open: bool) -> SwitchEntry {
        SwitchEntry { machine: "local".into(), path: format!("/w/{name}"), name: name.into(), branch: None, sessions: 1, needs: 0, open }
    }

    fn many(n: usize) -> Switcher {
        Switcher::new((0..n).map(|i| entry(&format!("proj{i}"), false)).collect())
    }

    #[test]
    fn empty_and_no_match_have_their_own_message() {
        let mut s = Switcher::new(Vec::new());
        assert_eq!(s.empty_kind(), Some("switch.none"));
        assert!(s.current().is_none());
        s.move_by(3);
        s.step(false);
        s.page(true);
        assert_eq!(s.selected(), 0);
        let mut s = many(3);
        assert_eq!(s.empty_kind(), None);
        s.set_query("zzz");
        assert_eq!(s.empty_kind(), Some("switch.noMatch"));
    }

    #[test]
    fn step_wraps_in_both_directions_and_page_clamps() {
        let mut s = many(20);
        s.step(true);
        assert_eq!(s.selected(), 19);
        s.step(false);
        assert_eq!(s.selected(), 0);
        s.page(true);
        s.page(true);
        s.page(true);
        assert_eq!(s.selected(), 19);
        s.page(false);
        assert_eq!(s.selected(), 11);
    }

    #[test]
    fn three_hundred_projects_render_a_bounded_window_that_follows_selection() {
        let mut s = many(300);
        assert_eq!(s.window(), 0..VISIBLE);
        for _ in 0..299 {
            s.move_by(1);
        }
        assert_eq!(s.selected(), 299);
        let w = s.window();
        assert_eq!(w.end, 300);
        assert_eq!(w.len(), VISIBLE);
        s.set_query("proj29");
        assert_eq!(s.filtered().len(), 11);
        assert_eq!(s.selected(), 0);
    }

    #[test]
    fn current_project_is_the_deepest_local_project_containing_the_cwd() {
        let es = vec![entry("a", false), SwitchEntry { path: "/w/a/sub".into(), ..entry("sub", false) }, SwitchEntry { machine: "peer".into(), ..entry("a", false) }];
        assert_eq!(current_project(&es, "local", "/w/a/sub/src"), Some(("local".into(), "/w/a/sub".into())));
        assert_eq!(current_project(&es, "local", "/W/A/"), Some(("local".into(), "/w/a".into())));
        assert_eq!(current_project(&es, "local", "/w/ab"), None);
        assert_eq!(current_project(&es, "local", ""), None);
        assert_eq!(current_project(&[], "local", "/w/a"), None);
    }

    #[test]
    fn after_current_skips_the_current_project_only_when_it_is_first_and_there_is_another() {
        let es = vec![entry("cur", true), entry("b", false), entry("c", false)];
        assert_eq!(Switcher::after_current(es.clone(), true).current().map(|e| e.name.as_str()), Some("b"));
        assert_eq!(Switcher::after_current(es.clone(), false).current().map(|e| e.name.as_str()), Some("cur"));
        assert_eq!(Switcher::after_current(vec![entry("only", true)], true).current().map(|e| e.name.as_str()), Some("only"));
        assert!(Switcher::after_current(Vec::new(), true).current().is_none());
    }

    #[test]
    fn escape_clears_query_first_then_closes() {
        let mut s = many(3);
        s.set_query("proj1");
        assert_eq!(s.escape(), Esc::Cleared);
        assert_eq!(s.query(), "");
        assert_eq!(s.escape(), Esc::Close);
    }

    #[test]
    fn query_is_folded_and_matches_path() {
        let mut s = Switcher::new(vec![entry("Đạo", false), entry("beta", false)]);
        s.set_query("dao");
        assert_eq!(s.current().map(|e| e.name.as_str()), Some("Đạo"));
        s.set_query("/w/bet");
        assert_eq!(s.current().map(|e| e.name.as_str()), Some("beta"));
    }
}
