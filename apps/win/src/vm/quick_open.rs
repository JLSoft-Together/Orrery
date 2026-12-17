use core_vm::nav::{RecentFile, push_recent, same_path};
use core_vm::search::fuzzy::{FilterOpts, Run, fuzzy_filter, highlight_runs, parse_quick_open};
use std::collections::{BTreeSet, HashSet};
use std::sync::atomic::{AtomicBool, Ordering};
use std::ops::Range;

pub const QUICK_MAX: usize = 200;
pub const RECENT_MAX: usize = 20;
pub const RECENT_ROOTS: usize = 20;
pub const PAGE: usize = 8;
pub const WINDOW: usize = 10;

#[derive(Clone, Debug, PartialEq)]
pub struct QuickHit {
    pub path: String,
    pub positions: Vec<usize>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct QuickResult {
    pub hits: Vec<QuickHit>,
    pub line: Option<u32>,
    pub recent: usize,
}

pub fn rank(files: &[String], input: &str, recent: &[String]) -> QuickResult {
    let parsed = parse_quick_open(input);
    let opts = FilterOpts { limit: Some(QUICK_MAX), recent: recent.to_vec() };
    let raw = fuzzy_filter(files, &parsed.query, &opts);
    let recent_count = if parsed.query.is_empty() {
        let set: HashSet<&str> = recent.iter().map(String::as_str).collect();
        raw.iter().take_while(|h| set.contains(h.item.as_str())).count()
    } else {
        0
    };
    let hits = raw.into_iter().map(|h| QuickHit { path: h.item, positions: h.positions }).collect();
    QuickResult { hits, line: parsed.line.map(super::find::line_of), recent: recent_count }
}

pub fn rank_unless(files: &[String], input: &str, recent: &[String], cancel: &AtomicBool) -> Option<QuickResult> {
    if cancel.load(Ordering::SeqCst) {
        return None;
    }
    Some(rank(files, input, recent))
}

fn aligned(text: &str) -> bool {
    text.to_lowercase().encode_utf16().count() == text.encode_utf16().count()
}

fn widen(text: &str, positions: &[usize]) -> Vec<usize> {
    let units: Vec<u16> = text.encode_utf16().collect();
    let mut out = BTreeSet::new();
    for &p in positions {
        let Some(&u) = units.get(p) else { continue };
        out.insert(p);
        if (0xDC00..0xE000).contains(&u) && p > 0 {
            out.insert(p - 1);
        }
        if (0xD800..0xDC00).contains(&u) && p + 1 < units.len() {
            out.insert(p + 1);
        }
    }
    out.into_iter().collect()
}

pub fn path_runs(path: &str, positions: &[usize]) -> (Vec<Run>, Vec<Run>) {
    let cut = path.rfind(['/', '\\']).map_or(0, |i| i + 1);
    let (dir, name) = path.split_at(cut);
    let marks = if aligned(path) { widen(path, positions) } else { Vec::new() };
    let cut_units = dir.encode_utf16().count();
    let dir_marks: Vec<usize> = marks.iter().copied().filter(|p| *p < cut_units).collect();
    let name_marks: Vec<usize> = marks.iter().filter(|p| **p >= cut_units).map(|p| p - cut_units).collect();
    (highlight_runs(dir, &dir_marks), highlight_runs(name, &name_marks))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Esc {
    Cleared,
    Close,
}

pub fn escape(query_empty: bool) -> Esc {
    if query_empty { Esc::Close } else { Esc::Cleared }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct QuickList {
    pub result: QuickResult,
    pub selected: usize,
}

impl QuickList {
    pub fn set(&mut self, result: QuickResult) {
        self.result = result;
        self.selected = 0;
    }

    pub fn len(&self) -> usize {
        self.result.hits.len()
    }

    pub fn is_empty(&self) -> bool {
        self.result.hits.is_empty()
    }

    pub fn move_by(&mut self, delta: isize) {
        let n = self.len() as isize;
        if n > 0 {
            self.selected = (self.selected as isize + delta).rem_euclid(n) as usize;
        }
    }

    pub fn current(&self) -> Option<&QuickHit> {
        self.result.hits.get(self.selected)
    }

    pub fn window(&self) -> Range<usize> {
        let n = self.len();
        let start = self.selected.saturating_sub(WINDOW - 1).min(n.saturating_sub(WINDOW));
        start..(start + WINDOW).min(n)
    }
}

pub fn recent_for(list: &[RecentFile], root: &str) -> Vec<String> {
    list.iter().filter(|f| f.cwd.as_deref().is_some_and(|c| same_path(c, root))).take(RECENT_MAX).map(|f| f.path.clone()).collect()
}

pub fn remember(list: &[RecentFile], root: &str, rel: &str, at: f64) -> Vec<RecentFile> {
    let (mine, others): (Vec<RecentFile>, Vec<RecentFile>) = list.iter().cloned().partition(|f| f.cwd.as_deref().is_some_and(|c| same_path(c, root)));
    let mut out = push_recent(&mine, RecentFile { path: rel.to_owned(), cwd: Some(root.to_owned()), at }, RECENT_MAX);
    let mut roots: Vec<&str> = Vec::new();
    for f in &others {
        let Some(c) = f.cwd.as_deref() else { continue };
        if !roots.iter().any(|r| same_path(r, c)) {
            if roots.len() + 1 >= RECENT_ROOTS {
                continue;
            }
            roots.push(c);
        }
        out.push(f.clone());
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn files(list: &[&str]) -> Vec<String> {
        list.iter().map(|s| (*s).to_owned()).collect()
    }

    fn texts(runs: &[Run], hit: bool) -> String {
        runs.iter().filter(|r| r.hit == hit).map(|r| r.text.as_str()).collect()
    }

    #[test]
    fn recent_files_lead_an_empty_query_and_are_counted() {
        let list = files(&["a.rs", "b.rs", "c.rs", "d.rs"]);
        let r = rank(&list, "", &files(&["c.rs", "gone.rs", "b.rs"]));
        let order: Vec<&str> = r.hits.iter().map(|h| h.path.as_str()).collect();
        assert_eq!(order, ["c.rs", "b.rs", "a.rs", "d.rs"]);
        assert_eq!((r.recent, r.line), (2, None));
        assert_eq!(rank(&list, "a", &files(&["c.rs"])).recent, 0);
    }

    #[test]
    fn results_are_capped_at_two_hundred() {
        let list: Vec<String> = (0..500).map(|i| format!("src/file{i}.rs")).collect();
        assert_eq!(rank(&list, "", &[]).hits.len(), QUICK_MAX);
        assert_eq!(rank(&list, "file", &[]).hits.len(), QUICK_MAX);
    }

    #[test]
    fn file_colon_line_jumps_to_the_line() {
        let list = files(&["src/main.rs", "src/lib.rs"]);
        let r = rank(&list, "main:42", &[]);
        assert_eq!((r.line, r.hits.len(), r.hits[0].path.as_str()), (Some(42), 1, "src/main.rs"));
        assert_eq!(rank(&list, "main", &[]).line, None);
        assert_eq!(rank(&list, "main:0", &[]).line, Some(1));
    }

    #[test]
    fn vietnamese_names_highlight_whole_characters_in_dir_and_name() {
        let full = "docs/\u{111}\u{103}ng-nh\u{1ead}p.md";
        let other = "src/vm/t\u{e0}i-li\u{1ec7}u.rs";
        let list = files(&[full, other]);
        let r = rank(&list, "\u{111}\u{103}ng", &[]);
        let hit = &r.hits[0];
        assert_eq!(hit.path, full);
        let (dir, name) = path_runs(&hit.path, &hit.positions);
        assert_eq!(dir.iter().map(|r| r.text.as_str()).collect::<String>(), "docs/");
        assert_eq!(texts(&dir, true), "");
        assert_eq!(name.iter().map(|r| r.text.as_str()).collect::<String>(), "\u{111}\u{103}ng-nh\u{1ead}p.md");
        assert_eq!(texts(&name, true), "\u{111}\u{103}ng");
        let (d2, n2) = path_runs(other, &[7, 8]);
        assert_eq!(d2.iter().map(|r| r.text.as_str()).collect::<String>(), "src/vm/");
        assert_eq!(texts(&n2, true), "t\u{e0}");
    }

    #[test]
    fn surrogate_pairs_are_never_split() {
        let (_, name) = path_runs("a/\u{1F600}x.rs", &[2]);
        assert!(name.iter().all(|r| !r.text.contains('\u{fffd}')));
        assert_eq!(texts(&name, true), "\u{1F600}");
    }

    #[test]
    fn selection_wraps_pages_and_windows() {
        let mut l = QuickList::default();
        l.set(QuickResult { hits: (0..30).map(|i| QuickHit { path: format!("f{i}"), positions: vec![] }).collect(), line: None, recent: 0 });
        l.move_by(-1);
        assert_eq!(l.selected, 29);
        assert_eq!(l.window(), 20..30);
        l.move_by(1);
        assert_eq!((l.selected, l.window()), (0, 0..10));
        l.move_by(PAGE as isize);
        assert_eq!(l.selected, 8);
        l.move_by(PAGE as isize);
        assert_eq!((l.selected, l.window()), (16, 7..17));
        l.move_by(-(PAGE as isize) * 3);
        assert_eq!(l.selected, 22);
        assert!(l.window().contains(&22));
    }

    #[test]
    fn a_cancelled_rank_does_nothing_and_a_live_one_matches_rank() {
        let list = files(&["a.rs", "b.rs"]);
        let flag = AtomicBool::new(true);
        assert_eq!(rank_unless(&list, "a", &[], &flag), None);
        flag.store(false, Ordering::SeqCst);
        assert_eq!(rank_unless(&list, "a", &[], &flag), Some(rank(&list, "a", &[])));
    }

    #[test]
    fn escape_clears_first_then_closes() {
        assert_eq!((escape(false), escape(true)), (Esc::Cleared, Esc::Close));
    }

    #[test]
    fn recent_is_per_root_capped_and_case_insensitive() {
        let mut list: Vec<RecentFile> = Vec::new();
        for i in 0..25 {
            list = remember(&list, "C:\\Work\\App", &format!("f{i}.rs"), f64::from(i));
        }
        list = remember(&list, "c:/work/other", "x.rs", 99.0);
        let mine = recent_for(&list, "c:\\work\\app\\");
        assert_eq!((mine.len(), mine[0].as_str()), (RECENT_MAX, "f24.rs"));
        assert_eq!(recent_for(&list, "c:/work/other"), ["x.rs"]);
        list = remember(&list, "C:/work/APP", "f3.rs", 100.0);
        assert_eq!(recent_for(&list, "C:/work/app")[0], "f3.rs");
        assert_eq!(recent_for(&list, "c:/work/other"), ["x.rs"]);
    }

    #[test]
    fn at_most_twenty_roots_are_remembered() {
        let mut list: Vec<RecentFile> = Vec::new();
        for i in 0..30 {
            list = remember(&list, &format!("/root{i}"), "a.rs", f64::from(i));
        }
        let roots: HashSet<String> = list.iter().filter_map(|f| f.cwd.clone()).collect();
        assert_eq!(roots.len(), RECENT_ROOTS);
        assert!(roots.contains("/root29") && !roots.contains("/root0"));
    }
}
