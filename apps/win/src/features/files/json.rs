use core_vm::json_tree::{CHILD_PAGE, FlattenOptions, TreeRow, flatten_tree, paths_to_depth};
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};
use std::rc::Rc;

pub const OPEN_ALL_DEPTH: usize = 64;
pub const MORE_STEP: usize = 1000;

pub struct JsonDoc {
    root: Rc<Value>,
    expanded: BTreeSet<String>,
    shown: BTreeMap<String, usize>,
    filter: String,
    rows: Rc<Vec<TreeRow>>,
    truncated: bool,
    pub selected: usize,
}

impl JsonDoc {
    pub fn new(root: Value, restore: Option<BTreeSet<String>>) -> JsonDoc {
        let expanded = restore.unwrap_or_else(|| BTreeSet::from([String::new()]));
        let mut d = JsonDoc { root: Rc::new(root), expanded, shown: BTreeMap::new(), filter: String::new(), rows: Rc::new(Vec::new()), truncated: false, selected: 0 };
        d.rebuild();
        d
    }

    fn rebuild(&mut self) {
        let opts = FlattenOptions { expanded: self.expanded.clone(), filter: (!self.filter.is_empty()).then(|| self.filter.clone()), shown: self.shown.clone(), limit: None };
        let flat = flatten_tree(&self.root, &opts);
        self.truncated = flat.truncated;
        self.rows = Rc::new(flat.rows);
        self.selected = self.selected.min(self.rows.len().saturating_sub(1));
    }

    pub fn rows(&self) -> &Rc<Vec<TreeRow>> {
        &self.rows
    }

    pub fn truncated(&self) -> bool {
        self.truncated
    }

    pub fn expanded(&self) -> BTreeSet<String> {
        self.expanded.clone()
    }

    pub fn no_match(&self) -> bool {
        !self.filter.trim().is_empty() && !self.rows.iter().any(|r| r.hit)
    }

    pub fn set_filter(&mut self, q: &str) -> bool {
        if self.filter == q {
            return false;
        }
        q.clone_into(&mut self.filter);
        self.rebuild();
        true
    }

    pub fn activate(&mut self, ix: usize) -> bool {
        let Some(row) = self.rows.get(ix).cloned() else { return false };
        self.selected = ix;
        if row.kind == "more" {
            let base = row.path.trim_end_matches("#more").to_owned();
            let cur = self.shown.get(&base).copied().unwrap_or(CHILD_PAGE);
            self.shown.insert(base, cur + MORE_STEP);
        } else if row.size > 0 {
            if !self.expanded.remove(&row.path) {
                self.expanded.insert(row.path);
            }
        } else {
            return false;
        }
        self.rebuild();
        true
    }

    pub fn set_open(&mut self, ix: usize, open: bool) -> bool {
        let Some(row) = self.rows.get(ix).cloned() else { return false };
        if row.kind == "more" || row.size == 0 || row.expanded == open {
            return false;
        }
        if open {
            self.expanded.insert(row.path);
        } else {
            self.expanded.remove(&row.path);
        }
        self.rebuild();
        true
    }

    pub fn expand_all(&mut self) {
        self.expanded = paths_to_depth(&self.root, OPEN_ALL_DEPTH, None);
        self.expanded.insert(String::new());
        self.rebuild();
    }

    pub fn collapse_all(&mut self) {
        self.expanded = BTreeSet::from([String::new()]);
        self.rebuild();
    }

    pub fn select_by(&mut self, delta: isize) -> bool {
        let last = self.rows.len().saturating_sub(1);
        let next = self.selected.saturating_add_signed(delta).min(last);
        let moved = next != self.selected;
        self.selected = next;
        moved
    }

    pub fn parent_of(&self, ix: usize) -> Option<usize> {
        let depth = self.rows.get(ix)?.depth;
        (0..ix).rev().find(|i| self.rows[*i].depth + 1 == depth)
    }

