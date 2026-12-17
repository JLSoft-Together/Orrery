use core_vm::diff::{self, Block, BlockType, DiffFile, DiffHighlight, InlineKind};
use std::ops::Range;

pub const CONTEXT: usize = 3;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DiffKind {
    Ctx,
    Add,
    Del,
    Note,
}

#[derive(Clone, Debug, PartialEq)]
pub struct DiffRowItem {
    pub kind: DiffKind,
    pub hunk: usize,
    pub line: usize,
    pub old: Option<u32>,
    pub new: Option<u32>,
    pub text: String,
    pub marks: Vec<Range<usize>>,
    pub block: Option<usize>,
    pub first_in_block: bool,
    pub src: Option<usize>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum DiffItem {
    Row(DiffRowItem),
    Fold { hunk: usize, line: usize, count: usize },
    Gap { hunk: usize },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BlockSpan {
    pub hunk: usize,
    pub kind: BlockType,
    pub line1: i64,
}

#[derive(Clone, Debug, PartialEq, Default)]
pub struct DiffModel {
    pub items: Vec<DiffItem>,
    pub blocks: Vec<BlockSpan>,
    pub added: usize,
    pub removed: usize,
    pub hunks: usize,
    pub binary: bool,
    pub widest: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct InlineOpts {
    pub highlight: DiffHighlight,
    pub collapse: bool,
    pub context: usize,
    pub hunk_bars: bool,
}

impl Default for InlineOpts {
    fn default() -> Self {
        InlineOpts { highlight: DiffHighlight::Words, collapse: true, context: CONTEXT, hunk_bars: false }
    }
}

pub fn fold_key(hunk: usize, line: usize) -> String {
    diff::fold_key(hunk, line)
}

pub fn trim_cr(s: &str) -> &str {
    s.strip_suffix('\r').unwrap_or(s)
}

pub(super) fn byte_marks(text: &str, marks: &[diff::WordMark]) -> Vec<Range<usize>> {
    if marks.is_empty() {
        return Vec::new();
    }
    let mut units: Vec<(usize, usize)> = Vec::with_capacity(text.len() + 1);
    let mut pos = 0;
    for (b, c) in text.char_indices() {
        units.push((pos, b));
        pos += c.len_utf16();
    }
    units.push((pos, text.len()));
    let at = |u: usize| units.get(units.partition_point(|(p, _)| *p < u)).map_or(text.len(), |(_, b)| *b);
    marks.iter().map(|m| (at(m.start), at(m.end))).filter(|(a, b)| a < b).map(|(a, b)| a..b).collect()
}

pub fn build_text(text: &str, opts: &InlineOpts, expanded: &[String]) -> DiffModel {
    let file = diff::parse_unified_diff(text).into_iter().next().unwrap_or_default();
    build(&file, opts, expanded)
}

pub fn build(file: &DiffFile, opts: &InlineOpts, expanded: &[String]) -> DiffModel {
    let base = diff::inline_base(file, opts.highlight);
    build_cached(file, &base, opts, expanded)
}

pub fn inline_base(file: &DiffFile, opts: &InlineOpts) -> diff::InlineBase {
    diff::inline_base(file, opts.highlight)
}

pub fn build_cached(file: &DiffFile, base: &diff::InlineBase, opts: &InlineOpts, expanded: &[String]) -> DiffModel {
    let raw = diff::inline_items(file, base, opts.collapse, opts.context, expanded);
    let mut items = Vec::with_capacity(raw.len() + 1);
    if opts.hunk_bars && raw.first().is_some_and(|i| i.kind != InlineKind::Gap) {
        items.push(DiffItem::Gap { hunk: 0 });
    }
    for it in raw {
        items.push(match it.kind {
            InlineKind::Gap => DiffItem::Gap { hunk: it.hunk },
            InlineKind::Fold => DiffItem::Fold { hunk: it.hunk, line: it.line, count: it.count },
            k => {
                let text = trim_cr(&it.text).to_owned();
                let marks = byte_marks(&text, &it.marks);
                let kind = match k {
                    InlineKind::Add => DiffKind::Add,
                    InlineKind::Del => DiffKind::Del,
                    InlineKind::Note => DiffKind::Note,
                    _ => DiffKind::Ctx,
                };
                DiffItem::Row(DiffRowItem {
                    kind,
                    hunk: it.hunk,
                    line: it.line,
                    old: it.old.and_then(|n| u32::try_from(n).ok()),
                    new: it.new.and_then(|n| u32::try_from(n).ok()),
                    text,
                    marks,
                    block: it.block,
                    first_in_block: it.first_in_block,
                    src: None,
                })
            }
        });
    }
    let blocks = base.blocks.iter().map(|b: &Block| BlockSpan { hunk: b.hunk, kind: b.kind, line1: b.line1 }).collect();
    let widest = widest_item(&items);
    DiffModel { items, blocks, added: file.added.max(0) as usize, removed: file.removed.max(0) as usize, hunks: file.hunks.len(), binary: file.binary, widest }
}

fn widest_item(items: &[DiffItem]) -> usize {
    items
        .iter()
        .enumerate()
        .max_by_key(|(_, i)| match i {
            DiffItem::Row(r) => r.text.len(),
            _ => 0,
        })
        .map_or(0, |(i, _)| i)
}

impl DiffModel {
    pub fn block_count(&self) -> usize {
        self.blocks.len()
    }

    pub fn rows(&self) -> impl Iterator<Item = &DiffRowItem> {
        self.items.iter().filter_map(|i| if let DiffItem::Row(r) = i { Some(r) } else { None })
    }

    pub fn block_rows(&self, block: usize) -> impl Iterator<Item = &DiffRowItem> {
        self.rows().filter(move |r| r.block == Some(block))
    }

    pub fn scroll_target(&self, block: usize) -> Option<usize> {
        let first = |only_first: bool| {
            self.items.iter().position(|i| matches!(i, DiffItem::Row(r) if r.block == Some(block) && (!only_first || r.first_in_block)))
        };
        first(true).or_else(|| first(false))
    }

    pub fn copy_all(&self) -> String {
        copy_text(self.rows())
    }

    pub fn copy_block(&self, block: usize) -> String {
        copy_text(self.block_rows(block))
    }
}

pub fn copy_text<'a>(rows: impl Iterator<Item = &'a DiffRowItem>) -> String {
    rows.filter(|r| r.kind != DiffKind::Note).map(|r| r.text.as_str()).collect::<Vec<_>>().join("\n")
}

pub fn step_block(current: Option<usize>, count: usize, delta: i32) -> Option<usize> {
    if count == 0 {
        return None;
    }
    let n = count as i64;
    Some(match current {
        None if delta >= 0 => 0,
        None => count - 1,
        Some(c) => (c as i64 + delta as i64).rem_euclid(n) as usize,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn text(long: usize) -> String {
        let ctx: String = (0..long).map(|i| format!(" c{i}\n")).collect();
        format!("diff --git a/a.txt b/a.txt\n--- a/a.txt\n+++ b/a.txt\n@@ -1,{n} +1,{n} @@\n-old word\n+new word\n{ctx}-x\n+y\n", n = long + 3)
    }

    #[test]
    fn rows_carry_blocks_and_byte_marks() {
        let m = build_text(&text(2), &InlineOpts { collapse: false, ..InlineOpts::default() }, &[]);
        assert_eq!(m.block_count(), 2);
        let add = m.rows().find(|r| r.kind == DiffKind::Add).expect("add");
        assert_eq!((add.marks.len(), add.marks[0].start, add.marks[0].end), (1, 0, 3));
        assert_eq!((add.first_in_block, add.new), (false, Some(1)));
        let del = m.rows().find(|r| r.kind == DiffKind::Del).expect("del");
        assert!(del.first_in_block);
        assert_eq!(m.scroll_target(1).map(|i| matches!(&m.items[i], DiffItem::Row(r) if r.text == "x")), Some(true));
        assert_eq!(m.copy_block(1), "x\ny");
    }

    #[test]
    fn marks_convert_utf16_to_bytes() {
        let t = "--- a/u\n+++ b/u\n@@ -1 +1 @@\n-é old\n+é new\n";
        let m = build_text(t, &InlineOpts { collapse: false, ..InlineOpts::default() }, &[]);
        let add = m.rows().find(|r| r.kind == DiffKind::Add).expect("add");
        assert_eq!(add.marks, vec![3..6]);
        assert!(add.text.is_char_boundary(add.marks[0].start));
    }

    #[test]
    fn fold_expand_and_hunk_bar() {
        let opts = InlineOpts { hunk_bars: true, ..InlineOpts::default() };
        let m = build_text(&text(20), &opts, &[]);
        assert_eq!(m.items.first(), Some(&DiffItem::Gap { hunk: 0 }));
        let (hunk, line) = m.items.iter().find_map(|i| if let DiffItem::Fold { hunk, line, .. } = i { Some((*hunk, *line)) } else { None }).expect("fold");
        let open = build_text(&text(20), &opts, &[fold_key(hunk, line)]);
        assert!(open.items.len() > m.items.len());
        assert!(!open.items.iter().any(|i| matches!(i, DiffItem::Fold { .. })));
    }

    #[test]
    fn step_wraps_and_handles_empty() {
        assert_eq!(step_block(None, 0, 1), None);
        assert_eq!(step_block(None, 3, 1), Some(0));
        assert_eq!(step_block(None, 3, -1), Some(2));
        assert_eq!(step_block(Some(2), 3, 1), Some(0));
        assert_eq!(step_block(Some(0), 3, -1), Some(2));
    }

    #[test]
    fn empty_binary_and_crlf() {
        assert!(build_text("", &InlineOpts::default(), &[]).items.is_empty());
        let b = build_text("diff --git a/x.bin b/x.bin\nBinary files a/x.bin and b/x.bin differ\n", &InlineOpts::default(), &[]);
        assert!(b.binary && b.items.is_empty());
        let c = build_text("--- a/c\n+++ b/c\n@@ -1 +1 @@\n-a\r\n+b\r\n", &InlineOpts { collapse: false, ..InlineOpts::default() }, &[]);
        assert!(c.rows().all(|r| !r.text.contains('\r')));
    }

    #[test]
    fn twenty_thousand_lines_build_fast_and_fold() {
        let mut t = String::from("--- a/big\n+++ b/big\n@@ -1,20000 +1,20000 @@\n");
        for i in 0..20_000 {
            if i % 7 == 0 {
                t.push_str(&format!("-old {i}\n+new {i}\n"));
            } else {
                t.push_str(&format!(" ctx {i}\n"));
            }
        }
        let open = build_text(&t, &InlineOpts { collapse: false, ..InlineOpts::default() }, &[]);
        assert!(open.items.len() > 20_000);
        assert!(open.block_count() > 2_800);
        let folded = build_text(&t, &InlineOpts::default(), &[]);
        assert!(folded.items.len() <= open.items.len());
    }
}
