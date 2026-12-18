use super::find::{FileList, FindError, FindSource, SearchHits, join_rel};
use super::git::GitChangeKind;
use core_vm::devices::inspect::SearchQuery;
use core_vm::search_view::hit_runs;
use core_vm::todo_view::Match;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

pub const SAMPLE_CAP: usize = 2000;

const FILES: [&str; 9] = [
    "Cargo.toml",
    "README.md",
    "src/main.rs",
    "src/lib.rs",
    "src/vm/fold.rs",
    "src/vm/tài-liệu.rs",
    "docs/đăng-nhập.md",
    "docs/guide/setup.md",
    "assets/logo.png",
];

const MARKS: [(&str, GitChangeKind); 5] = [
    ("Cargo.toml", GitChangeKind::Modified),
    ("README.md", GitChangeKind::Untracked),
    ("docs/guide.md", GitChangeKind::Added),
    ("src/fold.rs", GitChangeKind::Modified),
    ("src/prefs.rs", GitChangeKind::Deleted),
];

const CORPUS: [(&str, &str); 3] = [
    ("src/main.rs", "fn main() {\n    // TODO: parse args\n    run();\n}\n// FIXME handle exit codes\n"),
    ("src/vm/tài-liệu.rs", "// HACK đăng nhập tạm\nlet tên = 1;\n// TODO viết lại phần đăng nhập\n"),
    ("docs/đăng-nhập.md", "# Đăng nhập\nXXX chưa có ảnh\nTODO: thêm hình\n"),
];

pub struct SampleFindSource {
    repo: bool,
    flood: usize,
}

impl Default for SampleFindSource {
    fn default() -> Self {
        SampleFindSource { repo: true, flood: 0 }
    }
}

impl SampleFindSource {
    pub fn plain() -> SampleFindSource {
        SampleFindSource { repo: false, flood: 0 }
    }

    pub fn flood(lines: usize) -> SampleFindSource {
        SampleFindSource { repo: true, flood: lines }
    }

    fn corpus(&self) -> Vec<(String, Vec<String>)> {
        let mut out: Vec<(String, Vec<String>)> = CORPUS.iter().map(|(p, t)| ((*p).to_owned(), t.lines().map(str::to_owned).collect())).collect();
        if self.flood > 0 {
            out.push(("src/flood.rs".to_owned(), (0..self.flood).map(|i| format!("let needle_{i} = {i};")).collect()));
        }
        out
    }
}

fn first_hit_col(text: &str, q: &SearchQuery) -> Option<f64> {
    let runs = hit_runs(text, q);
    let mut col = 1usize;
    for r in &runs {
        if r.hit {
            return Some(col as f64);
        }
        col += r.text.chars().count();
    }
    None
}

impl FindSource for SampleFindSource {
    fn files(&self, _: &str) -> Result<FileList, FindError> {
        Ok(FileList { files: FILES.iter().map(|f| (*f).to_owned()).collect(), truncated: false })
    }

    fn search(&self, _: &str, query: &SearchQuery, cancel: Arc<AtomicBool>) -> Result<SearchHits, FindError> {
        if !self.repo {
            return Err(FindError::NotRepo);
        }
        if cancel.load(Ordering::SeqCst) {
            return Err(FindError::Cancelled);
        }
        if query.q.is_empty() {
            return Ok(SearchHits::default());
        }
        if query.regex && query.q.matches('(').count() != query.q.matches(')').count() {
            return Err(FindError::BadQuery);
        }
        let mut matches = Vec::new();
        let mut truncated = false;
        'files: for (path, lines) in self.corpus() {
            for (i, text) in lines.iter().enumerate() {
                let Some(col) = first_hit_col(text, query) else { continue };
                if matches.len() >= SAMPLE_CAP {
                    truncated = true;
                    break 'files;
                }
                matches.push(Match { path: path.clone(), line: (i + 1) as f64, col, text: text.clone() });
            }
        }
        Ok(SearchHits { matches, truncated })
    }

    fn is_repo(&self, _: &str) -> bool {
        self.repo
    }

    fn marks(&self, root: &str) -> Vec<(String, GitChangeKind)> {
        if !self.repo {
            return Vec::new();
        }
        MARKS.iter().map(|(p, k)| (join_rel(root, p), *k)).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn q(text: &str) -> SearchQuery {
        SearchQuery { q: text.to_owned(), regex: false, case_sensitive: false, word: false }
    }

    #[test]
    fn plain_text_search_finds_lines_with_columns() {
        let hits = SampleFindSource::default().search("/r", &q("todo"), Arc::new(AtomicBool::new(false))).expect("hits");
        assert_eq!(hits.matches.len(), 3);
        assert_eq!((hits.matches[0].path.as_str(), hits.matches[0].line, hits.matches[0].col), ("src/main.rs", 2.0, 8.0));
    }

    #[test]
    fn cancel_bad_regex_and_non_repo_are_reported() {
        let s = SampleFindSource::default();
        assert_eq!(s.search("/r", &q("x"), Arc::new(AtomicBool::new(true))), Err(FindError::Cancelled));
        let bad = SearchQuery { regex: true, ..q("(") };
        assert_eq!(s.search("/r", &bad, Arc::new(AtomicBool::new(false))), Err(FindError::BadQuery));
        let plain = SampleFindSource::plain();
        assert!(!plain.is_repo("/r"));
        assert_eq!(plain.search("/r", &q("x"), Arc::new(AtomicBool::new(false))), Err(FindError::NotRepo));
    }

    #[test]
    fn flood_is_cut_at_the_cap() {
        let hits = SampleFindSource::flood(3000).search("/r", &q("needle"), Arc::new(AtomicBool::new(false))).expect("hits");
        assert_eq!((hits.matches.len(), hits.truncated), (SAMPLE_CAP, true));
    }
}
