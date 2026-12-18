use super::*;
use core_vm::diff::{DiffHighlight, SplitOpts, inline_base, parse_unified_diff, split_model};

const TEXT: &str = "--- a/x.txt\n+++ b/x.txt\n@@ -1,8 +1,9 @@\n a\n b\n-old one\n-old two\n+new one\n+new two\n+new three\n c\n d\n-gone\n e\n";

fn model(align: bool) -> (DiffFile, InlineBase, SplitModel) {
    let file = parse_unified_diff(TEXT).into_iter().next().unwrap_or_default();
    let base = inline_base(&file, DiffHighlight::Words);
    let split = split_model(&file, &base.blocks, &SplitOpts { collapse: false, context: 3, expanded: Vec::new(), align });
    (file, base, split)
}

fn frag(l1: (usize, usize), l2: (usize, usize)) -> Fragment {
    Fragment { block: 0, kind: BlockType::Modified, l1_start: l1.0, l1_end: l1.1, l2_start: l2.0, l2_end: l2.1 }
}

#[test]
fn sync_follows_the_side_that_moved_and_absorbs_its_own_echo() {
    let p = plan_sync([0.0, 0.0], [90.0, 0.0], [false; 2], true);
    assert_eq!(p.drive, Some(Side::Left));
    assert_eq!(p.last, [90.0, 0.0]);
    let echo = plan_sync(p.last, [90.0, 140.0], [false, true], true);
    assert_eq!(echo.drive, None);
    assert_eq!(echo.last, [90.0, 140.0]);
    let both = plan_sync([0.0, 0.0], [30.0, 30.0], [false; 2], true);
    assert_eq!(both.drive, None);
    let right = plan_sync([10.0, 10.0], [10.0, 60.0], [false; 2], true);
    assert_eq!(right.drive, Some(Side::Right));
    let off = plan_sync([0.0, 0.0], [90.0, 0.0], [false; 2], false);
    assert_eq!((off.drive, off.last), (None, [90.0, 0.0]));
    let tiny = plan_sync([10.0, 10.0], [10.2, 10.0], [false; 2], true);
    assert_eq!(tiny.drive, None);
}

#[test]
fn sync_is_stable_after_one_round_trip() {
    let frags = [frag((2, 4), (2, 5))];
    let (lh, h) = (18.0, 180.0);
    let target = sync_target(Side::Left, 36.0, h, lh, &frags);
    let back = sync_target(Side::Right, target.floor() * lh - h / 2.0 + lh / 2.0, h, lh, &frags);
    let left_mid = mid_row(36.0, h, lh);
    assert!((back - left_mid).abs() <= 2.0, "{back} vs {left_mid}");
}

#[test]
fn fragments_are_found_by_row_and_revert_sits_on_one_row() {
    let frags = [frag((2, 4), (2, 5)), frag((8, 9), (9, 9))];
    assert_eq!(frag_at(&frags, Side::Left, 3).map(|f| f.l1_start), Some(2));
    assert!(frag_at(&frags, Side::Left, 4).is_none());
    assert!(frag_at(&frags, Side::Right, 9).is_none());
    assert_eq!(frag_at(&frags, Side::Right, 4).map(|f| f.l2_start), Some(2));
    assert_eq!(revert_block_at(&frags, Side::Right, 2), Some(0));
    assert_eq!(revert_block_at(&frags, Side::Left, 2), None);
    assert_eq!(revert_slot(&frags[1]), (Side::Left, 8));
    assert_eq!(revert_block_at(&frags, Side::Left, 8), Some(0));
}

#[test]
fn connector_runs_from_left_edge_to_right_edge() {
    let f = frag((2, 4), (3, 8));
    let pts = connector_points(&f, 18.0, 0.0, 0.0, 40.0);
    assert_eq!(pts.len(), (SAMPLES + 1) * 2);
    assert_eq!(pts[0], (0.0, 36.0));
    assert_eq!(pts[SAMPLES], (40.0, 54.0));
    assert_eq!(pts[SAMPLES + 1], (40.0, 144.0));
    assert_eq!(pts[(SAMPLES + 1) * 2 - 1], (0.0, 72.0));
    let scrolled = connector_points(&f, 18.0, 10.0, 20.0, 40.0);
    assert_eq!((scrolled[0].1, scrolled[SAMPLES].1), (26.0, 34.0));
}

#[test]
fn marks_land_on_paired_rows_of_both_sides() {
    let (file, base, split) = model(false);
    let (left, right) = side_marks(&file, &base, &split);
    assert_eq!((left.len(), right.len()), (split.left.len(), split.right.len()));
    let dels: Vec<&Vec<Range<usize>>> = split.left.iter().zip(&left).filter(|(r, _)| matches!(r, SplitRow::Line { line, .. } if line.kind == LineType::Del)).map(|(_, m)| m).collect();
    assert_eq!(dels.len(), 3);
    assert!(!dels[0].is_empty(), "first del paired with first add");
    let adds = split.right.iter().zip(&right).filter(|(r, _)| matches!(r, SplitRow::Line { line, .. } if line.kind == LineType::Add)).count();
    assert_eq!(adds, 3);
    let ctx_marks = split.left.iter().zip(&left).filter(|(r, m)| matches!(r, SplitRow::Line { line, .. } if line.kind == LineType::Ctx) && !m.is_empty()).count();
    assert_eq!(ctx_marks, 0);
}

#[test]
fn row_block_reads_lines_and_pads_only() {
    let (_, _, split) = model(true);
    let pads = split.left.iter().chain(&split.right).filter(|r| matches!(r, SplitRow::Pad { .. })).count();
    assert!(pads > 0);
    for r in split.left.iter().chain(&split.right) {
        match r {
            SplitRow::Line { block: Some(b), .. } | SplitRow::Pad { block: b } => assert_eq!(row_block(r), Some(*b)),
            SplitRow::Fold { .. } | SplitRow::Gap | SplitRow::Note { .. } => assert_eq!(row_block(r), None),
            SplitRow::Line { block: None, .. } => assert_eq!(row_block(r), None),
        }
    }
}

#[test]
fn connectors_use_the_light_diff_tints_not_the_full_diff_colours() {
    use crate::ui::theme::{Theme, ThemeId};
    for id in ThemeId::ALL {
        let th = Theme::load(id);
        let e = &th.extra;
        let base = gutter_base(&th);
        assert_eq!(connector_fill(BlockType::Added, false, &th), flatten(base, e.diff_add_bg), "{}", id.as_str());
        assert_eq!(connector_fill(BlockType::Deleted, false, &th), flatten(base, e.diff_del_bg), "{}", id.as_str());
        assert_eq!(connector_fill(BlockType::Added, true, &th), flatten(base, e.diff_add_gutter), "{}", id.as_str());
        assert_ne!(connector_fill(BlockType::Added, false, &th), th.diff_add, "{}", id.as_str());
        let m = connector_fill(BlockType::Modified, false, &th);
        assert_ne!(m, th.accent, "{}", id.as_str());
        assert_ne!(m, connector_fill(BlockType::Added, false, &th), "{}", id.as_str());
    }
}
