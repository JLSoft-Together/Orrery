use super::git::GitWorktree;
use std::collections::{BTreeMap, HashSet};
use std::time::{Duration, Instant};

pub const REFRESH_MIN: Duration = Duration::from_secs(5);

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WorktreeEntry {
    pub path: String,
    pub main: String,
    pub branch: Option<String>,
}

impl WorktreeEntry {
    pub fn linked(&self) -> bool {
        self.path != self.main
    }
}

fn norm(p: &str) -> &str {
    if p.len() > 1 { p.trim_end_matches(['/', '\\']) } else { p }
}

fn native(p: &str) -> String {
    let p = norm(p);
    if p.as_bytes().get(1) == Some(&b':') { p.replace('/', "\\") } else { p.to_owned() }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct WorktreeTable {
    entries: BTreeMap<String, WorktreeEntry>,
}

impl WorktreeTable {
    pub fn entries_from(list: &[GitWorktree]) -> Vec<WorktreeEntry> {
        let Some(main) = list.iter().find(|w| !w.bare).or(list.first()) else { return Vec::new() };
        let main = native(&main.path);
        list.iter().filter(|w| !w.bare).map(|w| WorktreeEntry { path: native(&w.path), main: main.clone(), branch: w.branch.clone() }).collect()
    }

    pub fn merge(&mut self, list: Vec<WorktreeEntry>) -> bool {
        let Some(main) = list.first().map(|e| e.main.clone()) else { return false };
        let before = self.entries.clone();
        self.entries.retain(|_, e| e.main != main);
        for e in list {
            self.entries.insert(e.path.clone(), e);
        }
        before != self.entries
    }

    pub fn lookup(&self, cwd: &str) -> Option<&WorktreeEntry> {
        let mut path = norm(cwd);
        loop {
            if let Some(hit) = self.entries.get(path) {
                return Some(hit);
            }
            let cut = path.rfind(['/', '\\'])?;
            if cut == 0 {
                return None;
            }
            path = &path[..cut];
        }
    }

    pub fn of_main(&self, main: &str) -> Vec<&WorktreeEntry> {
        let main = norm(main);
        self.entries.values().filter(|e| e.main == main).collect()
    }

    pub fn mains(&self) -> HashSet<String> {
        self.entries.values().map(|e| e.main.clone()).collect()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
}

#[derive(Debug, Default)]
pub struct WorktreeIndex {
    pub table: WorktreeTable,
    asked: HashSet<String>,
    in_flight: HashSet<String>,
    last_refresh: Option<Instant>,
}

impl WorktreeIndex {
    pub fn ensure<'a>(&mut self, cwds: impl IntoIterator<Item = &'a str>) -> Vec<String> {
        let mut out = Vec::new();
        for c in cwds {
            let c = norm(c);
            if c.is_empty() || self.table.lookup(c).is_some() || self.asked.contains(c) {
                continue;
            }
            self.asked.insert(c.to_owned());
            out.push(c.to_owned());
        }
        self.claim(out)
    }

    pub fn refresh(&mut self, now: Instant) -> Vec<String> {
        if self.last_refresh.is_some_and(|t| now.duration_since(t) < REFRESH_MIN) {
            return Vec::new();
        }
        self.last_refresh = Some(now);
        let table = &self.table;
        self.asked.retain(|c| table.lookup(c).is_some());
        let mains: Vec<String> = self.table.mains().into_iter().collect();
        self.claim(mains)
    }

    fn claim(&mut self, cwds: Vec<String>) -> Vec<String> {
        cwds.into_iter().filter(|c| self.in_flight.insert(c.clone())).collect()
    }

    pub fn apply(&mut self, cwd: &str, list: &[GitWorktree]) -> bool {
        self.in_flight.remove(cwd);
        self.table.merge(WorktreeTable::entries_from(list))
    }

    pub fn busy(&self) -> bool {
        !self.in_flight.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn wt(path: &str, branch: &str) -> GitWorktree {
        GitWorktree { path: path.into(), branch: Some(branch.into()), ..Default::default() }
    }

    #[test]
    fn lookup_walks_up_to_worktree_root() {
        let mut t = WorktreeTable::default();
        assert!(t.merge(WorktreeTable::entries_from(&[wt("/r/app", "main"), wt("/r/app-wt/feat", "feat/x")])));
        let e = t.lookup("/r/app-wt/feat/src/ui").expect("hit");
        assert_eq!((e.main.as_str(), e.branch.as_deref(), e.linked()), ("/r/app", Some("feat/x"), true));
        assert!(!t.lookup("/r/app/").expect("main").linked());
        assert!(t.lookup("/r/other").is_none());
        assert!(!t.merge(WorktreeTable::entries_from(&[wt("/r/app", "main"), wt("/r/app-wt/feat", "feat/x")])));
        assert!(t.merge(WorktreeTable::entries_from(&[wt("/r/app", "main")])));
        assert!(t.lookup("/r/app-wt/feat").is_none());
        assert_eq!(t.of_main("/r/app").len(), 1);
    }

    #[test]
    fn git_forward_slashes_match_a_windows_cwd() {
        let mut t = WorktreeTable::default();
        t.merge(WorktreeTable::entries_from(&[wt("D:/Code/Orrery", "master"), wt("D:/Code/Orrery-wt/fix", "fix")]));
        let main = t.lookup("D:\\Code\\Orrery\\apps").expect("main");
        assert_eq!((main.path.as_str(), main.branch.as_deref()), ("D:\\Code\\Orrery", Some("master")));
        let linked = t.lookup("D:\\Code\\Orrery-wt\\fix").expect("linked");
        assert_eq!((linked.main.as_str(), linked.linked()), ("D:\\Code\\Orrery", true));
        assert_eq!(t.of_main("D:\\Code\\Orrery").len(), 2);
    }

    #[test]
    fn index_asks_once_and_refresh_is_rate_limited() {
        let mut ix = WorktreeIndex::default();
        assert_eq!(ix.ensure(["/r/app", "/r/app", ""]), ["/r/app"]);
        assert!(ix.ensure(["/r/app"]).is_empty());
        assert!(ix.busy());
        assert!(ix.apply("/r/app", &[wt("/r/app", "main"), wt("/r/app-wt/b", "b")]));
        assert!(!ix.busy());
        assert!(ix.ensure(["/r/app-wt/b/src"]).is_empty());
        let t0 = Instant::now();
        assert_eq!(ix.refresh(t0), ["/r/app"]);
        ix.apply("/r/app", &[wt("/r/app", "main")]);
        assert!(ix.refresh(t0 + Duration::from_secs(1)).is_empty());
        assert_eq!(ix.refresh(t0 + REFRESH_MIN), ["/r/app"]);
    }
}
