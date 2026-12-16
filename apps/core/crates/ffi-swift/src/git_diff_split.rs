use crate::git_diff::{block_dto, first_file, highlight_of, word_marks, DiffBlockDto, DiffBlockKindDto, DiffMarkDto};
use core_vm::diff::{self, BlockType, DiffFile, DiffHighlight, Fragment, LineType, Side, SplitOpts, SplitRow};

#[derive(Clone, Copy, Debug, PartialEq, Eq, uniffi::Enum)]
pub enum SplitRowKindDto {
    Ctx,
    Add,
    Del,
    Note,
    Fold,
    Gap,
    Pad,
}

#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct SplitRowDto {
    pub kind: SplitRowKindDto,
    pub text: String,
    pub old: i64,
    pub new: i64,
    pub block: i32,
    pub key: String,
    pub count: u32,
    pub marks: Vec<DiffMarkDto>,
}

#[derive(Clone, Copy, Debug, PartialEq, uniffi::Record)]
pub struct SplitFragDto {
    pub block: u32,
    pub kind: DiffBlockKindDto,
    pub l1_start: u32,
    pub l1_end: u32,
    pub l2_start: u32,
    pub l2_end: u32,
}

#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct DiffSplitDto {
    pub left: Vec<SplitRowDto>,
    pub right: Vec<SplitRowDto>,
    pub frags: Vec<SplitFragDto>,
    pub blocks: Vec<DiffBlockDto>,
    pub added: u32,
    pub removed: u32,
    pub binary: bool,
}

fn kind_dto(k: BlockType) -> DiffBlockKindDto {
    match k {
        BlockType::Added => DiffBlockKindDto::Added,
        BlockType::Deleted => DiffBlockKindDto::Deleted,
        BlockType::Modified => DiffBlockKindDto::Modified,
    }
}

fn kind_of(d: DiffBlockKindDto) -> BlockType {
    match d {
        DiffBlockKindDto::Added => BlockType::Added,
        DiffBlockKindDto::Deleted => BlockType::Deleted,
        DiffBlockKindDto::Modified => BlockType::Modified,
    }
}

fn frag_dto(f: &Fragment) -> SplitFragDto {
    SplitFragDto { block: f.block as u32, kind: kind_dto(f.kind), l1_start: f.l1_start as u32, l1_end: f.l1_end as u32, l2_start: f.l2_start as u32, l2_end: f.l2_end as u32 }
}

fn frag_of(f: &SplitFragDto) -> Fragment {
    Fragment { block: f.block as usize, kind: kind_of(f.kind), l1_start: f.l1_start as usize, l1_end: f.l1_end as usize, l2_start: f.l2_start as usize, l2_end: f.l2_end as usize }
}

fn blank(kind: SplitRowKindDto) -> SplitRowDto {
    SplitRowDto { kind, text: String::new(), old: -1, new: -1, block: -1, key: String::new(), count: 0, marks: Vec::new() }
}

fn nth_index(file: &DiffFile, hunk: usize, from: usize, to: usize, kind: LineType, nth: usize) -> Option<usize> {
    file.hunks[hunk].lines.iter().enumerate().skip(from).take(to - from).filter(|(_, l)| l.kind == kind).nth(nth).map(|(i, _)| i)
}

fn rows_dto(file: &DiffFile, blocks: &[diff::Block], rows: &[SplitRow], marks: &crate::git_diff::Marks) -> Vec<SplitRowDto> {
    let mut seen: std::collections::HashMap<(usize, bool), usize> = std::collections::HashMap::new();
    rows.iter()
        .map(|r| match r {
            SplitRow::Gap => blank(SplitRowKindDto::Gap),
            SplitRow::Pad { block } => SplitRowDto { block: *block as i32, ..blank(SplitRowKindDto::Pad) },
            SplitRow::Note { text } => SplitRowDto { text: text.clone(), ..blank(SplitRowKindDto::Note) },
            SplitRow::Fold { key, count } => SplitRowDto { key: key.clone(), count: *count as u32, ..blank(SplitRowKindDto::Fold) },
            SplitRow::Line { line, block } => {
                let kind = match line.kind {
                    LineType::Add => SplitRowKindDto::Add,
                    LineType::Del => SplitRowKindDto::Del,
                    _ => SplitRowKindDto::Ctx,
                };
                let mut out = SplitRowDto { text: line.text.clone(), old: line.old.unwrap_or(-1), new: line.new.unwrap_or(-1), block: block.map_or(-1, |b| b as i32), ..blank(kind) };
                if let (Some(bi), true) = (block, matches!(kind, SplitRowKindDto::Add | SplitRowKindDto::Del)) {
                    let del = kind == SplitRowKindDto::Del;
                    let n = seen.entry((*bi, del)).or_insert(0);
                    let b = &blocks[*bi];
                    let lt = if del { LineType::Del } else { LineType::Add };
                    if let Some(i) = nth_index(file, b.hunk, b.from, b.to, lt, *n) {
                        out.marks = marks.get(&(b.hunk, i)).cloned().unwrap_or_default();
                    }
                    *n += 1;
                }
                out
            }
        })
        .collect()
}

