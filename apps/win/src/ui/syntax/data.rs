use super::{LineState, Span, SyntaxKind, TRIPLE, TRIPLE_LIT, closing, find, is_digit, is_ident, is_ident_start, push, skip_spaces};

fn is_literal(w: &[u8]) -> bool {
    [&b"true"[..], b"false", b"null", b"yes", b"no", b"on", b"off", b"~"].iter().any(|l| l.eq_ignore_ascii_case(w))
}

fn looks_numeric(w: &[u8]) -> bool {
    let Some(&first) = w.first() else {
        return false;
    };
    let digit_at = |k: usize| w.get(k).is_some_and(|&c| is_digit(c));
    let ok = is_digit(first) || (matches!(first, b'-' | b'+' | b'.') && digit_at(1));
    ok && std::str::from_utf8(w).is_ok_and(|s| s.parse::<f64>().is_ok())
}

pub(super) fn json(line: &str, out: &mut Vec<Span>) -> LineState {
    let b = line.as_bytes();
    let n = b.len();
    let mut i = 0;
    while i < n {
        let c = b[i];
        if c == b'"' {
            let end = closing(b, b'"', i + 1).map_or(n, |e| e + 1);
            let k = skip_spaces(b, end);
            let kind = if b.get(k) == Some(&b':') { SyntaxKind::Key } else { SyntaxKind::String };
            push(out, i, end.min(n), kind);
            i = end;
        } else if c == b'/' && b.get(i + 1) == Some(&b'/') {
            push(out, i, n, SyntaxKind::Comment);
            break;
        } else if is_digit(c) || (c == b'-' && b.get(i + 1).is_some_and(|&x| is_digit(x))) {
            let mut j = i + 1;
            while j < n && (is_digit(b[j]) || matches!(b[j], b'.' | b'e' | b'E' | b'+' | b'-')) {
                j += 1;
            }
            push(out, i, j, SyntaxKind::Number);
            i = j;
        } else if is_ident_start(c) {
            let mut j = i + 1;
            while j < n && is_ident(b[j]) {
                j += 1;
            }
            if matches!(&b[i..j], b"true" | b"false" | b"null") {
                push(out, i, j, SyntaxKind::Keyword);
            }
            i = j;
        } else {
            i += 1;
        }
    }
    super::START
}

pub(super) fn yaml(line: &str, out: &mut Vec<Span>) -> LineState {
    let b = line.as_bytes();
    let n = b.len();
    let mut i = skip_spaces(b, 0);
    if i < n && b[i] == b'#' {
        push(out, i, n, SyntaxKind::Comment);
        return super::START;
    }
    if b[i..].starts_with(b"---") || b[i..].starts_with(b"...") {
        push(out, i, n, SyntaxKind::Comment);
        return super::START;
    }
    while i + 1 < n && b[i] == b'-' && b[i + 1] == b' ' {
        push(out, i, i + 1, SyntaxKind::Keyword);
        i = skip_spaces(b, i + 2);
    }
    let mut k = i;
    while k < n && !matches!(b[k], b':' | b'"' | b'\'' | b'#') {
        k += 1;
    }
    if k < n && k > i && b[k] == b':' && (k + 1 == n || b[k + 1] == b' ') {
        let mut e = k;
        while e > i && b[e - 1] == b' ' {
            e -= 1;
        }
        push(out, i, e, SyntaxKind::Key);
        i = k + 1;
    }
    while i < n {
        let c = b[i];
        if c == b'#' && (i == 0 || b[i - 1] == b' ') {
            push(out, i, n, SyntaxKind::Comment);
            break;
        }
        if c == b'"' || c == b'\'' {
            let end = closing(b, c, i + 1).map_or(n, |e| e + 1);
            push(out, i, end.min(n), SyntaxKind::String);
            i = end;
            continue;
        }
        if matches!(c, b' ' | b'[' | b'{' | b',' | b']' | b'}') {
            i += 1;
            continue;
        }
        let mut j = i;
        while j < n && !matches!(b[j], b' ' | b',' | b']' | b'}') {
            j += 1;
        }
        if j == i {
            i += 1;
            continue;
        }
        let w = &b[i..j];
        if is_literal(w) {
            push(out, i, j, SyntaxKind::Keyword);
        } else if looks_numeric(w) {
            push(out, i, j, SyntaxKind::Number);
        }
        i = j;
    }
    super::START
}

