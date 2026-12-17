use super::*;
use crate::ui::kit::diff_model::{DiffKind, DiffRowItem};

fn snap_floor(text: &str, col: usize) -> usize {
    let b = boundaries(text);
    b[b.partition_point(|&x| x <= col).saturating_sub(1)]
}

fn row(kind: DiffKind, text: &str) -> DiffItem {
    DiffItem::Row(DiffRowItem { kind, hunk: 0, line: 0, old: None, new: None, text: text.to_owned(), marks: Vec::new(), block: None, first_in_block: false, src: None })
}

fn sample() -> Vec<DiffItem> {
    vec![
        DiffItem::Gap { hunk: 0 },
        row(DiffKind::Ctx, "keep line"),
        row(DiffKind::Del, "old word"),
        row(DiffKind::Add, "new word"),
        DiffItem::Fold { hunk: 0, line: 4, count: 9 },
        row(DiffKind::Ctx, ""),
        row(DiffKind::Add, "tail"),
    ]
}

fn at(item: usize, col: usize) -> TextPos {
    TextPos { item, col }
}

fn sel(a: TextPos, h: TextPos) -> DiffSel {
    DiffSel { anchor: a, head: h }
}

#[test]
fn boundaries_keep_vietnamese_cjk_tab_and_crlf_whole() {
    assert_eq!(boundaries(""), vec![0]);
    assert_eq!(boundaries("abc"), vec![0, 1, 2, 3]);
    assert_eq!(boundaries("e\u{323}\u{302}x"), vec![0, 5, 6]);
    assert_eq!(boundaries("ệx"), vec![0, 3, 4]);
    assert_eq!(boundaries("日本"), vec![0, 3, 6]);
    assert_eq!(boundaries("\ta"), vec![0, 1, 2]);
    assert_eq!(boundaries("\r\n"), vec![0, 2]);
}

#[test]
fn boundaries_keep_emoji_sequences_whole() {
    let family = "\u{1F468}\u{200D}\u{1F469}\u{200D}\u{1F467}";
    assert_eq!(boundaries(family), vec![0, family.len()]);
    let flags = "\u{1F1FB}\u{1F1F3}\u{1F1FA}\u{1F1F8}";
    assert_eq!(boundaries(flags), vec![0, 8, 16]);
    let tone = "\u{1F44D}\u{1F3FD}!";
    assert_eq!(boundaries(tone), vec![0, 8, 9]);
    let heart = "\u{2764}\u{FE0F}a";
    assert_eq!(boundaries(heart), vec![0, 6, 7]);
    assert_eq!(boundaries("a\u{200D}b"), vec![0, 4, 5]);
}

#[test]
fn snap_never_lands_inside_a_cluster() {
    let t = "xe\u{301}y";
    assert_eq!(snap_floor(t, 2), 1);
    assert_eq!(snap_floor(t, 3), 1);
    assert_eq!(snap_floor(t, 4), 4);
    assert_eq!(snap_floor(t, 99), t.len());
    assert_eq!(snap_nearest(t, 2), 1);
    assert_eq!(snap_nearest(t, 3), 4);
    assert_eq!(snap_nearest(t, 0), 0);
    assert_eq!(snap_nearest("", 5), 0);
    assert!(t.is_char_boundary(snap_nearest(t, 3)));
}

#[test]
fn word_range_groups_by_class() {
    let t = "let foo_bar = (x);";
    assert_eq!(&t[word_range(t, 5)], "foo_bar");
    assert_eq!(&t[word_range(t, 3)], " ");
    assert_eq!(&t[word_range(t, 12)], "=");
    assert_eq!(&t[word_range(t, 14)], "(");
    assert_eq!(&t[word_range(t, 0)], "let");
    assert_eq!(&t[word_range(t, 999)], ");");
    assert_eq!(word_range("", 0), 0..0);
    let v = "chào thế giới";
    assert_eq!(&v[word_range(v, 2)], "chào");
    let nfd = "he\u{301}llo world";
    assert_eq!(&nfd[word_range(nfd, 1)], "he\u{301}llo");
}

#[test]
fn span_clips_first_and_last_rows_only() {
    let s = sel(at(1, 5), at(3, 3));
    assert_eq!(s.span(0, 4), None);
    assert_eq!(s.span(1, 9), Some(5..9));
    assert_eq!(s.span(2, 8), Some(0..8));
    assert_eq!(s.span(3, 8), Some(0..3));
    assert_eq!(s.span(4, 8), None);
    assert_eq!(sel(at(2, 6), at(2, 2)).span(2, 8), Some(2..6));
    assert_eq!(sel(at(2, 50), at(2, 60)).span(2, 8), Some(8..8));
    assert!(DiffSel::caret(at(1, 1)).is_empty());
    assert!(!s.is_empty());
}