    pub fn copy_path(&self, ix: usize) -> Option<String> {
        self.rows.get(ix).filter(|r| r.kind != "more" && !r.path.is_empty()).map(|r| r.path.clone())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn at(d: &JsonDoc, path: &str) -> usize {
        d.rows().iter().position(|r| r.path == path).expect("row")
    }

    fn sample() -> Value {
        json!({"name": "orrery", "tags": ["a", "b"], "deep": {"inner": {"k": 1}}, "n": null})
    }

    #[test]
    fn a_new_file_opens_the_first_level_only() {
        let d = JsonDoc::new(sample(), None);
        let mut paths: Vec<&str> = d.rows().iter().map(|r| r.path.as_str()).collect();
        paths.sort_unstable();
        assert_eq!(paths, ["", "deep", "n", "name", "tags"]);
        assert_eq!(d.rows()[0].preview, "{4}");
        assert_eq!(d.rows()[at(&d, "tags")].preview, "[2]");
    }

    #[test]
    fn activate_toggles_containers_and_ignores_leaves() {
        let mut d = JsonDoc::new(sample(), None);
        let tags = at(&d, "tags");
        assert!(d.activate(tags));
        assert!(d.rows().iter().any(|r| r.path == "tags[1]"));
        assert!(d.activate(tags));
        assert!(!d.rows().iter().any(|r| r.path == "tags[1]"));
        assert!(!d.activate(at(&d, "name")));
        assert!(!d.activate(99));
    }

    #[test]
    fn expand_all_and_collapse_all() {
        let mut d = JsonDoc::new(sample(), None);
        d.expand_all();
        assert!(d.rows().iter().any(|r| r.path == "deep.inner.k"));
        d.collapse_all();
        assert_eq!(d.rows().len(), 5);
    }

    #[test]
    fn filter_opens_ancestors_marks_hits_and_reports_no_match() {
        let mut d = JsonDoc::new(sample(), None);
        assert!(d.set_filter("inner"));
        assert!(d.rows().iter().any(|r| r.path == "deep.inner" && r.hit));
        assert!(!d.no_match());
        assert!(!d.set_filter("inner"));
        d.set_filter("zzz");
        assert!(d.no_match());
        d.set_filter("");
        assert!(!d.no_match());
    }

    #[test]
    fn containers_page_at_200_and_more_adds_1000() {
        let big: Vec<Value> = (0..1500).map(Value::from).collect();
        let mut d = JsonDoc::new(Value::Array(big), None);
        assert_eq!(d.rows().len(), 1 + CHILD_PAGE + 1);
        let more = d.rows().len() - 1;
        assert_eq!(d.rows()[more].kind, "more");
        assert!(d.activate(more));
        assert_eq!(d.rows().len(), 1 + CHILD_PAGE + MORE_STEP + 1);
        let more = d.rows().len() - 1;
        assert!(d.activate(more));
        assert_eq!(d.rows().len(), 1 + 1500);
    }

    #[test]
    fn rows_are_capped_at_3000_and_flagged() {
        let obj: serde_json::Map<String, Value> = (0..40).map(|i| (format!("k{i}"), Value::Array((0..200).map(Value::from).collect()))).collect();
        let mut d = JsonDoc::new(Value::Object(obj), None);
        d.expand_all();
        assert_eq!(d.rows().len(), core_vm::json_tree::ROW_LIMIT);
        assert!(d.truncated());
    }

    #[test]
    fn expanded_state_can_be_restored_for_the_same_file() {
        let mut d = JsonDoc::new(sample(), None);
        let tags = at(&d, "tags");
        d.activate(tags);
        let saved = d.expanded();
        let again = JsonDoc::new(sample(), Some(saved));
        assert!(again.rows().iter().any(|r| r.path == "tags[0]"));
    }

    #[test]
    fn keys_move_open_close_and_copy_paths() {
        let mut d = JsonDoc::new(sample(), None);
        let tags = at(&d, "tags");
        d.select_by(isize::try_from(tags).expect("ix"));
        assert_eq!(d.selected, tags);
        assert!(d.set_open(tags, true));
        assert!(!d.set_open(tags, true));
        d.select_by(1);
        assert_eq!(d.copy_path(d.selected).as_deref(), Some("tags[0]"));
        assert_eq!(d.parent_of(d.selected), Some(tags));
        assert!(d.set_open(tags, false));
        assert_eq!(d.copy_path(0), None);
        assert!(d.select_by(-100));
        assert_eq!(d.selected, 0);
    }
}