pub(super) fn toml(line: &str, state: LineState, out: &mut Vec<Span>) -> LineState {
    let b = line.as_bytes();
    let n = b.len();
    let mut i;
    if state == TRIPLE || state == TRIPLE_LIT {
        let pat: &[u8] = if state == TRIPLE { b"\"\"\"" } else { b"'''" };
        match find(b, pat, 0) {
            Some(e) => {
                push(out, 0, e + 3, SyntaxKind::String);
                i = e + 3;
            }
            None => {
                push(out, 0, n, SyntaxKind::String);
                return state;
            }
        }
    } else {
        i = skip_spaces(b, 0);
        if i < n && b[i] == b'[' {
            let mut e = i;
            while e < n && b[e] != b']' {
                e += 1;
            }
            while e < n && b[e] == b']' {
                e += 1;
            }
            push(out, i, e, SyntaxKind::Type);
            i = e;
        } else {
            let mut k = i;
            while k < n && !matches!(b[k], b'=' | b'#') {
                k += 1;
            }
            if k < n && k > i && b[k] == b'=' {
                let mut e = k;
                while e > i && b[e - 1] == b' ' {
                    e -= 1;
                }
                push(out, i, e, SyntaxKind::Key);
                i = k + 1;
            }
        }
    }
    toml_values(b, i, out)
}

fn toml_values(b: &[u8], mut i: usize, out: &mut Vec<Span>) -> LineState {
    let n = b.len();
    while i < n {
        let c = b[i];
        if c == b'#' {
            push(out, i, n, SyntaxKind::Comment);
            break;
        }
        if c == b'"' || c == b'\'' {
            let triple: &[u8] = if c == b'"' { b"\"\"\"" } else { b"'''" };
            if b[i..].starts_with(triple) {
                match find(b, triple, i + 3) {
                    Some(e) => {
                        push(out, i, e + 3, SyntaxKind::String);
                        i = e + 3;
                        continue;
                    }
                    None => {
                        push(out, i, n, SyntaxKind::String);
                        return if c == b'"' { TRIPLE } else { TRIPLE_LIT };
                    }
                }
            }
            let end = if c == b'"' { closing(b, c, i + 1) } else { find(b, b"'", i + 1) };
            let end = end.map_or(n, |e| e + 1);
            push(out, i, end.min(n), SyntaxKind::String);
            i = end;
            continue;
        }
        let signed = matches!(c, b'+' | b'-') && b.get(i + 1).is_some_and(|&x| is_digit(x));
        if is_digit(c) || signed {
            let mut j = i + 1;
            while j < n && (is_ident(b[j]) || matches!(b[j], b'.' | b':' | b'-' | b'+')) {
                j += 1;
            }
            push(out, i, j, SyntaxKind::Number);
            i = j;
            continue;
        }
        if is_ident_start(c) {
            let mut j = i + 1;
            while j < n && is_ident(b[j]) {
                j += 1;
            }
            if matches!(&b[i..j], b"true" | b"false") {
                push(out, i, j, SyntaxKind::Keyword);
            }
            i = j;
            continue;
        }
        i += 1;
    }
    super::START
}

#[cfg(test)]
mod tests {
    use super::super::{Lang, START, pairs, tokenize};
    use super::*;
    use SyntaxKind::*;

    fn run(lang: Lang, line: &str) -> Vec<(&str, SyntaxKind)> {
        let (spans, _) = tokenize(lang, line, START);
        pairs(line, &spans)
    }

    #[test]
    fn json_keys_values() {
        assert_eq!(
            run(Lang::Json, "  \"name\": \"orrery\", \"n\" : -1.5e3, \"ok\": true"),
            vec![("\"name\"", Key), ("\"orrery\"", String), ("\"n\"", Key), ("-1.5e3", Number), ("\"ok\"", Key), ("true", Keyword),]
        );
        assert_eq!(run(Lang::Json, "[null, false, \"a:b\"]"), vec![("null", Keyword), ("false", Keyword), ("\"a:b\"", String)]);
        assert_eq!(run(Lang::Json, "1 // x")[1], ("// x", Comment));
    }

