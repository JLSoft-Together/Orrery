use std::collections::{BTreeSet, HashMap};

use super::blocks::{view_blocks, Block, BlockType};
use super::fold::{fold_rows, FoldSegment, SegKind};
use super::model::{DiffFile, DiffLine, LineType};
use super::opts::DiffHighlight;
use super::word::{word_diff, WordMark, WordMode};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InlineKind {
    Gap,
    Fold,
    Ctx,
    Add,
    Del,
    Note,
}

#[derive(Debug, Clone, PartialEq)]
pub struct InlineItem {
    pub kind: InlineKind,
    pub hunk: usize,
    pub line: usize,
    pub count: usize,
    pub old: Option<i64>,
    pub new: Option<i64>,
    pub text: String,
    pub block: Option<usize>,
    pub first_in_block: bool,
    pub marks: Vec<WordMark>,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct InlineModel {
    pub items: Vec<InlineItem>,
    pub blocks: Vec<Block>,
    pub added: usize,
    pub removed: usize,
    pub hunks: usize,
    pub binary: bool,
}

pub type Marks = HashMap<(usize, usize), Vec<WordMark>>;

fn kind_indices(file: &DiffFile, block: &Block, kind: LineType) -> Vec<usize> {
    file.hunks[block.hunk].lines.iter().enumerate().skip(block.from).take(block.to.saturating_sub(block.from)).filter(|(_, l)| l.kind == kind).map(|(i, _)| i).collect()
}

fn trimmed(text: &str, marks: &[WordMark]) -> Vec<WordMark> {
    let lead: usize = text.chars().take_while(|c| c.is_whitespace()).map(char::len_utf16).sum();
    marks
        .iter()
        .filter_map(|m| {
            let start = m.start.max(lead);
            (start < m.end).then_some(WordMark { start, end: m.end })
        })
        .collect()
}

fn whole(text: &str) -> Vec<WordMark> {
    vec![WordMark { start: 0, end: text.chars().map(char::len_utf16).sum() }]
}

fn put(file: &DiffFile, out: &mut Marks, block: &Block, dels: &[DiffLine], adds: &[DiffLine], mode: WordMode, adds_block: &Block) {
    let del_ix = kind_indices(file, block, LineType::Del);
    let add_ix = kind_indices(file, adds_block, LineType::Add);
    for k in 0..dels.len().max(adds.len()) {
        let (marks_old, marks_new) = match (dels.get(k), adds.get(k)) {
            (Some(d), Some(a)) => match word_diff(std::slice::from_ref(&d.text), std::slice::from_ref(&a.text), mode) {
                Some(w) => (w.old.into_iter().next().unwrap_or_default(), w.new.into_iter().next().unwrap_or_default()),
                None => continue,
            },
            (Some(d), None) => (whole(&d.text), Vec::new()),
            (None, Some(a)) => (Vec::new(), whole(&a.text)),
            (None, None) => continue,
        };
        if let (Some(d), false) = (dels.get(k), marks_old.is_empty()) {
            if let Some(i) = del_ix.get(k) {
                let m = trimmed(&d.text, &marks_old);
                if !m.is_empty() {
                    out.insert((block.hunk, *i), m);
                }
            }
        }
        if let (Some(a), false) = (adds.get(k), marks_new.is_empty()) {
            if let Some(i) = add_ix.get(k) {
                let m = trimmed(&a.text, &marks_new);
                if !m.is_empty() {
                    out.insert((adds_block.hunk, *i), m);
                }
            }
        }
    }
}

pub fn word_marks(file: &DiffFile, blocks: &[Block], highlight: DiffHighlight) -> Marks {
    let mut out = Marks::new();
    if matches!(highlight, DiffHighlight::Lines | DiffHighlight::None) {
        return out;
    }
    let mode = if highlight == DiffHighlight::Chars { WordMode::Chars } else { WordMode::Words };
    for (i, b) in blocks.iter().enumerate() {
        if b.kind == BlockType::Modified {
            put(file, &mut out, b, &b.dels, &b.adds, mode, b);
        }
        if highlight == DiffHighlight::Split && b.kind == BlockType::Deleted {
            if let Some(next) = blocks.get(i + 1).filter(|n| n.kind == BlockType::Added && n.hunk == b.hunk && n.from == b.to) {
                put(file, &mut out, b, &b.dels, &next.adds, mode, next);
            }
        }
    }
    out
}

fn expanded_set(keys: &[String], hunk: usize) -> BTreeSet<usize> {
    let prefix = format!("{hunk}:");
    keys.iter().filter_map(|k| k.strip_prefix(&prefix)).filter_map(|n| n.parse().ok()).collect()
}

fn block_of(blocks: &[Block]) -> HashMap<(usize, usize), (usize, bool)> {
    let mut out = HashMap::new();
    for (bi, b) in blocks.iter().enumerate() {
        for i in b.from..b.to {
            out.insert((b.hunk, i), (bi, i == b.from));
        }
    }
    out
}

fn bare(kind: InlineKind, hunk: usize, line: usize) -> InlineItem {
    InlineItem { kind, hunk, line, count: 0, old: None, new: None, text: String::new(), block: None, first_in_block: false, marks: Vec::new() }
}

pub fn fold_key(hunk: usize, line: usize) -> String {
    format!("{hunk}:{line}")
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct InlineBase {
    pub blocks: Vec<Block>,
    pub marks: Marks,
    pub owner: HashMap<(usize, usize), (usize, bool)>,
}

pub fn inline_base(file: &DiffFile, highlight: DiffHighlight) -> InlineBase {
    let blocks = view_blocks(file, highlight);
    let marks = word_marks(file, &blocks, highlight);
    let owner = block_of(&blocks);
    InlineBase { blocks, marks, owner }
}

pub fn inline_items(file: &DiffFile, base: &InlineBase, collapse: bool, context: usize, expanded: &[String]) -> Vec<InlineItem> {
    let mut items = Vec::new();
    for (hi, h) in file.hunks.iter().enumerate() {
        if hi > 0 {
            items.push(bare(InlineKind::Gap, hi, 0));
        }
        let changed: Vec<bool> = h.lines.iter().map(|l| matches!(l.kind, LineType::Add | LineType::Del)).collect();
        let segments = if collapse && !changed.is_empty() {
            fold_rows(&changed, context, &expanded_set(expanded, hi))
        } else {
            vec![FoldSegment { kind: SegKind::Rows, from: 0, to: changed.len() }]
        };
        for seg in segments {
            if seg.kind == SegKind::Fold {
                let mut it = bare(InlineKind::Fold, hi, seg.from);
                it.count = seg.to - seg.from;
                items.push(it);
                continue;
            }
            for i in seg.from..seg.to {
                let l = &h.lines[i];
                let kind = match l.kind {
                    LineType::Ctx => InlineKind::Ctx,
                    LineType::Add => InlineKind::Add,
                    LineType::Del => InlineKind::Del,
                    LineType::Note => InlineKind::Note,
                };
                let mut it = bare(kind, hi, i);
                it.old = l.old;
                it.new = l.new;
                it.text = l.text.clone();
                if let Some((b, first)) = base.owner.get(&(hi, i)) {
                    it.block = Some(*b);
                    it.first_in_block = *first;
                }
                it.marks = base.marks.get(&(hi, i)).cloned().unwrap_or_default();
                items.push(it);
            }
        }
    }
    items
}

pub fn inline_model(file: &DiffFile, highlight: DiffHighlight, collapse: bool, context: usize, expanded: &[String]) -> InlineModel {
    let base = inline_base(file, highlight);
    let items = inline_items(file, &base, collapse, context, expanded);
    InlineModel { items, blocks: base.blocks, added: file.added.max(0) as usize, removed: file.removed.max(0) as usize, hunks: file.hunks.len(), binary: file.binary }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::diff::parse_unified_diff;

    const TEXT: &str = "diff --git a/a.txt b/a.txt\n--- a/a.txt\n+++ b/a.txt\n@@ -1,8 +1,8 @@\n a\n b\n c\n d\n-old line here\n+new line here\n e\n f\n g\n h\n";

    fn file(t: &str) -> DiffFile {
        parse_unified_diff(t).into_iter().next().unwrap_or_default()
    }

    #[test]
    fn blocks_and_marks() {
        let m = inline_model(&file(TEXT), DiffHighlight::Words, false, 3, &[]);
        assert_eq!(m.blocks.len(), 1);
        assert_eq!((m.added, m.removed, m.hunks), (1, 1, 1));
        let del = m.items.iter().find(|i| i.kind == InlineKind::Del).expect("del");
        assert!(del.first_in_block);
        assert_eq!(del.marks, vec![WordMark { start: 0, end: 3 }]);
        assert_eq!(m.items.iter().filter(|i| i.block == Some(0)).count(), 2);
    }

    #[test]
    fn fold_and_expand() {
        let long: String = (0..20).map(|i| format!(" c{i}\n")).collect();
        let t = format!("--- a/x\n+++ b/x\n@@ -1,21 +1,21 @@\n-a\n+b\n{long}");
        let m = inline_model(&file(&t), DiffHighlight::Lines, true, 3, &[]);
        let fold = m.items.iter().find(|i| i.kind == InlineKind::Fold).expect("fold");
        assert_eq!((fold.line, fold.count), (5, 17));
        let m2 = inline_model(&file(&t), DiffHighlight::Lines, true, 3, &[fold_key(0, 5)]);
        assert!(m2.items.iter().all(|i| i.kind != InlineKind::Fold));
    }

    #[test]
    fn empty_and_binary() {
        let m = inline_model(&DiffFile::default(), DiffHighlight::Words, true, 3, &[]);
        assert!(m.items.is_empty() && m.blocks.is_empty());
        let b = inline_model(&file("diff --git a/x.bin b/x.bin\nBinary files a/x.bin and b/x.bin differ\n"), DiffHighlight::Words, true, 3, &[]);
        assert!(b.items.is_empty());
    }
}
