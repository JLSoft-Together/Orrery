use super::diff_model::{DiffItem, DiffKind, DiffRowItem, trim_cr};
use crate::ui::tokens::parts::CodeView;
use crate::ui::tokens::{Size, Space};
use core_vm::diff::{LineType, SplitModel, SplitRow};
use gpui::Pixels;

pub type SplitItems = (Vec<DiffItem>, Vec<DiffItem>);

pub fn text_left() -> Pixels {
    Size::GUTTER + CodeView::ROW + Space::LG
}

pub fn side_items(rows: &[SplitRow]) -> Vec<DiffItem> {
    rows.iter()
        .map(|row| match row {
            SplitRow::Line { line, block } if line.kind != LineType::Note => {
                let kind = match line.kind {
                    LineType::Add => DiffKind::Add,
                    LineType::Del => DiffKind::Del,
                    _ => DiffKind::Ctx,
                };
                DiffItem::Row(DiffRowItem {
                    kind,
                    hunk: 0,
                    line: 0,
                    old: line.old.and_then(|n| u32::try_from(n).ok()),
                    new: line.new.and_then(|n| u32::try_from(n).ok()),
                    text: trim_cr(&line.text).to_owned(),
                    marks: Vec::new(),
                    block: *block,
                    first_in_block: false,
                    src: None,
                })
            }
            SplitRow::Fold { count, .. } => DiffItem::Fold { hunk: 0, line: 0, count: *count },
            _ => DiffItem::Gap { hunk: 0 },
        })
        .collect()
}

pub fn split_items(split: &SplitModel) -> SplitItems {
    (side_items(&split.left), side_items(&split.right))
}

#[cfg(test)]
mod tests {
    use super::super::diff_select::{DiffSel, TextPos, select_all, select_line, selection_text, selection_valid};
    use super::*;
    use core_vm::diff::{DiffHighlight, SplitOpts, inline_base, parse_unified_diff, split_model};

    const TEXT: &str = "--- a/x.txt\n+++ b/x.txt\n@@ -1,6 +1,7 @@\n a\n-old one\n-old two\n+new one\n+new tiếng Việt\n+new three\n b\n-gone\n c\n";

    fn model() -> SplitModel {
        let file = parse_unified_diff(TEXT).into_iter().next().unwrap_or_default();
        let base = inline_base(&file, DiffHighlight::Words);
        split_model(&file, &base.blocks, &SplitOpts { collapse: false, context: 3, expanded: Vec::new(), align: true })
    }

    #[test]
    fn items_line_up_with_split_rows_one_to_one() {
        let m = model();
        let (l, r) = split_items(&m);
        assert_eq!((l.len(), r.len()), (m.left.len(), m.right.len()));
        assert!(m.left.iter().any(|x| matches!(x, SplitRow::Pad { .. })));
        for (row, item) in m.left.iter().zip(&l) {
            assert_eq!(matches!(row, SplitRow::Line { .. }), matches!(item, DiffItem::Row(_)));
        }
    }

    #[test]
    fn select_all_per_side_copies_only_that_side_without_padding() {
        let (l, r) = split_items(&model());
        let left = select_all(&l).map(|s| selection_text(&l, &s)).unwrap_or_default();
        let right = select_all(&r).map(|s| selection_text(&r, &s)).unwrap_or_default();
        assert_eq!(left, "a\nold one\nold two\nb\ngone\nc");
        assert_eq!(right, "a\nnew one\nnew tiếng Việt\nnew three\nb\nc");
    }

    #[test]
    fn a_line_selection_is_that_line_and_pad_rows_hold_no_text() {
        let m = model();
        let (l, _) = split_items(&m);
        let pad = m.left.iter().position(|x| matches!(x, SplitRow::Pad { .. })).expect("pad row");
        let line = l.iter().position(|x| matches!(x, DiffItem::Row(r) if r.text == "old two")).expect("row");
        let sel = select_line(&l, line);
        assert_eq!(selection_text(&l, &sel), "old two");
        assert!(selection_valid(&l, &DiffSel::caret(TextPos { item: line, col: 0 })));
        assert!(!selection_valid(&l, &DiffSel::caret(TextPos { item: pad, col: 0 })));
        let across = DiffSel { anchor: TextPos { item: 0, col: 0 }, head: TextPos { item: l.len() - 1, col: 1 } };
        assert!(!selection_text(&l, &across).contains("\n\n"));
    }

    #[test]
    fn combining_and_emoji_columns_snap_to_whole_clusters() {
        let items = vec![DiffItem::Row(DiffRowItem {
            kind: DiffKind::Add,
            hunk: 0,
            line: 0,
            old: None,
            new: Some(1),
            text: "e\u{0301} \u{1F468}\u{200D}\u{1F469} x".to_owned(),
            marks: Vec::new(),
            block: None,
            first_in_block: false,
            src: None,
        })];
        let text = "e\u{0301} \u{1F468}\u{200D}\u{1F469} x";
        let b = super::super::diff_select::boundaries(text);
        assert!(!b.contains(&1) && !b.contains(&8) && !b.contains(&11) && b.contains(&4));
        let word = super::super::diff_select::select_word(&items, TextPos { item: 0, col: 0 });
        assert_eq!(selection_text(&items, &word), "e\u{0301}");
    }
}