    #[test]
    fn json_unterminated_and_unicode() {
        assert_eq!(run(Lang::Json, "\"abc"), vec![("\"abc", String)]);
        assert_eq!(run(Lang::Json, "\"tên 😀\": \"giá\""), vec![("\"tên 😀\"", Key), ("\"giá\"", String)]);
    }

    #[test]
    fn yaml_basics() {
        assert_eq!(run(Lang::Yaml, "name: orrery # note"), vec![("name", Key), ("# note", Comment)]);
        assert_eq!(run(Lang::Yaml, "  - port: 8080"), vec![("-", Keyword), ("port", Key), ("8080", Number)]);
        assert_eq!(run(Lang::Yaml, "on: Yes"), vec![("on", Key), ("Yes", Keyword)]);
        assert_eq!(run(Lang::Yaml, "# c"), vec![("# c", Comment)]);
        assert_eq!(run(Lang::Yaml, "---"), vec![("---", Comment)]);
        assert_eq!(run(Lang::Yaml, "k: \"v: x\""), vec![("k", Key), ("\"v: x\"", String)]);
        assert_eq!(run(Lang::Yaml, "k: [1, null, inf]"), vec![("k", Key), ("1", Number), ("null", Keyword)]);
        assert_eq!(run(Lang::Yaml, "url: http://a:b"), vec![("url", Key)]);
    }

    #[test]
    fn toml_basics() {
        assert_eq!(run(Lang::Toml, "[package] # c"), vec![("[package]", Type), ("# c", Comment)]);
        assert_eq!(run(Lang::Toml, "[[bin]]"), vec![("[[bin]]", Type)]);
        assert_eq!(run(Lang::Toml, "name = \"x\"  # n"), vec![("name", Key), ("\"x\"", String), ("# n", Comment)]);
        assert_eq!(run(Lang::Toml, "a.b = [1, 2.5, true]"), vec![("a.b", Key), ("1", Number), ("2.5", Number), ("true", Keyword),]);
        assert_eq!(run(Lang::Toml, "t = 1979-05-27T07:32:00Z"), vec![("t", Key), ("1979-05-27T07:32:00Z", Number)]);
        assert_eq!(run(Lang::Toml, "p = 'C:\\x'"), vec![("p", Key), ("'C:\\x'", String)]);
    }

    #[test]
    fn toml_multiline_strings_carry_state() {
        let (spans, st) = tokenize(Lang::Toml, "d = \"\"\"abc", START);
        assert_eq!(st, TRIPLE);
        assert_eq!(pairs("d = \"\"\"abc", &spans)[1], ("\"\"\"abc", String));
        let line = "def\"\"\" # end";
        let (spans, st) = tokenize(Lang::Toml, line, TRIPLE);
        assert_eq!(st, START);
        assert_eq!(pairs(line, &spans), vec![("def\"\"\"", String), ("# end", Comment)]);
        let (spans, st) = tokenize(Lang::Toml, "x = [1]", TRIPLE);
        assert_eq!((spans.len(), st), (1, TRIPLE));
        let (_, st) = tokenize(Lang::Toml, "d = '''abc", START);
        assert_eq!(st, TRIPLE_LIT);
        let (_, st) = tokenize(Lang::Toml, "z'''", TRIPLE_LIT);
        assert_eq!(st, START);
        let (_, st) = tokenize(Lang::Toml, "z\"\"\"", TRIPLE_LIT);
        assert_eq!(st, TRIPLE_LIT);
    }

    #[test]
    fn toml_unicode_and_unterminated() {
        assert_eq!(run(Lang::Toml, "tên = \"Việt 😀"), vec![("tên", Key), ("\"Việt 😀", String)]);
        assert_eq!(run(Lang::Toml, "'"), vec![("'", String)]);
        assert_eq!(run(Lang::Toml, "="), vec![]);
    }
}
