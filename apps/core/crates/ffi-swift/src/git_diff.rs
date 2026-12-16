use core_vm::diff::{self, Block, BlockType, DiffFile, DiffHighlight};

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

fn mark_dto(m: &diff::WordMark) -> DiffMarkDto {
    DiffMarkDto { start: m.start as u32, end: m.end as u32 }
}

pub(crate) fn word_marks(file: &DiffFile, blocks: &[Block], highlight: DiffHighlight) -> Marks {
    diff::word_marks(file, blocks, highlight).into_iter().map(|(k, v)| (k, v.iter().map(mark_dto).collect())).collect()
}

fn item_dto(i: &diff::InlineItem) -> DiffItemDto {
    DiffItemDto {
        kind: match i.kind {
            diff::InlineKind::Gap => DiffItemKindDto::Gap,
            diff::InlineKind::Fold => DiffItemKindDto::Fold,
            diff::InlineKind::Ctx => DiffItemKindDto::Ctx,
            diff::InlineKind::Add => DiffItemKindDto::Add,
            diff::InlineKind::Del => DiffItemKindDto::Del,
            diff::InlineKind::Note => DiffItemKindDto::Note,
        },
        hunk: i.hunk as u32,
        line: i.line as u32,
        count: i.count as u32,
        old: i.old.unwrap_or(-1),
        new: i.new.unwrap_or(-1),
        text: i.text.clone(),
        block: i.block.map_or(-1, |b| b as i32),
        first_in_block: i.first_in_block,
        marks: i.marks.iter().map(mark_dto).collect(),
    }
}

pub(crate) fn inline_model(file: &DiffFile, highlight: DiffHighlight, collapse: bool, context: usize, expanded: &[String]) -> DiffInlineDto {
    let m = diff::inline_model(file, highlight, collapse, context, expanded);
    DiffInlineDto {
        items: m.items.iter().map(item_dto).collect(),
        blocks: m.blocks.iter().map(block_dto).collect(),
        added: m.added as u32,
        removed: m.removed as u32,
        hunks: m.hunks as u32,
        binary: m.binary,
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
