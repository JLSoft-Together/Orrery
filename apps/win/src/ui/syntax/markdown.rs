use super::{FENCE, LineState, START, Span, SyntaxKind, closing, find, is_digit, push, skip_spaces};

pub(super) fn scan(line: &str, state: LineState, out: &mut Vec<Span>) -> LineState {
    let b = line.as_bytes();
    let n = b.len();
    let mut i = skip_spaces(b, 0);
    let fence = b[i..].starts_with(b"```");
    if state == FENCE {
        if fence {
            push(out, 0, n, SyntaxKind::Comment);
            return START;
        }
        push(out, 0, n, SyntaxKind::String);
        return FENCE;
    }
    if fence {
        push(out, 0, n, SyntaxKind::Comment);
        return FENCE;
    }
    match b.get(i) {
        Some(b'#') => {
            push(out, i, n, SyntaxKind::Keyword);
            return START;
        }
        Some(b'>') => {
            push(out, i, n, SyntaxKind::Comment);
            return START;
        }
        _ => {}
    }
    if i + 1 < n && matches!(b[i], b'-' | b'*' | b'+') && b[i + 1] == b' ' {
        push(out, i, i + 1, SyntaxKind::Keyword);
        i += 2;
    } else {
        let mut j = i;
        while j < n && is_digit(b[j]) {
            j += 1;
        }
        if j > i && j + 1 < n && b[j] == b'.' && b[j + 1] == b' ' {
            push(out, i, j + 1, SyntaxKind::Keyword);
            i = j + 2;
        }
    }
    inline(b, i, out);
    START
}

fn inline(b: &[u8], mut i: usize, out: &mut Vec<Span>) {
    let n = b.len();
    while i < n {
        if b[i] == b'`'
            && let Some(e) = closing(b, b'`', i + 1)
        {
            push(out, i, e + 1, SyntaxKind::String);
            i = e + 1;
            continue;
        }
        if b[i] == b']'
            && b.get(i + 1) == Some(&b'(')
            && let Some(e) = find(b, b")", i + 2)
        {
            push(out, i + 1, e + 1, SyntaxKind::Function);
            i = e + 1;
            continue;
        }
        i += 1;
    }
}

#[cfg(test)]
mod tests {
    use super::super::{Lang, pairs, tokenize};
    use super::*;
    use SyntaxKind::*;

    fn run(line: &str, state: LineState) -> (Vec<(&str, SyntaxKind)>, LineState) {
        let (spans, st) = tokenize(Lang::Markdown, line, state);
        (pairs(line, &spans), st)
    }

    #[test]
    fn headings_quotes_lists() {
        assert_eq!(run("## Tiêu đề", START), (vec![("## Tiêu đề", Keyword)], START));
        assert_eq!(run("  > quote", START).0, vec![("> quote", Comment)]);
        assert_eq!(run("- item `x`", START).0, vec![("-", Keyword), ("`x`", String)]);
        assert_eq!(run("12. step", START).0, vec![("12.", Keyword)]);
        assert_eq!(run("plain text", START).0, vec![]);
    }

    #[test]
    fn inline_code_and_links() {
        assert_eq!(run("see `a b` and [doc](http://x.y) end", START).0, vec![("`a b`", String), ("(http://x.y)", Function)]);
        assert_eq!(run("lone ` tick", START).0, vec![]);
        assert_eq!(run("[x](unclosed", START).0, vec![]);
    }

    #[test]
    fn fence_carries_state() {
        let (spans, st) = run("```rust", START);
        assert_eq!((spans, st), (vec![("```rust", Comment)], FENCE));
        let (spans, st) = run("let x = 1; # not heading", FENCE);
        assert_eq!((spans, st), (vec![("let x = 1; # not heading", String)], FENCE));
        let (spans, st) = run("", FENCE);
        assert_eq!((spans.len(), st), (0, FENCE));
        let (spans, st) = run("```", FENCE);
        assert_eq!((spans, st), (vec![("```", Comment)], START));
    }

    #[test]
    fn unicode_does_not_panic() {
        let line = "# 😀 tiêu đề `mã 😀` [é](😀)";
        let (spans, _) = run(line, START);
        assert_eq!(spans.len(), 1);
        let line = "- 😀 `mã 😀` [é](😀)";
        let (spans, _) = run(line, START);
        assert_eq!(spans.len(), 3);
    }
}
