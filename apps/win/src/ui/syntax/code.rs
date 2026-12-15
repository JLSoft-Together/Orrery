use super::lex::{char_literal_end, hash_attr_end, ident_end, number_end};
use super::words::{Rules, is_keyword, rules};
use super::{BLOCK, Lang, LineState, Span, SyntaxKind, TEMPLATE, TRIPLE, closing, find, is_digit, is_ident, is_ident_start, push, skip_spaces};

pub(super) fn scan(lang: Lang, line: &str, state: LineState, out: &mut Vec<Span>) -> LineState {
    let Some(r) = rules(lang) else {
        return state;
    };
    let b = line.as_bytes();
    let n = b.len();
    let mut i = 0;
    match state {
        BLOCK => match find(b, b"*/", 0) {
            Some(e) => {
                push(out, 0, e + 2, SyntaxKind::Comment);
                i = e + 2;
            }
            None => {
                push(out, 0, n, SyntaxKind::Comment);
                return state;
            }
        },
        TRIPLE if r.triple => match find(b, b"\"\"\"", 0) {
            Some(e) => {
                push(out, 0, e + 3, SyntaxKind::String);
                i = e + 3;
            }
            None => {
                push(out, 0, n, SyntaxKind::String);
                return state;
            }
        },
        TEMPLATE if r.template => match closing(b, b'`', 0) {
            Some(e) => {
                push(out, 0, e + 1, SyntaxKind::String);
                i = e + 1;
            }
            None => {
                push(out, 0, n, SyntaxKind::String);
                return state;
            }
        },
        _ => {}
    }
    while i < n {
        let c = b[i];
        if c == b'/' && b.get(i + 1) == Some(&b'/') {
            push(out, i, n, SyntaxKind::Comment);
            return super::START;
        }
        if c == b'/' && b.get(i + 1) == Some(&b'*') {
            match find(b, b"*/", i + 2) {
                Some(e) => {
                    push(out, i, e + 2, SyntaxKind::Comment);
                    i = e + 2;
                    continue;
                }
                None => {
                    push(out, i, n, SyntaxKind::Comment);
                    return BLOCK;
                }
            }
        }
        if r.triple && c == b'"' && b[i..].starts_with(b"\"\"\"") {
            match find(b, b"\"\"\"", i + 3) {
                Some(e) => {
                    push(out, i, e + 3, SyntaxKind::String);
                    i = e + 3;
                    continue;
                }
                None => {
                    push(out, i, n, SyntaxKind::String);
                    return TRIPLE;
                }
            }
        }
        if c == b'"' || (c == b'\'' && r.single) || (c == b'`' && r.template) {
            match closing(b, c, i + 1) {
                Some(e) => {
                    push(out, i, e + 1, SyntaxKind::String);
                    i = e + 1;
                    continue;
                }
                None => {
                    push(out, i, n, SyntaxKind::String);
                    return if c == b'`' { TEMPLATE } else { super::START };
                }
            }
        }
        if c == b'\'' && r.char_lit {
            match char_literal_end(line, i) {
                Some(e) => {
                    push(out, i, e, SyntaxKind::String);
                    i = e;
                }
                None => i += 1,
            }
            continue;
        }
        if is_digit(c) && (i == 0 || !is_ident(b[i - 1])) {
            let j = number_end(b, i);
            push(out, i, j, SyntaxKind::Number);
            i = j;
            continue;
        }
        if c == b'@' && r.at_attr && b.get(i + 1).is_some_and(|&x| is_ident_start(x)) {
            let j = ident_end(b, i + 1);
            push(out, i, j, SyntaxKind::Keyword);
            i = j;
            continue;
        }
        if c == b'#'
            && r.hash_attr
            && let Some(j) = hash_attr_end(b, i, r)
        {
            push(out, i, j, SyntaxKind::Keyword);
            i = j;
            continue;
        }
        if is_ident_start(c) {
            let j = ident_end(b, i + 1);
            if let Some(kind) = word_kind(lang, line, i, j, r) {
                push(out, i, j, kind);
            }
            i = j;
            continue;
        }
        i += 1;
    }
    super::START
}