#[test]
fn copy_is_plain_text_in_visible_order_and_skips_gap_and_fold() {
    let items = sample();
    let all = select_all(&items).expect("all");
    assert_eq!(selection_text(&items, &all), "keep line\nold word\nnew word\n\ntail");
    let part = sel(at(1, 5), at(3, 3));
    assert_eq!(selection_text(&items, &part), "line\nold word\nnew");
    let back = sel(at(3, 3), at(1, 5));
    assert_eq!(selection_text(&items, &back), "line\nold word\nnew");
    let across = sel(at(3, 4), at(6, 2));
    assert_eq!(selection_text(&items, &across), "word\n\nta");
    assert_eq!(selection_text(&items, &DiffSel::caret(at(1, 2))), "");
}

#[test]
fn copy_survives_out_of_range_and_mid_char_columns() {
    let items = vec![row(DiffKind::Ctx, "é-x")];
    assert_eq!(selection_text(&items, &sel(at(0, 0), at(9, 99))), "é-x");
    assert_eq!(selection_text(&items, &sel(at(0, 1), at(0, 3))), "");
    assert_eq!(selection_text(&[], &sel(at(0, 0), at(0, 1))), "");
}

#[test]
fn word_and_line_selection() {
    let items = sample();
    let w = select_word(&items, at(2, 5));
    assert_eq!(selection_text(&items, &w), "word");
    let l = select_line(&items, 3);
    assert_eq!(selection_text(&items, &l), "new word");
    assert_eq!(selection_text(&items, &select_word(&items, at(4, 0))), "");
    assert_eq!(selection_text(&items, &select_line(&items, 5)), "");
}

#[test]
fn rows_selection_spans_whole_rows_both_ways() {
    let items = sample();
    assert!(rows_sel(&items, 2, 2).is_empty());
    assert_eq!(selection_text(&items, &rows_sel(&items, 1, 3)), "keep line\nold word\nnew word");
    assert_eq!(selection_text(&items, &rows_sel(&items, 3, 1)), "keep line\nold word\nnew word");
}

#[test]
fn select_all_needs_a_row() {
    assert_eq!(select_all(&[]), None);
    assert_eq!(select_all(&[DiffItem::Gap { hunk: 0 }]), None);
    let a = select_all(&sample()).expect("all");
    assert_eq!((a.anchor, a.head), (at(1, 0), at(6, 4)));
}

#[test]
fn validity_rejects_stale_endpoints() {
    let items = sample();
    assert!(selection_valid(&items, &sel(at(1, 0), at(3, 8))));
    assert!(!selection_valid(&items, &sel(at(0, 0), at(3, 1))));
    assert!(!selection_valid(&items, &sel(at(1, 0), at(40, 0))));
    assert!(!selection_valid(&items, &sel(at(1, 99), at(3, 1))));
    assert!(!selection_valid(&[row(DiffKind::Ctx, "é")], &sel(at(0, 1), at(0, 0))));
}

#[test]
fn step_head_skips_non_rows_and_stops_at_ends() {
    let items = sample();
    assert_eq!(step_head(&items, at(3, 2), 1), Some(at(5, 0)));
    assert_eq!(step_head(&items, at(3, 2), 2), Some(at(6, 4)));
    assert_eq!(step_head(&items, at(6, 1), 1), Some(at(6, 4)));
    assert_eq!(step_head(&items, at(6, 4), 1), None);
    assert_eq!(step_head(&items, at(1, 4), -1), Some(at(1, 0)));
    assert_eq!(step_head(&items, at(1, 0), -1), None);
    assert_eq!(step_head(&items, at(5, 0), -2), Some(at(2, 0)));
    assert_eq!(step_head(&items, at(2, 0), 0), None);
    assert_eq!(step_head(&items, at(2, 0), -99), Some(at(1, 0)));
}

#[test]
fn edge_rows_scales_with_distance_and_caps() {
    assert_eq!(edge_rows(50.0, 10.0, 100.0, 18.0), 0);
    assert_eq!(edge_rows(9.0, 10.0, 100.0, 18.0), -1);
    assert_eq!(edge_rows(101.0, 10.0, 100.0, 18.0), 1);
    assert_eq!(edge_rows(136.0, 10.0, 100.0, 18.0), 2);
    assert_eq!(edge_rows(5000.0, 10.0, 100.0, 18.0), AUTO_STEP_MAX);
    assert_eq!(edge_rows(-5000.0, 10.0, 100.0, 18.0), -AUTO_STEP_MAX);
}

#[test]
fn twenty_thousand_rows_copy_only_touches_the_selected_range() {
    let items: Vec<DiffItem> = (0..20_000).map(|i| if i % 7 == 0 { DiffItem::Gap { hunk: i } } else { row(DiffKind::Ctx, &format!("line {i}")) }).collect();
    let s = sel(at(10_001, 2), at(10_004, 4));
    assert_eq!(selection_text(&items, &s), "ne 10001\nline 10002\nline");
    let all = select_all(&items).expect("all");
    assert!(selection_text(&items, &all).lines().count() > 17_000);
}

#[test]
fn note_rows_never_enter_the_copied_text() {
    let items = vec![row(DiffKind::Add, "a"), row(DiffKind::Note, "\\ No newline at end of file"), row(DiffKind::Add, "b")];
    let all = select_all(&items).expect("all");
    assert_eq!(selection_text(&items, &all), "a\nb");
}
