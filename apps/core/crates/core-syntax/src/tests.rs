use super::*;

fn scope_at(lang: &str, src: &str, needle: &str) -> Option<Scope> {
    let at = src.find(needle).expect("needle");
    highlight(lang, src, 0..src.len())
        .into_iter()
        .find(|s| s.start <= at && at < s.end)
        .map(|s| s.scope)
}

struct Case {
    lang: &'static str,
    src: &'static str,
    probes: &'static [(&'static str, Scope)],
}

const CASES: &[Case] = &[
    Case { lang: "rust", src: "// hi\nfn main() { let x = 42; let s = \"a\"; }\n", probes: &[("// hi", Scope::Comment), ("fn ", Scope::Keyword), ("42", Scope::Number), ("\"a\"", Scope::String)] },
    Case { lang: "js", src: "// hi\nconst x = 42;\nfunction foo() { return 'a'; }\n", probes: &[("// hi", Scope::Comment), ("const", Scope::Keyword), ("42", Scope::Number), ("'a'", Scope::String), ("foo", Scope::Func)] },
    Case { lang: "ts", src: "// hi\ninterface A { b: number }\nconst x: A = null as any;\n", probes: &[("// hi", Scope::Comment), ("interface", Scope::Keyword), ("number", Scope::Type)] },
    Case { lang: "tsx", src: "const a = <div className=\"x\">hi</div>;\n", probes: &[("const", Scope::Keyword), ("\"x\"", Scope::String)] },
    Case { lang: "py", src: "# hi\ndef foo():\n    return 'a' + 1\n", probes: &[("# hi", Scope::Comment), ("def", Scope::Keyword), ("foo", Scope::Func), ("'a'", Scope::String), ("1\n", Scope::Number)] },
    Case { lang: "json", src: "{\"k\": \"v\", \"n\": 12, \"t\": true}", probes: &[("\"v\"", Scope::String), ("12", Scope::Number)] },
    Case { lang: "html", src: "<!-- c --><div class=\"a\">x</div>", probes: &[("<!-- c -->", Scope::Comment), ("div", Scope::Keyword), ("a\">", Scope::String)] },
    Case { lang: "css", src: "/* c */\na { color: red; width: 10px }\n", probes: &[("/* c */", Scope::Comment), ("10", Scope::Number)] },
    Case { lang: "sh", src: "# hi\nif true; then echo \"a\"; fi\n", probes: &[("# hi", Scope::Comment), ("if", Scope::Keyword), ("\"a\"", Scope::String)] },
    Case { lang: "go", src: "// hi\nfunc main() { x := 42; s := \"a\" }\n", probes: &[("// hi", Scope::Comment), ("func", Scope::Keyword), ("42", Scope::Number), ("\"a\"", Scope::String)] },
    Case { lang: "java", src: "// hi\nclass A { int f() { return 42; } String s = \"a\"; }\n", probes: &[("// hi", Scope::Comment), ("class", Scope::Keyword), ("42", Scope::Number), ("\"a\"", Scope::String)] },
    Case { lang: "c", src: "// hi\nint main() { return 42; }\nchar *s = \"a\";\n", probes: &[("// hi", Scope::Comment), ("return", Scope::Keyword), ("42", Scope::Number), ("\"a\"", Scope::String)] },
    Case { lang: "cpp", src: "// hi\nclass A { public: int f() { return 42; } };\nauto s = \"a\";\n", probes: &[("// hi", Scope::Comment), ("class", Scope::Keyword), ("42", Scope::Number), ("\"a\"", Scope::String)] },
    Case { lang: "yaml", src: "# hi\nk: \"v\"\nn: 12\n", probes: &[("# hi", Scope::Comment), ("\"v\"", Scope::String)] },
    Case { lang: "toml", src: "# hi\n[t]\nk = \"v\"\nn = 12\n", probes: &[("# hi", Scope::Comment), ("\"v\"", Scope::String), ("12", Scope::Number)] },
    Case { lang: "md", src: "# Title\n\n```js\nx\n```\n", probes: &[("Title", Scope::Keyword)] },
    Case { lang: "xml", src: "<!-- c --><a b=\"1\">x</a>", probes: &[("<!-- c -->", Scope::Comment), ("1\"", Scope::String)] },
    Case { lang: "scss", src: "// c\n$a: 8px;\n.b { color: red; width: 10px }\n", probes: &[("// c", Scope::Comment), ("10", Scope::Number)] },
    Case { lang: "less", src: "// c\n@a: 8px;\n.b { color: red; width: 10px }\n", probes: &[("// c", Scope::Comment), ("10", Scope::Number)] },
    Case { lang: "kt", src: "// c\nfun f(): Int { val s = \"a\"; return 42 }\n", probes: &[("// c", Scope::Comment), ("fun", Scope::Keyword), ("\"a\"", Scope::String), ("42", Scope::Number)] },
    Case { lang: "swift", src: "// c\nfunc f() -> Int { let s = \"a\"; return 42 }\n", probes: &[("// c", Scope::Comment), ("func", Scope::Keyword), ("\"a\"", Scope::String), ("42", Scope::Number)] },
    Case { lang: "cs", src: "// c\nclass A { int F() { return 42; } string s = \"a\"; }\n", probes: &[("// c", Scope::Comment), ("class", Scope::Keyword), ("\"a\"", Scope::String), ("42", Scope::Number)] },
    Case { lang: "php", src: "<?php\n// c\nfunction f() { return 42; }\n$s = \"a\";\n", probes: &[("// c", Scope::Comment), ("function", Scope::Keyword), ("42", Scope::Number)] },
    Case { lang: "rb", src: "# c\ndef f\n  return 42\nend\ns = 'a'\n", probes: &[("# c", Scope::Comment), ("def", Scope::Keyword), ("42", Scope::Number), ("'a'", Scope::String)] },
    Case { lang: "sql", src: "-- c\nSELECT a FROM t WHERE b = 42 AND c = 'x';\n", probes: &[("-- c", Scope::Comment), ("SELECT", Scope::Keyword), ("42", Scope::Number), ("'x'", Scope::String)] },
    Case { lang: "lua", src: "-- c\nlocal s = \"a\"\nreturn 42\n", probes: &[("-- c", Scope::Comment), ("local", Scope::Keyword), ("\"a\"", Scope::String), ("42", Scope::Number)] },
    Case { lang: "dart", src: "// c\nvoid main() { var s = 'a'; print(42); }\n", probes: &[("// c", Scope::Comment), ("void", Scope::Type), ("'a'", Scope::String), ("42", Scope::Number)] },
    Case { lang: "ps1", src: "# c\nfunction F { $s = \"a\"; return 42 }\n", probes: &[("# c", Scope::Comment), ("function", Scope::Keyword), ("\"a\"", Scope::String), ("42", Scope::Number)] },
    Case { lang: "diff", src: "--- a/x\n+++ b/x\n@@ -1 +1 @@\n-old\n+new\n", probes: &[("-old", Scope::Keyword), ("+new", Scope::String)] },
    Case { lang: "ini", src: "; c\n[s]\nk = v\n", probes: &[("; c", Scope::Comment), ("s]", Scope::Type)] },
    Case { lang: "makefile", src: "# c\nall: a\n\techo hi\n", probes: &[("# c", Scope::Comment)] },
    Case { lang: "bat", src: "REM c\nset A=1\nif exist x echo hi\n", probes: &[("REM c", Scope::Comment)] },
];

