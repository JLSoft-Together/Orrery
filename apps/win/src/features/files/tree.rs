use crate::vm::doc_links::{below, under_root};
use crate::vm::files::FileEntry;
use std::collections::{HashMap, HashSet};
use std::ops::Range;

pub const MAX_ROWS: usize = 20_000;
pub const MAX_MATCHES: usize = 5000;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TreeRow {
    pub entry: FileEntry,
    pub depth: u8,
    pub expanded: bool,
    pub loading: bool,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct FileTree {
    pub root: String,
    pub children: HashMap<String, Vec<FileEntry>>,
    pub expanded: HashSet<String>,
    pub loading: HashSet<String>,
}

impl FileTree {
    pub fn new(root: &str) -> FileTree {
        FileTree { root: root.to_owned(), ..Default::default() }
    }

    pub fn rows(&self) -> Vec<TreeRow> {
        let mut out = Vec::new();
        self.walk(&self.root, 0, &mut out);
        out
    }

    fn walk(&self, dir: &str, depth: u8, out: &mut Vec<TreeRow>) {
        for e in self.children.get(dir).into_iter().flatten() {
            if out.len() >= MAX_ROWS {
                return;
            }
            let open = e.is_dir && self.expanded.contains(&e.path);
            out.push(TreeRow { entry: e.clone(), depth, expanded: open, loading: self.loading.contains(&e.path) });
            if open {
                self.walk(&e.path, depth.saturating_add(1), out);
            }
        }
    }

    pub fn ancestors(&self, path: &str) -> Vec<String> {
        let Some(rest) = below(&self.root, path) else { return Vec::new() };
        let segs: Vec<&str> = rest.split(['/', '\\']).filter(|s| !s.is_empty()).collect();
        (1..segs.len()).map(|n| under_root(&self.root, &segs[..n])).collect()
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TextMatch {
    pub line: usize,
    pub range: Range<usize>,
}

pub fn split_lines(text: &str) -> Vec<String> {
    text.split('\n').map(|l| l.strip_suffix('\r').unwrap_or(l).to_owned()).collect()
}

pub fn find(query: &str, lines: &[String]) -> Vec<TextMatch> {
    if query.is_empty() {
        return Vec::new();
    }
    let q = query.to_lowercase();
    let mut out = Vec::new();
    for (i, line) in lines.iter().enumerate() {
        let hay = line.to_lowercase();
        if hay.len() != line.len() {
            continue;
        }
        let mut from = 0;
        while let Some(at) = hay[from..].find(&q) {
            let start = from + at;
            out.push(TextMatch { line: i, range: start..start + q.len() });
            if out.len() >= MAX_MATCHES {
                return out;
            }
            from = start + q.len().max(1);
        }
    }
    out
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct FindCursor {
    pub matches: Vec<TextMatch>,
    pub at: usize,
}

impl FindCursor {
    pub fn set(&mut self, m: Vec<TextMatch>, near_line: usize) {
        self.at = m.iter().position(|x| x.line >= near_line).unwrap_or(0);
        self.matches = m;
    }

    pub fn step(&mut self, forward: bool) -> Option<&TextMatch> {
        let n = self.matches.len();
        if n == 0 {
            return None;
        }
        self.at = if forward { (self.at + 1) % n } else { (self.at + n - 1) % n };
        self.matches.get(self.at)
    }

    pub fn current(&self) -> Option<&TextMatch> {
        self.matches.get(self.at)
    }

    pub fn on_line(&self, line: usize) -> Vec<Range<usize>> {
        let start = self.matches.partition_point(|m| m.line < line);
        self.matches[start..].iter().take_while(|m| m.line == line).map(|m| m.range.clone()).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn e(path: &str, dir: bool) -> FileEntry {
        FileEntry { name: path.rsplit('/').next().unwrap_or(path).into(), path: path.into(), is_dir: dir, size: None }
    }

    #[test]
    fn rows_follow_expansion() {
        let mut t = FileTree::new("/r");
        t.children.insert("/r".into(), vec![e("/r/src", true), e("/r/a.rs", false)]);
        t.children.insert("/r/src".into(), vec![e("/r/src/b.rs", false)]);
        assert_eq!(t.rows().len(), 2);
        t.expanded.insert("/r/src".into());
        let rows = t.rows();
        assert_eq!(rows.len(), 3);
        assert_eq!((rows[1].entry.path.as_str(), rows[1].depth), ("/r/src/b.rs", 1));
        let src = crate::vm::files::join("/r", "src");
        assert_eq!(t.ancestors("/r/src/ui/x.rs"), [src.clone(), crate::vm::files::join(&src, "ui")]);
        assert!(t.ancestors("/r/a.rs").is_empty());
    }

    #[test]
    fn find_is_case_insensitive_and_steps() {
        let lines = split_lines("Fold fold\r\nnone\nFOLD");
        let m = find("fold", &lines);
        assert_eq!(m.len(), 3);
        assert_eq!(m[1].range, 5..9);
        let mut c = FindCursor::default();
        c.set(m, 1);
        assert_eq!(c.current().map(|m| m.line), Some(2));
        assert_eq!(c.step(true).map(|m| m.line), Some(0));
        assert_eq!(c.step(false).map(|m| m.line), Some(2));
        assert_eq!(c.on_line(0), [0..4, 5..9]);
        assert!(find("", &lines).is_empty());
    }
}
