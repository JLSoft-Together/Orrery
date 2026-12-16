use core_vm::diff::{self, Block, BlockType, DiffFile, DiffHighlight, DiffLine, LineType, SegKind, WordMode};
use std::collections::BTreeSet;

#[derive(Clone, Copy, Debug, PartialEq, Eq, uniffi::Enum)]
pub enum DiffItemKindDto {
    Gap,
    Fold,
    Ctx,
    Add,
    Del,
    Note,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, uniffi::Enum)]
pub enum DiffBlockKindDto {
    Added,
    Deleted,
    Modified,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, uniffi::Record)]
pub struct DiffMarkDto {
    pub start: u32,
    pub end: u32,
}

#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct DiffItemDto {
    pub kind: DiffItemKindDto,
    pub hunk: u32,
    pub line: u32,
    pub count: u32,
    pub old: i64,
    pub new: i64,
    pub text: String,
    pub block: i32,
    pub first_in_block: bool,
    pub marks: Vec<DiffMarkDto>,
}

#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct DiffBlockDto {
    pub hunk: u32,
    pub from: u32,
    pub to: u32,
    pub line1: i64,
    pub line2: i64,
    pub kind: DiffBlockKindDto,
    pub dels: u32,
    pub adds: u32,
}

#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct DiffInlineDto {
    pub items: Vec<DiffItemDto>,
    pub blocks: Vec<DiffBlockDto>,
    pub added: u32,
    pub removed: u32,
    pub hunks: u32,
    pub binary: bool,
}

pub(crate) fn highlight_of(name: &str) -> DiffHighlight {
    match name {
        "lines" => DiffHighlight::Lines,
        "split" => DiffHighlight::Split,
        "chars" => DiffHighlight::Chars,
        "none" => DiffHighlight::None,
        _ => DiffHighlight::Words,
    }
}

pub(crate) fn first_file(text: &str) -> DiffFile {
    diff::parse_unified_diff(text).into_iter().next().unwrap_or_default()
}

pub(crate) fn block_dto(b: &Block) -> DiffBlockDto {
    DiffBlockDto {
        hunk: b.hunk as u32,
        from: b.from as u32,
        to: b.to as u32,
        line1: b.line1,
        line2: b.line2,
        kind: match b.kind {
            BlockType::Added => DiffBlockKindDto::Added,
            BlockType::Deleted => DiffBlockKindDto::Deleted,
            BlockType::Modified => DiffBlockKindDto::Modified,
        },
        dels: b.dels.len() as u32,
        adds: b.adds.len() as u32,
    }
}

pub(crate) type Marks = std::collections::HashMap<(usize, usize), Vec<DiffMarkDto>>;

fn line_index(file: &DiffFile, block: &Block, kind: LineType, nth: usize) -> Option<usize> {
    file.hunks[block.hunk].lines.iter().enumerate().skip(block.from).take(block.to - block.from).filter(|(_, l)| l.kind == kind).nth(nth).map(|(i, _)| i)
}

fn trimmed(text: &str, marks: &[diff::WordMark]) -> Vec<DiffMarkDto> {
    let lead: usize = text.chars().take_while(|c| c.is_whitespace()).map(char::len_utf16).sum();
    marks
        .iter()
        .filter_map(|m| {
            let start = m.start.max(lead);
            (start < m.end).then_some(DiffMarkDto { start: start as u32, end: m.end as u32 })
        })
        .collect()
}

fn whole(text: &str) -> Vec<diff::WordMark> {
    vec![diff::WordMark { start: 0, end: text.chars().map(char::len_utf16).sum() }]
}

fn put(file: &DiffFile, out: &mut Marks, block: &Block, dels: &[DiffLine], adds: &[DiffLine], mode: WordMode, adds_block: &Block) {
    for k in 0..dels.len().max(adds.len()) {
        let (marks_old, marks_new) = match (dels.get(k), adds.get(k)) {
            (Some(d), Some(a)) => match diff::word_diff(&[d.text.clone()], &[a.text.clone()], mode) {
                Some(w) => (w.old.into_iter().next().unwrap_or_default(), w.new.into_iter().next().unwrap_or_default()),
                None => continue,
            },
            (Some(d), None) => (whole(&d.text), Vec::new()),
            (None, Some(a)) => (Vec::new(), whole(&a.text)),
            (None, None) => continue,
        };
        if let (Some(d), false) = (dels.get(k), marks_old.is_empty()) {
            if let Some(i) = line_index(file, block, LineType::Del, k) {
                let m = trimmed(&d.text, &marks_old);
                if !m.is_empty() {
                    out.insert((block.hunk, i), m);
                }
            }
        }
        if let (Some(a), false) = (adds.get(k), marks_new.is_empty()) {
            if let Some(i) = line_index(file, adds_block, LineType::Add, k) {
                let m = trimmed(&a.text, &marks_new);
                if !m.is_empty() {
                    out.insert((adds_block.hunk, i), m);
                }
            }
        }
    }
}

