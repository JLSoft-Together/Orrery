use super::find::{FindError, SearchHits};
use core_vm::devices::inspect::SearchQuery;
use core_vm::search_view::{SearchRow, file_count, search_rows};
use core_vm::todo_view::{Match, TODO_TAGS, TagCounts, TodoMatch, only_tag, tag_counts, todo_matches};
use std::collections::BTreeSet;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SearchOpts {
    pub regex: bool,
    pub case: bool,
    pub word: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Phase {
    #[default]
    Idle,
    Busy,
    Done,
    Failed(FindError),
}

fn toggle(set: &mut BTreeSet<String>, path: &str) {
    if !set.remove(path) {
        set.insert(path.to_owned());
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct SearchModel {
    pub text: String,
    pub opts: SearchOpts,
    pub phase: Phase,
    pub matches: Vec<Match>,
    pub truncated: bool,
    pub collapsed: BTreeSet<String>,
    pub rows: Vec<SearchRow>,
    pub searched: Option<SearchQuery>,
}

impl SearchModel {
    pub fn query(&self) -> Option<SearchQuery> {
        (!self.text.trim().is_empty()).then(|| SearchQuery { q: self.text.clone(), regex: self.opts.regex, case_sensitive: self.opts.case, word: self.opts.word })
    }

    pub fn clear(&mut self) {
        self.phase = Phase::Idle;
        self.matches.clear();
        self.truncated = false;
        self.collapsed.clear();
        self.rows.clear();
        self.searched = None;
    }

    pub fn begin(&mut self) {
        self.phase = Phase::Busy;
    }

    pub fn finish(&mut self, res: Result<SearchHits, FindError>, q: SearchQuery) {
        match res {
            Ok(hits) => {
                self.matches = hits.matches;
                self.truncated = hits.truncated;
                self.collapsed.clear();
                self.searched = Some(q);
                self.phase = Phase::Done;
                self.rebuild();
            }
            Err(FindError::Cancelled) => {}
            Err(e) => {
                self.matches.clear();
                self.truncated = false;
                self.rows.clear();
                self.searched = None;
                self.phase = Phase::Failed(e);
            }
        }
    }

    pub fn toggle_file(&mut self, path: &str) {
        toggle(&mut self.collapsed, path);
        self.rebuild();
    }

    pub fn rebuild(&mut self) {
        self.rows = search_rows(&self.matches, &self.collapsed);
    }

    pub fn summary(&self) -> (usize, usize) {
        (self.matches.len(), file_count(&self.matches))
    }
}

pub fn todo_query() -> SearchQuery {
    SearchQuery { q: TODO_TAGS.join("|"), regex: true, case_sensitive: true, word: true }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct TodoModel {
    pub phase: Phase,
    pub items: Vec<TodoMatch>,
    pub truncated: bool,
    pub tag: Option<String>,
    pub collapsed: BTreeSet<String>,
    pub shown: Vec<TodoMatch>,
    pub rows: Vec<SearchRow>,
}

impl TodoModel {
    pub fn begin(&mut self) {
        self.phase = Phase::Busy;
    }

    pub fn finish(&mut self, res: Result<SearchHits, FindError>) {
        match res {
            Ok(hits) => {
                self.items = todo_matches(&hits.matches);
                self.truncated = hits.truncated;
                self.phase = Phase::Done;
                self.rebuild();
            }
            Err(FindError::Cancelled) => {}
            Err(e) => {
                self.items.clear();
                self.truncated = false;
                self.phase = Phase::Failed(e);
                self.rebuild();
            }
        }
    }

    pub fn counts(&self) -> TagCounts {
        tag_counts(&self.items)
    }

    pub fn count_of(&self, tag: &str) -> usize {
        let c = self.counts();
        match tag {
            "TODO" => c.todo,
            "FIXME" => c.fixme,
            "HACK" => c.hack,
            "XXX" => c.xxx,
            _ => 0,
        }
    }

    pub fn pick_tag(&mut self, tag: Option<&str>) {
        self.tag = match (tag, self.tag.as_deref()) {
            (Some(t), Some(cur)) if t == cur => None,
            (Some(t), _) => Some(t.to_owned()),
            (None, _) => None,
        };
        self.rebuild();
    }

    pub fn toggle_file(&mut self, path: &str) {
        toggle(&mut self.collapsed, path);
        self.rebuild();
    }

    pub fn rebuild(&mut self) {
        self.shown = only_tag(&self.items, self.tag.as_deref());
        let flat: Vec<Match> = self.shown.iter().map(|m| Match { path: m.path.clone(), line: m.line, col: m.col, text: m.text.clone() }).collect();
        self.rows = search_rows(&flat, &self.collapsed);
    }

    pub fn summary(&self) -> (usize, usize) {
        let flat: Vec<Match> = self.shown.iter().map(|m| Match { path: m.path.clone(), line: m.line, col: m.col, text: m.text.clone() }).collect();
        (self.shown.len(), file_count(&flat))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn m(path: &str, line: f64, text: &str) -> Match {
        Match { path: path.to_owned(), line, col: 1.0, text: text.to_owned() }
    }

    fn hits(list: Vec<Match>, truncated: bool) -> SearchHits {
        SearchHits { matches: list, truncated }
    }

    #[test]
    fn empty_text_has_no_query_and_options_flow_into_it() {
        let mut s = SearchModel::default();
        assert_eq!(s.query(), None);
        s.text = "  ".into();
        assert_eq!(s.query(), None);
        s.text = "foo".into();
        s.opts = SearchOpts { regex: true, case: true, word: false };
        assert_eq!(s.query(), Some(SearchQuery { q: "foo".into(), regex: true, case_sensitive: true, word: false }));
    }

    #[test]
    fn results_group_by_file_and_collapse_per_file() {
        let mut s = SearchModel::default();
        s.begin();
        assert_eq!(s.phase, Phase::Busy);
        let q = SearchQuery { q: "x".into(), regex: false, case_sensitive: false, word: false };
        s.finish(Ok(hits(vec![m("a.rs", 1.0, "x"), m("a.rs", 2.0, "x"), m("b.rs", 1.0, "x")], false)), q);
        assert_eq!((s.phase, s.summary(), s.rows.len()), (Phase::Done, (3, 2), 5));
        s.toggle_file("a.rs");
        assert_eq!(s.rows.len(), 3);
        s.toggle_file("a.rs");
        assert_eq!(s.rows.len(), 5);
    }

    #[test]
    fn errors_clear_results_and_cancel_is_ignored() {
        let mut s = SearchModel::default();
        let q = SearchQuery { q: "x".into(), regex: false, case_sensitive: false, word: false };
        s.finish(Ok(hits(vec![m("a.rs", 1.0, "x")], true)), q.clone());
        assert!(s.truncated);
        s.begin();
        s.finish(Err(FindError::Cancelled), q.clone());
        assert_eq!(s.phase, Phase::Busy);
        s.finish(Err(FindError::BadQuery), q);
        assert_eq!((s.phase, s.matches.len(), s.rows.len(), s.truncated), (Phase::Failed(FindError::BadQuery), 0, 0, false));
        s.clear();
        assert_eq!(s.phase, Phase::Idle);
    }

    #[test]
    fn todo_tags_count_filter_toggle_and_drop_unreadable_hits() {
        let mut t = TodoModel::default();
        t.finish(Ok(hits(
            vec![m("a.rs", 1.0, "// TODO a"), m("a.rs", 2.0, "// FIXME b"), m("b.rs", 3.0, "// TODO c"), m("b.rs", 4.0, "nothing here")],
            false,
        )));
        assert_eq!((t.items.len(), t.count_of("TODO"), t.count_of("FIXME"), t.count_of("HACK")), (3, 2, 1, 0));
        assert_eq!((t.summary(), t.rows.len()), ((3, 2), 5));
        t.pick_tag(Some("TODO"));
        assert_eq!((t.summary(), t.rows.len()), ((2, 2), 4));
        t.pick_tag(Some("TODO"));
        assert_eq!(t.tag, None);
        t.pick_tag(Some("FIXME"));
        t.pick_tag(None);
        assert_eq!(t.summary().0, 3);
        t.toggle_file("a.rs");
        assert_eq!(t.rows.len(), 3);
    }

    #[test]
    fn the_todo_query_is_the_whole_word_case_sensitive_regex_of_all_tags() {
        let q = todo_query();
        assert_eq!((q.q.as_str(), q.regex, q.case_sensitive, q.word), ("TODO|FIXME|HACK|XXX", true, true, true));
    }

    #[test]
    fn a_failed_scan_shows_the_error_with_no_items() {
        let mut t = TodoModel::default();
        t.finish(Err(FindError::NotRepo));
        assert_eq!((t.phase, t.items.len(), t.rows.len()), (Phase::Failed(FindError::NotRepo), 0, 0));
    }
}
