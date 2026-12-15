#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DiffRowKind {
    Meta,
    Hunk,
    Context,
    Added,
    Removed,
    Note,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DiffRow {
    pub kind: DiffRowKind,
    pub old_line: Option<u32>,
    pub new_line: Option<u32>,
    pub text: String,
}

pub const MAX_DIFF_ROWS: usize = 20_000;

fn hunk_start(line: &str) -> (u32, u32) {
    let mut parts = line.split(' ').skip(1);
    let start = |p: Option<&str>| p.and_then(|s| s.get(1..)).and_then(|s| s.split(',').next()).and_then(|s| s.parse().ok()).unwrap_or(0);
    let old = start(parts.next());
    (old, start(parts.next()))
}

pub fn parse_diff(unified: &str) -> Vec<DiffRow> {
    let mut rows = Vec::new();
    let (mut old, mut new) = (0u32, 0u32);
    let mut in_hunk = false;
    let row = |kind, old_line, new_line, text: &str| DiffRow { kind, old_line, new_line, text: text.to_owned() };
    for line in unified.split('\n') {
        if rows.len() >= MAX_DIFF_ROWS {
            break;
        }
        if line.starts_with("@@") {
            in_hunk = true;
            (old, new) = hunk_start(line);
            rows.push(row(DiffRowKind::Hunk, None, None, line));
        } else if !in_hunk || line.starts_with("diff --git") {
            in_hunk = false;
            if !line.is_empty() {
                rows.push(row(DiffRowKind::Meta, None, None, line));
            }
        } else if let Some(t) = line.strip_prefix('+') {
            rows.push(row(DiffRowKind::Added, None, Some(new), t));
            new += 1;
        } else if let Some(t) = line.strip_prefix('-') {
            rows.push(row(DiffRowKind::Removed, Some(old), None, t));
            old += 1;
        } else if line.starts_with('\\') {
            rows.push(row(DiffRowKind::Note, None, None, line));
        } else if let Some(t) = line.strip_prefix(' ') {
            rows.push(row(DiffRowKind::Context, Some(old), Some(new), t));
            old += 1;
            new += 1;
        } else if !line.is_empty() {
            rows.push(row(DiffRowKind::Meta, None, None, line));
        }
    }
    rows
}

pub fn diff_counts(rows: &[DiffRow]) -> (usize, usize) {
    rows.iter().fold((0, 0), |(a, r), x| match x.kind {
        DiffRowKind::Added => (a + 1, r),
        DiffRowKind::Removed => (a, r + 1),
        _ => (a, r),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_hunks_with_line_numbers() {
        let raw = "diff --git a/x b/x\nindex 1..2 100644\n--- a/x\n+++ b/x\n@@ -3,3 +3,4 @@ fn x\n ctx\n-old\n+new\n+more\n\\ No newline at end of file\n";
        let rows = parse_diff(raw);
        assert_eq!(rows[0].kind, DiffRowKind::Meta);
        assert_eq!(rows.iter().filter(|r| r.kind == DiffRowKind::Meta).count(), 4);
        let ctx = rows.iter().find(|r| r.kind == DiffRowKind::Context).expect("ctx");
        assert_eq!((ctx.old_line, ctx.new_line), (Some(3), Some(3)));
        let del = rows.iter().find(|r| r.kind == DiffRowKind::Removed).expect("del");
        assert_eq!((del.old_line, del.text.as_str()), (Some(4), "old"));
        let adds: Vec<_> = rows.iter().filter(|r| r.kind == DiffRowKind::Added).map(|r| r.new_line).collect();
        assert_eq!(adds, [Some(4), Some(5)]);
        assert_eq!(diff_counts(&rows), (2, 1));
        assert_eq!(rows.last().map(|r| r.kind), Some(DiffRowKind::Note));
    }
}
