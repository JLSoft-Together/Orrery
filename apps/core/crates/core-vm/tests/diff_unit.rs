use std::collections::BTreeSet;
use std::time::Instant;

use core_vm::diff::{
    block_at, block_patch, change_blocks, first_changed_line, fold_rows, hunk_patch, parse_unified_diff, read_diff_opts, split_model, view_blocks, word_diff, write_diff_opts, BlockType, DiffHighlight, DiffLayout,
    DiffWhitespace, LineType, SegKind, SplitOpts, SplitRow, WordMode, WORD_DIFF_LIMIT,
};

const HEAD: &str = "diff --git a/f.ts b/f.ts\n--- a/f.ts\n+++ b/f.ts\n";

fn one(body: &str) -> core_vm::diff::DiffFile {
    parse_unified_diff(&format!("{HEAD}{body}")).remove(0)
}

#[test]
fn parses_paths_flags_and_counts() {
    let f = one("@@ -1,2 +1,2 @@ fn x\n a\n-b\n+c\n");
    assert_eq!((f.path.as_str(), f.added, f.removed), ("f.ts", 1, 1));
    assert_eq!(f.hunks[0].section, "fn x");
    let del = parse_unified_diff("diff --git a/x b/x\ndeleted file mode 100644\n--- a/x\n+++ /dev/null\n@@ -1 +0,0 @@\n-x\n");
    assert!(del[0].is_deleted && del[0].new_path.is_none() && del[0].path == "x");
    let ren = parse_unified_diff("diff --git a/o b/n\nsimilarity index 90%\nrename from o\nrename to n\n");
    assert!(ren[0].is_rename && ren[0].old_path.as_deref() == Some("o") && ren[0].path == "n");
    let bin = parse_unified_diff("diff --git a/i.png b/i.png\nBinary files a/i.png and b/i.png differ\n");
    assert!(bin[0].binary);
}

#[test]
fn paths_with_spaces_and_quotes_follow_the_lazy_regex() {
    let f = parse_unified_diff("diff --git a/a b/c d/a b/c d\n");
    assert_eq!((f[0].old_path.as_deref(), f[0].new_path.as_deref()), (Some("a"), Some("c d/a b/c d")));
    let r = parse_unified_diff("diff --git a/x\"  b/y\"\r\n");
    assert_eq!((r[0].old_path.as_deref(), r[0].new_path.as_deref()), (Some("x\" "), Some("y")));
    let q = parse_unified_diff("diff --git \"a/x y\" \"b/x y\"\n");
    assert_eq!((q[0].old_path.as_deref(), q[0].new_path.as_deref()), (Some("x y"), Some("x y")));
}

#[test]
fn empty_line_inside_hunk_is_context_and_crlf_is_kept_in_raw() {
    let f = one("@@ -1,3 +1,3 @@\n a\n\n-b\r\n+c\r\n");
    let l = &f.hunks[0].lines;
    assert_eq!((l[1].kind, l[1].raw.as_str()), (LineType::Ctx, " "));
    assert_eq!((l[2].text.as_str(), l[2].raw.as_str()), ("b", "-b\r"));
}

#[test]
fn headerless_diff_starts_at_triple_dash_and_notes_attach_to_hunk() {
    let f = parse_unified_diff("--- a/g\n+++ b/g\n@@ -1 +1 @@\n-a\n\\ No newline at end of file\n+b\n");
    assert_eq!(f.len(), 1);
    assert_eq!(f[0].hunks[0].lines[1].kind, LineType::Note);
    assert_eq!(f[0].hunks[0].lines[1].text, "No newline at end of file");
    assert!(parse_unified_diff("garbage\nmore\n").is_empty());
}

#[test]
fn first_changed_line_and_hunk_patch() {
    let f = one("@@ -5,2 +5,3 @@\n a\n+b\n c\n");
    assert_eq!(first_changed_line(&f), Some(6));
    assert_eq!(hunk_patch(&f, &f.hunks[0]), "diff --git a/f.ts b/f.ts\n--- a/f.ts\n+++ b/f.ts\n@@ -5,2 +5,3 @@\n a\n+b\n c\n");
}

#[test]
fn blocks_split_and_navigate() {
    let f = one("@@ -1,8 +1,8 @@\n a\n-b\n+B\n c\n+new\n d\n-e\n f\n g\n");
    let b = change_blocks(&f);
    let shape: Vec<_> = b.iter().map(|b| (b.kind, b.line1, b.line2, b.vcs_line1, b.vcs_line2)).collect();
    assert_eq!(shape, vec![(BlockType::Modified, 1, 2, 1, 2), (BlockType::Added, 3, 4, 3, 3), (BlockType::Deleted, 5, 5, 4, 5)]);
    assert_eq!((block_at(&b, 1), block_at(&b, 5), block_at(&b, 0)), (0, 2, -1));
    let split = view_blocks(&f, DiffHighlight::Split);
    assert_eq!(split.iter().map(|b| b.kind).collect::<Vec<_>>(), vec![BlockType::Deleted, BlockType::Added, BlockType::Added, BlockType::Deleted]);
    assert_eq!(view_blocks(&f, DiffHighlight::Words), b);
    assert!(block_patch(&f, &b[1], 3).contains("@@ -1,"));
}