pub(crate) fn split_dto(file: &DiffFile, highlight: DiffHighlight, collapse: bool, context: usize, expanded: Vec<String>, align: bool) -> DiffSplitDto {
    let blocks = diff::view_blocks(file, highlight);
    let marks = word_marks(file, &blocks, highlight);
    let m = diff::split_model(file, &blocks, &SplitOpts { collapse, context, expanded, align });
    DiffSplitDto {
        left: rows_dto(file, &blocks, &m.left, &marks),
        right: rows_dto(file, &blocks, &m.right, &marks),
        frags: m.frags.iter().map(frag_dto).collect(),
        blocks: blocks.iter().map(block_dto).collect(),
        added: file.added as u32,
        removed: file.removed as u32,
        binary: file.binary,
    }
}

#[uniffi::export]
pub fn git_diff_split(text: String, highlight: String, collapse: bool, context: u32, expanded: Vec<String>, align: bool) -> DiffSplitDto {
    split_dto(&first_file(&text), highlight_of(&highlight), collapse, context as usize, expanded, align)
}

#[uniffi::export]
pub fn git_diff_map_row(row: f64, frags: Vec<SplitFragDto>, from_left: bool) -> f64 {
    let list: Vec<Fragment> = frags.iter().map(frag_of).collect();
    diff::map_row(row, &list, if from_left { Side::Left } else { Side::Right })
}

#[uniffi::export]
pub fn git_diff_connector_path(frag: SplitFragDto, line_height: f64, top1: f64, top2: f64, width: f64) -> String {
    diff::connector_path(&frag_of(&frag), line_height, top1, top2, width)
}

#[uniffi::export]
pub fn git_diff_visible_frags(frags: Vec<SplitFragDto>, line_height: f64, top1: f64, top2: f64, height: f64) -> Vec<SplitFragDto> {
    let list: Vec<Fragment> = frags.iter().map(frag_of).collect();
    diff::visible_fragments(&list, line_height, top1, top2, height).iter().map(frag_dto).collect()
}

#[uniffi::export]
pub fn git_diff_mid_row(scroll_top: f64, client_height: f64, line_height: f64) -> f64 {
    diff::mid_row(scroll_top, client_height, line_height)
}

#[uniffi::export]
pub fn git_diff_scroll_top_for(row: f64, line_height: f64, client_height: f64) -> f64 {
    diff::scroll_top_for(row, line_height, client_height)
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEXT: &str = "--- a/a.txt\n+++ b/a.txt\n@@ -1,4 +1,5 @@\n a\n-old one\n-old two\n+new one\n+new two\n+new three\n b\n";

    #[test]
    fn split_rows_align_and_marks() {
        let m = git_diff_split(TEXT.into(), "words".into(), false, 3, vec![], true);
        assert_eq!(m.left.len(), m.right.len());
        assert_eq!(m.frags.len(), 1);
        assert_eq!(m.left.iter().filter(|r| r.kind == SplitRowKindDto::Pad).count(), 1);
        let del = m.left.iter().find(|r| r.kind == SplitRowKindDto::Del).unwrap();
        assert!(!del.marks.is_empty());
        assert_eq!(del.block, 0);
    }

    #[test]
    fn map_row_through_fragment() {
        let m = git_diff_split(TEXT.into(), "lines".into(), false, 3, vec![], false);
        let f = m.frags.clone();
        assert_eq!(git_diff_map_row(0.0, f.clone(), true), 0.0);
        assert!(git_diff_map_row(6.0, f, true) > 0.0);
        assert!(git_diff_connector_path(m.frags[0], 19.0, 0.0, 0.0, 40.0).starts_with("M0 "));
    }
}