fn word_kind(lang: Lang, line: &str, i: usize, j: usize, r: Rules) -> Option<SyntaxKind> {
    let b = line.as_bytes();
    if line.get(i..j).is_some_and(|w| is_keyword(lang, w)) {
        return Some(SyntaxKind::Keyword);
    }
    let k = skip_spaces(b, j);
    match b.get(k) {
        Some(b'(') => return Some(SyntaxKind::Function),
        Some(b'!') if r.macros && j == k && matches!(b.get(k + 1), Some(b'(' | b'[' | b'{')) => {
            return Some(SyntaxKind::Function);
        }
        _ => {}
    }
    if b[i].is_ascii_uppercase() {
        return Some(SyntaxKind::Type);
    }
    None
}

#[cfg(test)]
mod tests {
    use super::super::{START, pairs, tokenize};
    use super::*;
    use SyntaxKind::*;

    fn run(lang: Lang, line: &str) -> Vec<(&str, SyntaxKind)> {
        let (spans, _) = tokenize(lang, line, START);
        pairs(line, &spans)
    }

    #[test]
    fn rust_basics() {
        assert_eq!(
            run(Lang::Rust, "pub fn run(x: u32) -> Foo { let n = 10u32; }"),
            vec![("pub", Keyword), ("fn", Keyword), ("run", Function), ("Foo", Type), ("let", Keyword), ("10u32", Number),]
        );
    }

    #[test]
    fn rust_macro_and_attribute() {
        assert_eq!(run(Lang::Rust, "println!(\"a\"); x != y"), vec![("println", Function), ("\"a\"", String)]);
        assert_eq!(run(Lang::Rust, "#[derive(Debug)]"), vec![("#[derive", Keyword), ("Debug", Type)]);
        assert_eq!(run(Lang::Rust, "#![allow(x)]")[0], ("#![allow", Keyword));
    }

    #[test]
    fn rust_char_vs_lifetime() {
        assert_eq!(
            run(Lang::Rust, "let c = 'a'; let d = '\\n'; let e = 'é';"),
            vec![("let", Keyword), ("'a'", String), ("let", Keyword), ("'\\n'", String), ("let", Keyword), ("'é'", String),]
        );
        assert_eq!(run(Lang::Rust, "fn f<'a>(x: &'a str) -> &'a str"), vec![("fn", Keyword)]);
    }

    #[test]
    fn line_comment_and_block_comment() {
        assert_eq!(run(Lang::Rust, "x // let y"), vec![("// let y", Comment)]);
        assert_eq!(run(Lang::Swift, "a /* b */ let"), vec![("/* b */", Comment), ("let", Keyword)]);
        let (spans, st) = tokenize(Lang::Kotlin, "val a = 1 /* open", START);
        assert_eq!(st, BLOCK);
        assert_eq!(pairs("val a = 1 /* open", &spans).last(), Some(&("/* open", Comment)));
        let (spans, st) = tokenize(Lang::Kotlin, "still */ val", BLOCK);
        assert_eq!(st, START);
        assert_eq!(pairs("still */ val", &spans), vec![("still */", Comment), ("val", Keyword)]);
        let (spans, st) = tokenize(Lang::Kotlin, "middle", BLOCK);
        assert_eq!((spans.len(), st), (1, BLOCK));
    }

    #[test]
    fn strings_and_escapes() {
        assert_eq!(run(Lang::Swift, "let s = \"a\\\"b\" + 'x'"), vec![("let", Keyword), ("\"a\\\"b\"", String)]);
        assert_eq!(run(Lang::Kotlin, "val s = 'x' + \"y\""), vec![("val", Keyword), ("'x'", String), ("\"y\"", String)]);
        assert_eq!(run(Lang::JavaScript, "const a = 'it\\'s'"), vec![("const", Keyword), ("'it\\'s'", String)]);
    }

