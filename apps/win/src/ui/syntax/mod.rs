mod code;
mod data;
mod engine;
mod lex;
mod markdown;
mod words;

pub use engine::CodeSyntax;
use std::ops::Range;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Lang {
    Swift,
    Kotlin,
    Rust,
    TypeScript,
    JavaScript,
    Json,
    Markdown,
    Yaml,
    Toml,
}

impl Lang {
    pub fn detect(path: &str) -> Option<Lang> {
        let name = path.rsplit(['/', '\\']).next().unwrap_or(path);
        if name.eq_ignore_ascii_case("Cargo.lock") {
            return Some(Lang::Toml);
        }
        let (_, ext) = name.rsplit_once('.')?;
        let ext = ext.to_ascii_lowercase();
        Some(match ext.as_str() {
            "swift" => Lang::Swift,
            "kt" | "kts" => Lang::Kotlin,
            "rs" => Lang::Rust,
            "ts" | "tsx" | "mts" | "cts" => Lang::TypeScript,
            "js" | "jsx" | "mjs" | "cjs" => Lang::JavaScript,
            "json" | "jsonc" | "jsonl" => Lang::Json,
            "md" | "markdown" | "mdx" => Lang::Markdown,
            "yml" | "yaml" => Lang::Yaml,
            "toml" => Lang::Toml,
            _ => return None,
        })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SyntaxKind {
    Keyword,
    String,
    Comment,
    Number,
    Type,
    Function,
    Key,
    Punct,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Span {
    pub range: Range<usize>,
    pub kind: SyntaxKind,
}

pub type LineState = u8;
pub const START: LineState = 0;
pub const MAX_LINE: usize = 4096;

const BLOCK: LineState = 1;
const TRIPLE: LineState = 2;
const FENCE: LineState = 3;
const TEMPLATE: LineState = 4;
const TRIPLE_LIT: LineState = 5;

fn scan(lang: Lang, line: &str, state: LineState, out: &mut Vec<Span>) -> LineState {
    if line.len() > MAX_LINE {
        return state;
    }
    match lang {
        Lang::Json => data::json(line, out),
        Lang::Yaml => data::yaml(line, out),
        Lang::Toml => data::toml(line, state, out),
        Lang::Markdown => markdown::scan(line, state, out),
        _ => code::scan(lang, line, state, out),
    }
}

pub fn tokenize(lang: Lang, line: &str, state: LineState) -> (Vec<Span>, LineState) {
    let mut out = Vec::new();
    let next = scan(lang, line, state, &mut out);
    (out, next)
}

pub fn line_states<'a>(lang: Lang, lines: impl IntoIterator<Item = &'a str>) -> Vec<LineState> {
    let iter = lines.into_iter();
    let mut states = Vec::with_capacity(iter.size_hint().0);
    let mut scratch = Vec::new();
    let mut state = START;
    for line in iter {
        states.push(state);
        scratch.clear();
        state = scan(lang, line, state, &mut scratch);
    }
    states
}

fn push(out: &mut Vec<Span>, start: usize, end: usize, kind: SyntaxKind) {
    if end > start {
        out.push(Span { range: start..end, kind });
    }
}

fn find(b: &[u8], pat: &[u8], from: usize) -> Option<usize> {
    if pat.is_empty() || b.len() < pat.len() {
        return None;
    }
    let first = pat[0];
    let last = b.len() - pat.len();
    let mut i = from;
    while i <= last {
        if b[i] == first && &b[i..i + pat.len()] == pat {
            return Some(i);
        }
        i += 1;
    }
    None
}

fn closing(b: &[u8], quote: u8, from: usize) -> Option<usize> {
    let mut i = from;
    while i < b.len() {
        if b[i] == b'\\' {
            i += 2;
            continue;
        }
        if b[i] == quote {
            return Some(i);
        }
        i += 1;
    }
    None
}

fn is_digit(c: u8) -> bool {
    c.is_ascii_digit()
}

fn is_ident_start(c: u8) -> bool {
    c.is_ascii_alphabetic() || c == b'_' || c == b'$' || c >= 0x80
}

fn is_ident(c: u8) -> bool {
    is_ident_start(c) || is_digit(c)
}

fn skip_spaces(b: &[u8], mut i: usize) -> usize {
    while i < b.len() && (b[i] == b' ' || b[i] == b'\t') {
        i += 1;
    }
    i
}

#[cfg(test)]
fn pairs<'a>(line: &'a str, spans: &[Span]) -> Vec<(&'a str, SyntaxKind)> {
    spans.iter().map(|s| (&line[s.range.clone()], s.kind)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detect_by_extension() {
        let cases = [
            ("a/b.swift", Lang::Swift),
            ("x.kt", Lang::Kotlin),
            ("x.KTS", Lang::Kotlin),
            ("src/main.rs", Lang::Rust),
            ("a.ts", Lang::TypeScript),
            ("a.tsx", Lang::TypeScript),
            ("a.mts", Lang::TypeScript),
            ("a.cts", Lang::TypeScript),
            ("a.js", Lang::JavaScript),
            ("a.JSX", Lang::JavaScript),
            ("a.mjs", Lang::JavaScript),
            ("a.cjs", Lang::JavaScript),
            ("a.json", Lang::Json),
            ("a.jsonc", Lang::Json),
            ("a.jsonl", Lang::Json),
            ("README.md", Lang::Markdown),
            ("a.markdown", Lang::Markdown),
            ("a.mdx", Lang::Markdown),
            ("a.yml", Lang::Yaml),
            ("C:\\x\\a.YAML", Lang::Yaml),
            ("Cargo.toml", Lang::Toml),
            ("dir/Cargo.lock", Lang::Toml),
        ];
        for (p, l) in cases {
            assert_eq!(Lang::detect(p), Some(l), "{p}");
        }
        assert_eq!(Lang::detect("Makefile"), None);
        assert_eq!(Lang::detect("a.txt"), None);
        assert_eq!(Lang::detect(""), None);
    }

    #[test]
    fn long_line_is_skipped() {
        let line = "a".repeat(MAX_LINE + 1);
        let (spans, state) = tokenize(Lang::Rust, &line, BLOCK);
        assert!(spans.is_empty());
        assert_eq!(state, BLOCK);
        let ok = "let x = 1;".to_string() + &" ".repeat(MAX_LINE - 10);
        assert!(!tokenize(Lang::Rust, &ok, START).0.is_empty());
    }

    #[test]
    fn line_states_len_and_carry() {
        let lines = ["a", "/* open", "inside", "close */ b", "c"];
        let st = line_states(Lang::Rust, lines);
        assert_eq!(st, vec![START, START, BLOCK, BLOCK, START]);
        assert!(line_states(Lang::Rust, std::iter::empty::<&str>()).is_empty());
    }

    #[test]
    fn never_panics_on_odd_text() {
        let samples = [
            "",
            "'",
            "\"",
            "`",
            "\"\"\"",
            "/*",
            "//",
            "Tiếng Việt: \"xin chào\" // đây là chú thích",
            "let s = \"😀 unterminated",
            "'😀' 'é' '\\u{1F600}' '\\",
            "\\",
            "\"\\",
            "key: \"giá trị 😀",
            "😀: 1",
            "[é",
            "```😀",
            "# tiêu đề 😀",
            "`😀",
            "[x](😀",
            "- 😀: ",
            "0x😀 1.😀 1e+😀",
            "@😀 #😀 #[😀",
        ];
        let langs = [Lang::Swift, Lang::Kotlin, Lang::Rust, Lang::TypeScript, Lang::JavaScript, Lang::Json, Lang::Markdown, Lang::Yaml, Lang::Toml];
        for lang in langs {
            for state in 0..=6u8 {
                for s in samples {
                    let (spans, _) = tokenize(lang, s, state);
                    let mut prev = 0;
                    for sp in &spans {
                        assert!(sp.range.start >= prev && sp.range.end > sp.range.start);
                        assert!(s.is_char_boundary(sp.range.start), "{lang:?} {s:?}");
                        assert!(s.is_char_boundary(sp.range.end), "{lang:?} {s:?}");
                        assert!(sp.range.end <= s.len());
                        prev = sp.range.end;
                    }
                }
            }
        }
    }

    #[test]
    fn big_rust_file_is_fast_enough() {
        let chunk = "fn main() { let x = 0x1F_u32; /* c */ println!(\"hi {}\", x); } // t\n\
                     struct Foo<'a> { name: &'a str, n: i64 }\n\
                     x; /* multi\n line */ impl Foo<'_> { pub fn id(&self) -> char { 'x' } }\n\
                     let s = \"Tiếng Việt 😀\"; let t = 1.5e-3;\n";
        let mut text = String::new();
        while text.len() < 2 * 1024 * 1024 {
            text.push_str(chunk);
        }
        let lines: Vec<&str> = text.lines().collect();
        assert!(lines.len() > 10_000);
        let states = line_states(Lang::Rust, lines.iter().copied());
        assert_eq!(states.len(), lines.len());
        let mut total = 0;
        for (line, st) in lines.iter().zip(&states).take(100) {
            total += tokenize(Lang::Rust, line, *st).0.len();
        }
        assert!(total > 0);
    }
}