#[test]
fn golden_scopes_all_languages() {
    assert_eq!(CASES.len(), SUPPORTED.len());
    for c in CASES {
        for (needle, want) in c.probes {
            assert_eq!(scope_at(c.lang, c.src, needle), Some(*want), "{} {:?}", c.lang, needle);
        }
    }
}

#[test]
fn every_lang_builds_query() {
    for l in SUPPORTED {
        assert!(Highlighter::new(l).is_some(), "{}", l.id());
    }
}

#[test]
fn aliases_resolve() {
    assert_eq!(Lang::from_name(".RS"), Some(Lang::Rust));
    assert_eq!(Lang::from_name("jsx"), Some(Lang::JavaScript));
    assert_eq!(Lang::from_name("svg"), Some(Lang::Xml));
    assert_eq!(Lang::from_name("zig"), None);
    assert!(highlight("zig", "x", 0..1).is_empty());
}

#[test]
fn range_is_clipped() {
    let src = "// a\nfn main() {}\n";
    let all = highlight("rust", src, 0..src.len());
    let part = highlight("rust", src, 5..src.len());
    assert!(all.iter().any(|s| s.start == 0));
    assert!(part.iter().all(|s| s.start >= 5 && s.end <= src.len()));
    assert!(highlight("rust", src, 3..3).is_empty());
    assert!(!highlight("rust", src, 0..9999).is_empty());
}

#[test]
fn spans_sorted_non_overlapping() {
    let src = "const x = 1;\nfunction f(a) { return `t${a}`; }\n";
    let spans = highlight("js", src, 0..src.len());
    for w in spans.windows(2) {
        assert!(w[0].end <= w[1].start);
    }
}

#[test]
fn incremental_edit_matches_full_parse() {
    let base = "fn a() {}\nfn b() { let x = 1; }\n";
    let mut h = Highlighter::new(Lang::Rust).unwrap();
    h.set_text(base);
    let at = base.find("1;").unwrap();
    assert!(h.edit(at, 1, "\"s\""));
    assert!(h.edit(0, 0, "// c\n"));
    assert!(h.edit(5, 2, ""));
    let text = h.text().to_string();
    let full = highlight("rust", &text, 0..text.len());
    assert_eq!(h.highlight(0..text.len()), full);
}

#[test]
fn edit_rejects_bad_bounds() {
    let mut h = Highlighter::new(Lang::Rust).unwrap();
    h.set_text("é");
    assert!(!h.edit(1, 0, "x"));
    assert!(!h.edit(0, 99, "x"));
}

#[test]
fn size_limit_plain() {
    let big = "a".repeat(MAX_HIGHLIGHT_CHARS + 1);
    assert!(!within_limit(&big));
    assert!(highlight("js", &big, 0..10).is_empty());
    assert!(within_limit("let a = 1"));
}

#[test]
fn scope_tokens_cover_theme() {
    let tokens: Vec<_> = Scope::ALL.iter().map(|s| s.token()).collect();
    assert!(tokens.contains(&"syn-keyword") && tokens.contains(&"syn-func") && tokens.contains(&"well-ink"));
}