pub(crate) fn word_marks(file: &DiffFile, blocks: &[Block], highlight: DiffHighlight) -> Marks {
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

fn block_of(blocks: &[Block]) -> std::collections::HashMap<(usize, usize), (usize, bool)> {
    let mut out = std::collections::HashMap::new();
    for (bi, b) in blocks.iter().enumerate() {
        for i in b.from..b.to {
            out.insert((b.hunk, i), (bi, i == b.from));
        }
    }
    out
}

fn item(kind: DiffItemKindDto, hunk: usize, line: usize) -> DiffItemDto {
    DiffItemDto { kind, hunk: hunk as u32, line: line as u32, count: 0, old: -1, new: -1, text: String::new(), block: -1, first_in_block: false, marks: Vec::new() }
}

pub(crate) fn inline_model(file: &DiffFile, highlight: DiffHighlight, collapse: bool, context: usize, expanded: &[String]) -> DiffInlineDto {
    let blocks = diff::view_blocks(file, highlight);
    let marks = word_marks(file, &blocks, highlight);
    let owner = block_of(&blocks);
    let mut items = Vec::new();
    for (hi, h) in file.hunks.iter().enumerate() {
        if hi > 0 {
            items.push(item(DiffItemKindDto::Gap, hi, 0));
        }
        let changed: Vec<bool> = h.lines.iter().map(|l| matches!(l.kind, LineType::Add | LineType::Del)).collect();
        let segments = if collapse {
            diff::fold_rows(&changed, context, &expanded_set(expanded, hi))
        } else {
            vec![diff::FoldSegment { kind: SegKind::Rows, from: 0, to: changed.len() }]
        };
        for seg in segments {
            if seg.kind == SegKind::Fold {
                let mut it = item(DiffItemKindDto::Fold, hi, seg.from);
                it.count = (seg.to - seg.from) as u32;
                items.push(it);
                continue;
            }
            for i in seg.from..seg.to {
                let l = &h.lines[i];
                let kind = match l.kind {
                    LineType::Ctx => DiffItemKindDto::Ctx,
                    LineType::Add => DiffItemKindDto::Add,
                    LineType::Del => DiffItemKindDto::Del,
                    LineType::Note => DiffItemKindDto::Note,
                };
                let mut it = item(kind, hi, i);
                it.old = l.old.unwrap_or(-1);
                it.new = l.new.unwrap_or(-1);
                it.text = l.text.clone();
                if let Some((b, first)) = owner.get(&(hi, i)) {
                    it.block = *b as i32;
                    it.first_in_block = *first;
                }
                it.marks = marks.get(&(hi, i)).cloned().unwrap_or_default();
                items.push(it);
            }
        }
    }
    DiffInlineDto {
        items,
        blocks: blocks.iter().map(block_dto).collect(),
        added: file.added as u32,
        removed: file.removed as u32,
        hunks: file.hunks.len() as u32,
        binary: file.binary,
    }
}

#[uniffi::export]
pub fn git_diff_inline(text: String, highlight: String, collapse: bool, context: u32, expanded: Vec<String>) -> DiffInlineDto {
    inline_model(&first_file(&text), highlight_of(&highlight), collapse, context as usize, &expanded)
}

#[uniffi::export]
pub fn git_diff_block_patch(text: String, highlight: String, block: u32, context: u32) -> Option<String> {
    let file = first_file(&text);
    let blocks = diff::view_blocks(&file, highlight_of(&highlight));
    blocks.get(block as usize).map(|b| diff::block_patch(&file, b, context as usize))
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEXT: &str = "diff --git a/a.txt b/a.txt\n--- a/a.txt\n+++ b/a.txt\n@@ -1,8 +1,8 @@\n a\n b\n c\n d\n-old line here\n+new line here\n e\n f\n g\n h\n";

    #[test]
    fn inline_blocks_and_marks() {
        let m = git_diff_inline(TEXT.into(), "words".into(), false, 3, vec![]);
        assert_eq!(m.blocks.len(), 1);
        assert_eq!(m.blocks[0].kind, DiffBlockKindDto::Modified);
        assert_eq!((m.added, m.removed), (1, 1));
        let del = m.items.iter().find(|i| i.kind == DiffItemKindDto::Del).unwrap();
        assert!(del.first_in_block);
        assert_eq!(del.marks, vec![DiffMarkDto { start: 0, end: 3 }]);
        assert_eq!(m.items.iter().filter(|i| i.block == 0).count(), 2);
    }

    #[test]
    fn fold_and_expand() {
        let long: String = (0..20).map(|i| format!(" c{i}\n")).collect();
        let t = format!("--- a/x\n+++ b/x\n@@ -1,21 +1,21 @@\n-a\n+b\n{long}");
        let m = git_diff_inline(t.clone(), "lines".into(), true, 3, vec![]);
        let fold = m.items.iter().find(|i| i.kind == DiffItemKindDto::Fold).unwrap();
        assert_eq!((fold.line, fold.count), (5, 17));
        let m2 = git_diff_inline(t, "lines".into(), true, 3, vec!["0:5".into()]);
        assert!(m2.items.iter().all(|i| i.kind != DiffItemKindDto::Fold));
    }

    #[test]
    fn block_patch_header() {
        let p = git_diff_block_patch(TEXT.into(), "words".into(), 0, 3).unwrap();
        assert!(p.contains("@@ -2,7 +2,7 @@"));
        assert!(git_diff_block_patch(TEXT.into(), "words".into(), 5, 3).is_none());
    }
}