#[test]
fn word_diff_uses_utf16_columns_and_limit() {
    let r = word_diff(&["a 😀 b".to_string()], &["a 😎 b".to_string()], WordMode::Chars).unwrap();
    assert_eq!((r.old[0][0].start, r.old[0][0].end), (2, 4));
    let big: Vec<String> = vec![(0..600).map(|i| format!("w{i}")).collect::<Vec<_>>().join(" ")];
    let rev: Vec<String> = vec![big[0].split(' ').rev().collect::<Vec<_>>().join(" ")];
    assert!(word_diff(&big, &rev, WordMode::Words).is_none());
    assert_eq!(WORD_DIFF_LIMIT, 250_000);
}

#[test]
fn fold_rows_keeps_short_gaps() {
    let changed: Vec<bool> = (0..20).map(|i| i == 10).collect();
    let segs = fold_rows(&changed, 2, &BTreeSet::new());
    assert_eq!(segs.iter().map(|s| (s.kind, s.from, s.to)).collect::<Vec<_>>(), vec![(SegKind::Fold, 0, 8), (SegKind::Rows, 8, 13), (SegKind::Fold, 13, 20)]);
    assert_eq!(fold_rows(&[true, false, false, true], 0, &BTreeSet::new()).len(), 1);
}

#[test]
fn split_model_pads_when_aligned() {
    let f = one("@@ -1,2 +1,3 @@\n a\n-b\n+B\n+C\n");
    let blocks = change_blocks(&f);
    let m = split_model(&f, &blocks, &SplitOpts { collapse: false, context: 3, expanded: Vec::new(), align: true });
    assert_eq!(m.left.len(), m.right.len());
    assert!(matches!(m.left.last(), Some(SplitRow::Pad { .. })));
}

#[test]
fn diff_opts_read_and_write() {
    let d = read_diff_opts(None, None);
    assert_eq!((d.highlight, d.layout, d.context), (DiffHighlight::Words, DiffLayout::Inline, 3));
    assert_eq!(read_diff_opts(Some("{\"words\":false}"), None).highlight, DiffHighlight::Lines);
    assert_eq!(read_diff_opts(Some("{\"highlight\":\"chars\"}"), None).highlight, DiffHighlight::Chars);
    assert_eq!(read_diff_opts(Some("{\"highlight\":\"bytes\"}"), None).highlight, DiffHighlight::Words);
    let o = read_diff_opts(Some("{\"highlight\":\"none\",\"whitespace\":\"imports\",\"align\":true,\"sync\":false}"), Some("split"));
    assert_eq!((o.highlight, o.whitespace, o.align, o.sync, o.layout), (DiffHighlight::None, DiffWhitespace::Imports, true, false, DiffLayout::Split));
    assert!(!read_diff_opts(Some("{\"highlight\":\"split\",\"align\":\"yes\"}"), None).align);
    assert_eq!(read_diff_opts(Some("{oops"), Some("split")).layout, DiffLayout::Split);
    assert_eq!(read_diff_opts(Some(&write_diff_opts(&o)), None), o);
}

fn big_diff(bytes: usize) -> String {
    let mut s = String::with_capacity(bytes + 4096);
    let mut file = 0;
    while s.len() < bytes {
        file += 1;
        s.push_str(&format!("diff --git a/src/f{file}.rs b/src/f{file}.rs\nindex 1..2 100644\n--- a/src/f{file}.rs\n+++ b/src/f{file}.rs\n"));
        for h in 0..20 {
            let start = h * 100 + 1;
            s.push_str(&format!("@@ -{start},12 +{start},12 @@ fn section_{h}()\n"));
            for i in 0..12 {
                match i % 4 {
                    1 => s.push_str(&format!("-    let value_{i} = compute_something(argument_one, argument_two, {i});\n")),
                    2 => s.push_str(&format!("+    let value_{i} = compute_something_else(argument_one, argument_two, {i});\n")),
                    _ => s.push_str(&format!("     let context_{i} = keep_this_line_unchanged(argument_one, {i});\n")),
                }
            }
        }
    }
    s
}

#[test]
fn parses_a_large_diff_correctly() {
    let d = big_diff(300_000);
    let files = parse_unified_diff(&d);
    assert!(files.len() > 5);
    assert!(files.iter().all(|f| f.hunks.len() == 20 && f.added == 60 && f.removed == 60));
}

#[test]
#[ignore]
fn bench_parse_5mb() {
    let d = big_diff(5_000_000);
    let t = Instant::now();
    let files = parse_unified_diff(&d);
    let ms = t.elapsed().as_secs_f64() * 1000.0;
    eprintln!("parse {} bytes, {} files: {ms:.1} ms (debug_assertions {})", d.len(), files.len(), cfg!(debug_assertions));
    assert!(ms < 50.0, "{ms} ms");
}
