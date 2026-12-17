use super::*;
use serde_json::json;

fn value(y: &str) -> Value {
    parse_yaml(y).expect("yaml").value
}

#[test]
fn maps_lists_and_scalars() {
    let y = "name: orrery # note\nversion: 1.5\ncount: 3\non: true\nnothing: ~\nitems:\n  - a\n  - 'b c'\n  - \"d\\n\"\nnested:\n  deep:\n    k: v\nempty:\nflow: [1, two, {x: 3}]\n";
    assert_eq!(
        value(y),
        json!({"name": "orrery", "version": 1.5, "count": 3, "on": true, "nothing": null, "items": ["a", "b c", "d\n"], "nested": {"deep": {"k": "v"}}, "empty": null, "flow": [1, "two", {"x": 3}]})
    );
}

#[test]
fn sequences_of_maps_and_same_indent_lists() {
    let y = "---\nsteps:\n- name: build\n  run: make\n- name: test\n  run: make test\n  env:\n    A: 1\nlist:\n  -\n    x: 1\n  - - 1\n    - 2\n";
    assert_eq!(
        value(y),
        json!({"steps": [{"name": "build", "run": "make"}, {"name": "test", "run": "make test", "env": {"A": 1}}], "list": [{"x": 1}, [1, 2]]})
    );
}

#[test]
fn urls_and_hashes_inside_values_are_text() {
    let y = "url: http://a.dev/x#frag\ntitle: \"a: b # c\"\nq: it's fine\n";
    assert_eq!(value(y), json!({"url": "http://a.dev/x#frag", "title": "a: b # c", "q": "it's fine"}));
}

#[test]
fn doubtful_syntax_is_an_error_never_a_guess() {
    let err = |y: &str| assert!(parse_yaml(y).is_err(), "{y:?}");
    err("a: 1\na: 2\n");
    err("a:\n  b: 1\n  b: 2\n");
    err("a:\n\tb: 1\n");
    err("base: &b {x: 1}\nuse: *b\n");
    err("a: &anchor 1\n");
    err("base: {x: 1}\n<<: {y: 2}\n");
    err("a: 1\n---\nb: 2\n");
    for word in ["yes", "No", "ON", "off", "y", "N"] {
        err(&format!("a: {word}\n"));
        err(&format!("a: [{word}]\n"));
    }
    for num in ["010", "00", "0x1F", "0o17", "1_000", "-007", ".inf", ".NaN"] {
        err(&format!("a: {num}\n"));
    }
}

#[test]
fn what_is_clear_is_kept_exactly() {
    assert_eq!(value("a: \"yes\"\nb: \"010\"\nc: '0x1F'\nd: 0\ne: 0.5\nf: -12\non: true\n"), json!({"a": "yes", "b": "010", "c": "0x1F", "d": 0, "e": 0.5, "f": -12, "on": true}));
    assert_eq!(value("when: 2024-01-02\nstamp: 2024-01-02T10:00:00Z\nclock: 12:30\n"), json!({"when": "2024-01-02", "stamp": "2024-01-02T10:00:00Z", "clock": "12:30"}));
    assert_eq!(value("a: \"x: y\"\nb: 'p: q # r'\nc: http://h:80/p#f\nd: v # note\n"), json!({"a": "x: y", "b": "p: q # r", "c": "http://h:80/p#f", "d": "v"}));
}

#[test]
fn quoted_text_and_flow_values_are_right_or_refused() {
    assert_eq!(value("a: \"say \\\"hi\\\" # x\"\n"), json!({"a": "say \"hi\" # x"}));
    assert_eq!(value("a: \"\\x41\"\n"), json!({"a": "A"}));
    assert_eq!(value("x: [a: b]\n"), json!({"x": [{"a": "b"}]}));
    assert!(parse_yaml("k: \"a\" \"b\"\n").is_err());
    assert!(parse_yaml("a: b: c\n").is_err());
}

#[test]
fn unsupported_or_broken_input_is_an_error_not_a_guess() {
    for bad in ["a: &x 1\n", "a:\n\tb: 1\n", "a: 1\n---\nb: 2\n", "a: 1\n  b: 2\n", "a: \"open\n", "a: [1, 2\n"] {
        assert!(parse_yaml(bad).is_err(), "{bad:?}");
    }
    assert_eq!(value(""), Value::Null);
    assert_eq!(value("# only a comment\n"), Value::Null);
}

#[test]
fn block_text_and_folded_lines_are_read() {
    assert_eq!(value("a: |\n  one\n  two\nb: >-\n  x\n  y\nc: long\n  line\n"), json!({"a": "one\ntwo\n", "b": "x y", "c": "long line"}));
}

#[test]
fn a_hostile_file_is_an_error_not_a_crash() {
    let mib = 1 << 20;
    let cases = ["[".repeat(mib), "- ".repeat(mib / 2), "{a: ".repeat(mib / 4), "? ".repeat(mib / 2), "{".repeat(mib), (0..1400).map(|i| format!("{}a:\n", " ".repeat(i))).collect(), "\"".repeat(mib), "&a ".repeat(mib / 3), "*".repeat(mib), "!".repeat(mib), "[a, ".repeat(mib / 4), "a: ".repeat(mib / 3)];
    for text in cases {
        let head: String = text.chars().take(12).collect();
        assert!(parse_yaml(&text).is_err(), "{head:?}");
    }
    assert!(parse_yaml(&format!("[{}]", "1,".repeat(NODES_MAX + 1))).is_err_and(|e| e.contains("more than")));
    assert!(parse_yaml(&format!("{}1{}", "[".repeat(DEPTH_MAX), "]".repeat(DEPTH_MAX))).is_ok());
    assert!(parse_yaml(&format!("{}1{}", "[".repeat(DEPTH_MAX + 1), "]".repeat(DEPTH_MAX + 1))).is_err());
}

#[test]
fn alias_bombs_tags_and_complex_keys_are_refused() {
    let why = |y: &str| parse_yaml(y).expect_err(y);
    assert!(why("a: &a [x, x]\nb: &b [*a, *a]\n").contains("anchors are not supported"));
    assert!(why("a: !!str 1\n").contains("tags are not supported"));
    assert!(why("? [a, b]\n: 1\n").contains("only plain text keys"));
    assert!(why("<<: {a: 1}\n").contains("merge keys"));
    assert!(why("a: 1\n---\nb: 2\n").contains("several documents"));
    assert_eq!(value("\"<<\": 1\n"), json!({"<<": 1}));
}

#[test]
fn whole_numbers_past_64_bits_are_noted_as_rounded() {
    assert_eq!(value("a: 9007199254740993\n"), json!({"a": 9_007_199_254_740_993_u64}));
    assert!(!parse_yaml("a: 18446744073709551615\n").expect("yaml").notes.rounded);
    assert!(parse_yaml("a: 123456789012345678901234567890\n").expect("yaml").notes.rounded);
}
