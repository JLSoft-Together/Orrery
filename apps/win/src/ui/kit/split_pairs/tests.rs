use super::*;
use core_vm::diff::{DiffHighlight, SplitModel, SplitOpts, SplitRow, inline_base, parse_unified_diff, split_model};

const TEXT: &str = "--- a/x.txt\n+++ b/x.txt\n@@ -1,6 +1,7 @@\n a\n-old one\n+new one\n+new two\n+new three\n b\n-gone 1\n-gone 2\n c\n";

fn model(align: bool) -> SplitModel {
    let file = parse_unified_diff(TEXT).into_iter().next().unwrap_or_default();
    let base = inline_base(&file, DiffHighlight::Words);
    split_model(&file, &base.blocks, &SplitOpts { collapse: false, context: 3, expanded: Vec::new(), align })
}

fn text(rows: &[SplitRow], ix: Option<usize>) -> &str {
    match ix.and_then(|i| rows.get(i)) {
        Some(SplitRow::Line { line, .. }) => line.text.as_str(),
        _ => "",
    }
}

#[test]
fn context_lines_stay_level_with_and_without_alignment_padding() {
    for align in [true, false] {
        let m = model(align);
        let pairs = pair_rows(m.left.len(), m.right.len(), &m.frags);
        assert_eq!(pairs.len(), 8, "align {align}");
        for ctx in ["a", "b", "c"] {
            assert!(pairs.iter().any(|(l, r)| text(&m.left, *l) == ctx && text(&m.right, *r) == ctx), "{ctx} align {align}");
        }
        let seen: Vec<usize> = pairs.iter().filter_map(|p| p.0).collect();
        assert_eq!(seen, (0..m.left.len()).collect::<Vec<_>>());
        let seen: Vec<usize> = pairs.iter().filter_map(|p| p.1).collect();
        assert_eq!(seen, (0..m.right.len()).collect::<Vec<_>>());
    }
}

#[test]
fn pair_of_finds_the_row_of_either_column() {
    for align in [true, false] {
        let m = model(align);
        let pairs = pair_rows(m.left.len(), m.right.len(), &m.frags);
        for (at, (l, r)) in pairs.iter().enumerate() {
            if let Some(l) = l {
                assert_eq!(pair_of(&m.frags, Side::Left, *l), at, "left {l} align {align}");
            }
            if let Some(r) = r {
                assert_eq!(pair_of(&m.frags, Side::Right, *r), at, "right {r} align {align}");
            }
        }
    }
}

#[test]
fn empty_and_one_sided_models() {
    assert!(pair_rows(0, 0, &[]).is_empty());
    assert_eq!(pair_rows(1, 2, &[]), vec![(Some(0), Some(0)), (None, Some(1))]);
}

fn model_of(text: &str, collapse: bool, align: bool) -> SplitModel {
    let file = parse_unified_diff(text).into_iter().next().unwrap_or_default();
    let base = inline_base(&file, DiffHighlight::Words);
    split_model(&file, &base.blocks, &SplitOpts { collapse, context: 3, expanded: Vec::new(), align })
}

fn checked(m: &SplitModel) -> Vec<Pair> {
    let pairs = pair_rows(m.left.len(), m.right.len(), &m.frags);
    assert_eq!(pairs.iter().filter_map(|p| p.0).collect::<Vec<_>>(), (0..m.left.len()).collect::<Vec<_>>());
    assert_eq!(pairs.iter().filter_map(|p| p.1).collect::<Vec<_>>(), (0..m.right.len()).collect::<Vec<_>>());
    pairs
}

fn row_at(m: &SplitModel, pairs: &[Pair], at: usize) -> (String, String) {
    (text(&m.left, pairs[at].0).to_owned(), text(&m.right, pairs[at].1).to_owned())
}

#[test]
fn a_block_starts_on_its_first_line_when_one_side_is_empty_or_shorter() {
    let diff = "--- a/x\n+++ b/x\n@@ -1,7 +1,7 @@\n a\n+added 1\n+added 2\n b\n-dropped 1\n-dropped 2\n c\n-old\n+new 1\n+new 2\n d\n";
    for align in [true, false] {
        let m = model_of(diff, false, align);
        let pairs = checked(&m);
        let starts: Vec<(String, String)> = m.frags.iter().map(|f| row_at(&m, &pairs, pair_start(&m.frags, f))).collect();
        let want = [("", "added 1"), ("dropped 1", ""), ("old", "new 1")].map(|(l, r)| (l.to_owned(), r.to_owned()));
        assert_eq!(starts, want, "align {align}");
    }
}

#[test]
fn hunk_gaps_and_folds_stay_level() {
    let gap = "--- a/x\n+++ b/x\n@@ -1,2 +1,3 @@\n a\n+n\n b\n@@ -20,2 +21,2 @@\n-c\n+d\n e\n";
    let m = model_of(gap, false, false);
    assert!(checked(&m).iter().any(|(l, r)| matches!((l.map(|i| &m.left[i]), r.map(|i| &m.right[i])), (Some(SplitRow::Gap), Some(SplitRow::Gap)))));
    let mut fold = String::from("--- a/x\n+++ b/x\n@@ -1,20 +1,21 @@\n+top\n");
    for i in 0..20 {
        fold.push_str(&format!(" c{i}\n"));
    }
    let m = model_of(&fold, true, false);
    assert!(checked(&m).iter().any(|(l, r)| matches!((l.map(|i| &m.left[i]), r.map(|i| &m.right[i])), (Some(SplitRow::Fold { .. }), Some(SplitRow::Fold { .. })))));
}

#[test]
fn new_and_deleted_files_fill_only_one_column() {
    for align in [true, false] {
        let m = model_of("--- /dev/null\n+++ b/x\n@@ -0,0 +1,2 @@\n+a\n+b\n", false, align);
        let pairs = checked(&m);
        assert_eq!(pairs.len(), 2);
        assert_eq!(row_at(&m, &pairs, pair_start(&m.frags, &m.frags[0])), (String::new(), "a".to_owned()));
        let m = model_of("--- a/x\n+++ /dev/null\n@@ -1,2 +0,0 @@\n-a\n-b\n", false, align);
        let pairs = checked(&m);
        assert_eq!(pairs.len(), 2);
        assert_eq!(row_at(&m, &pairs, pair_start(&m.frags, &m.frags[0])), ("a".to_owned(), String::new()));
    }
}

#[test]
fn a_missing_final_newline_keeps_every_row() {
    for align in [true, false] {
        let m = model_of("--- a/x\n+++ b/x\n@@ -1,2 +1,2 @@\n a\n-b\n\\ No newline at end of file\n+c\n", false, align);
        let pairs = checked(&m);
        assert!(m.left.iter().any(|r| matches!(r, SplitRow::Note { .. })));
        assert_eq!(row_at(&m, &pairs, pair_start(&m.frags, &m.frags[0])), ("b".to_owned(), "c".to_owned()));
    }
}