    #[test]
    fn triple_quote_carries_state() {
        let (spans, st) = tokenize(Lang::Swift, "let s = \"\"\"abc", START);
        assert_eq!(st, TRIPLE);
        assert_eq!(pairs("let s = \"\"\"abc", &spans)[1], ("\"\"\"abc", String));
        let line = "def\"\"\" + x";
        let (spans, st) = tokenize(Lang::Swift, line, TRIPLE);
        assert_eq!(st, START);
        assert_eq!(pairs(line, &spans), vec![("def\"\"\"", String)]);
        let (spans, st) = tokenize(Lang::Kotlin, "only text", TRIPLE);
        assert_eq!((spans.len(), st), (1, TRIPLE));
        let (_, st) = tokenize(Lang::Rust, "\"\"\"x", START);
        assert_eq!(st, START);
    }

    #[test]
    fn template_string_carries_state() {
        let (spans, st) = tokenize(Lang::TypeScript, "const a = `x ${y}", START);
        assert_eq!(st, TEMPLATE);
        assert_eq!(pairs("const a = `x ${y}", &spans)[1].1, String);
        let line = "more` + 1";
        let (spans, st) = tokenize(Lang::TypeScript, line, TEMPLATE);
        assert_eq!(st, START);
        assert_eq!(pairs(line, &spans), vec![("more`", String), ("1", Number)]);
        let (_, st) = tokenize(Lang::Rust, "`", START);
        assert_eq!(st, START);
    }

    #[test]
    fn numbers() {
        assert_eq!(run(Lang::Rust, "0xFF_u8 1_000 3.14 1e-5 2.0f32 x1"), vec![("0xFF_u8", Number), ("1_000", Number), ("3.14", Number), ("1e-5", Number), ("2.0f32", Number),]);
        assert_eq!(run(Lang::Rust, "0..10"), vec![("0", Number), ("10", Number)]);
        assert_eq!(run(Lang::Rust, "1.max(2)")[1], ("max", Function));
    }

    #[test]
    fn types_and_functions() {
        assert_eq!(run(Lang::TypeScript, "class Foo extends Bar { run (a) {} }"), vec![("class", Keyword), ("Foo", Type), ("extends", Keyword), ("Bar", Type), ("run", Function),]);
        assert_eq!(run(Lang::Kotlin, "fun main() { Foo.bar() }"), vec![("fun", Keyword), ("main", Function), ("Foo", Type), ("bar", Function),]);
    }

    #[test]
    fn annotations() {
        assert_eq!(run(Lang::Kotlin, "@Composable fun A()"), vec![("@Composable", Keyword), ("fun", Keyword), ("A", Function)]);
        assert_eq!(run(Lang::Swift, "@MainActor #if DEBUG"), vec![("@MainActor", Keyword), ("#if", Keyword), ("DEBUG", Type)]);
        assert_eq!(run(Lang::TypeScript, "@Component() x"), vec![("@Component", Keyword)]);
        assert_eq!(run(Lang::Rust, "# x"), vec![]);
    }

    #[test]
    fn js_vs_ts_keywords() {
        assert_eq!(run(Lang::JavaScript, "interface")[..], []);
        assert_eq!(run(Lang::TypeScript, "interface"), vec![("interface", Keyword)]);
    }

    #[test]
    fn unicode_identifiers_and_text() {
        let line = "let tên = \"Việt 😀\"; // ghi chú";
        let spans = run(Lang::Rust, line);
        assert_eq!(spans[0], ("let", Keyword));
        assert_eq!(spans[1], ("\"Việt 😀\"", String));
        assert_eq!(spans[2], ("// ghi chú", Comment));
    }

    #[test]
    fn unterminated_inputs() {
        assert_eq!(run(Lang::Rust, "\"abc"), vec![("\"abc", String)]);
        assert_eq!(run(Lang::Rust, "\"abc\\"), vec![("\"abc\\", String)]);
        assert_eq!(run(Lang::Kotlin, "'"), vec![("'", String)]);
        assert_eq!(run(Lang::Rust, "'"), vec![]);
        assert_eq!(run(Lang::Rust, "'\\"), vec![]);
    }
}
