use core_vm::editor::encoding::*;
use core_vm::editor::minimap::*;
use core_vm::editor::session::*;
use core_vm::json_tree::{parse_tree, parse_yaml_tree, TREE_DEPTH_MAX, TREE_INPUT_MAX};

#[test]
fn bom_detection() {
    assert_eq!(detect_bom(b"\xEF\xBB\xBFhi"), (TextEncoding::Utf8Bom, 3));
    assert_eq!(detect_bom(b"\xFF\xFEh\0"), (TextEncoding::Utf16Le, 2));
    assert_eq!(detect_bom(b"\xFE\xFF\0h"), (TextEncoding::Utf16Be, 2));
    assert_eq!(detect_bom(b"plain"), (TextEncoding::Utf8, 0));
    assert_eq!(detect_bom(b""), (TextEncoding::Utf8, 0));
}

#[test]
fn decode_utf8_variants() {
    let d = decode_text("a\r\nb\r\n".as_bytes()).unwrap();
    assert_eq!((d.text.as_str(), d.encoding, d.line_ending, d.mixed_endings), ("a\nb\n", TextEncoding::Utf8, LineEnding::Crlf, false));
    let d = decode_text(b"\xEF\xBB\xBFx\ny").unwrap();
    assert_eq!((d.text.as_str(), d.encoding, d.line_ending), ("x\ny", TextEncoding::Utf8Bom, LineEnding::Lf));
    assert!(decode_text(b"\xff\xfe\xfa").is_none());
    assert!(decode_text(b"a\0b").is_none());
    assert!(decode_text(b"\xC3\x28").is_none());
    assert_eq!(decode_text(b"").unwrap().text, "");
}

#[test]
fn decode_utf16_both_orders() {
    let le = encode_text("h\u{e9}llo \u{1F600}", TextEncoding::Utf16Le, LineEnding::Lf);
    let be = encode_text("h\u{e9}llo \u{1F600}", TextEncoding::Utf16Be, LineEnding::Lf);
    assert_eq!(decode_text(&le).unwrap().text, "h\u{e9}llo \u{1F600}");
    assert_eq!(decode_text(&be).unwrap().encoding, TextEncoding::Utf16Be);
    assert!(decode_text(&[0xFF, 0xFE, 0x61]).is_none());
    assert!(decode_text(&[0xFF, 0xFE, 0x00, 0xD8]).is_none());
}

#[test]
fn line_endings() {
    assert_eq!(detect_line_ending("a\nb\nc"), (LineEnding::Lf, false));
    assert_eq!(detect_line_ending("a\r\nb\r\nc\n"), (LineEnding::Crlf, true));
    assert_eq!(detect_line_ending("a\rb\rc"), (LineEnding::Cr, false));
    assert_eq!(detect_line_ending("none"), (LineEnding::Lf, false));
    assert_eq!(count_line_endings("a\r\nb\nc\rd"), (1, 1, 1));
    assert_eq!(normalize_to_lf("a\r\nb\rc\n"), "a\nb\nc\n");
    assert_eq!(apply_line_ending("a\r\nb\n", LineEnding::Crlf), "a\r\nb\r\n");
    assert_eq!(apply_line_ending("a\nb", LineEnding::Cr), "a\rb");
    assert_eq!(LineEnding::Crlf.label(), "CRLF");
    assert_eq!(TextEncoding::Utf16Le.label(), "UTF-16 LE");
}

#[test]
fn round_trip_keeps_bytes() {
    for bytes in [b"\xEF\xBB\xBFone\r\ntwo\r\n".to_vec(), b"x\ny\n".to_vec(), encode_text("\u{e9}\r\n", TextEncoding::Utf16Be, LineEnding::Crlf)] {
        let d = decode_text(&bytes).unwrap();
        assert_eq!(encode_text(&d.text, d.encoding, d.line_ending), bytes);
    }
    assert!(is_editable_encoding(b"ok"));
    assert!(!is_editable_encoding(b"\xff\xff"));
}

#[test]
fn session_dirty_and_debounce() {
    let mut s = EditorSession::new();
    assert!(!s.is_dirty());
    assert_eq!(s.due_in(0.0, AUTOSAVE_DELAY_MS), None);
    assert!(s.edit(1000.0));
    assert!(!s.edit(1200.0));
    assert!(s.is_dirty());
    assert_eq!(s.due_in(1300.0, 1500.0), Some(1400.0));
    assert!(!s.should_save(2000.0, 1500.0));
    assert!(s.should_save(2700.0, 1500.0));
    let rev = s.begin_save().unwrap();
    assert_eq!(s.begin_save(), None);
    assert_eq!(s.due_in(9000.0, 1500.0), None);
    s.edit(2800.0);
    s.finish_save(rev, true);
    assert!(s.is_dirty());
    assert!(s.needs_resave());
    let rev2 = s.begin_save().unwrap();
    s.finish_save(rev2, true);
    assert!(!s.is_dirty());
}

#[test]
fn session_failure_and_clean() {
    let mut s = EditorSession::new();
    s.edit(0.0);
    let rev = s.begin_save().unwrap();
    s.finish_save(rev, false);
    assert!(s.failed && s.is_dirty());
    assert_eq!(s.due_in(10_000.0, 1500.0), None);
    assert!(!s.needs_resave());
    s.finish_save(rev + 5, true);
    assert!(s.is_dirty());
    s.edit(20_000.0);
    assert!(!s.failed);
    s.mark_clean();
    assert!(!s.is_dirty() && s.saving.is_none());
}

fn rows(n: usize, len: usize) -> Vec<MinimapRow> {
    vec![MinimapRow { length: len, tone: MinimapTone::Plain }; n]
}

#[test]
fn minimap_bands() {
    assert!(bands(&[], 10).is_empty());
    assert!(bands(&rows(3, 5), 0).is_empty());
    let b = bands(&rows(10, 50), 240);
    assert_eq!(b.len(), 10);
    assert_eq!((b[0].first, b[0].count, b[0].weight), (0, 1, 0.5));
    let mut r = rows(10, 400);
    r[3].tone = MinimapTone::Added;
    r[4].tone = MinimapTone::Removed;
    r[9].tone = MinimapTone::Matched;
    let b = bands(&r, 3);
    assert_eq!(b.iter().map(|x| x.count).collect::<Vec<_>>(), vec![4, 4, 2]);
    assert_eq!(b[0].tone, MinimapTone::Added);
    assert_eq!(b[1].tone, MinimapTone::Removed);
    assert_eq!(b[2].tone, MinimapTone::Matched);
    assert_eq!(b[0].weight, 1.0);
}

#[test]
fn minimap_geometry() {
    assert!(fits(10, 2.0, 20.0));
    assert!(!fits(11, 2.0, 20.0));
    assert!(!fits(1, 2.0, 0.0));
    assert_eq!(line_at_fraction(0.5, 10), 5);
    assert_eq!(line_at_fraction(1.5, 10), 9);
    assert_eq!(line_at_fraction(-1.0, 10), 0);
    assert_eq!(line_at_fraction(f64::NAN, 10), 0);
    assert_eq!(line_at_fraction(0.5, 0), 0);
    assert_eq!(visible_range(5, 30.0, 10.0, 100), 5..8);
    assert_eq!(visible_range(99, 30.0, 10.0, 100), 99..100);
    assert_eq!(visible_range(500, 30.0, 10.0, 100), 99..100);
    assert_eq!(visible_range(0, 0.0, 10.0, 100), 0..1);
    assert_eq!(visible_range(0, 30.0, 0.0, 100), 0..0);
}

#[test]
fn yaml_parses_to_json_tree() {
    let v = parse_yaml_tree("name: orrery\nlist:\n  - 1\n  - two\nnested:\n  ok: true\n").unwrap();
    assert_eq!(v["name"], "orrery");
    assert_eq!(v["list"][0], 1);
    assert_eq!(v["list"][1], "two");
    assert_eq!(v["nested"]["ok"], true);
    assert_eq!(parse_yaml_tree("\u{feff}a: 1").unwrap()["a"], 1);
    assert!(parse_yaml_tree("a: [1, 2").is_err());
    assert!(parse_yaml_tree("a: 1\n---\nb: 2\n").is_err());
    assert_eq!(parse_yaml_tree("").unwrap(), serde_json::Value::Null);
}

#[test]
fn yaml_anchors_and_limits() {
    let v = parse_tree("yaml", "base: &b\n  x: 1\ncopy: *b\n").unwrap();
    assert_eq!(v["copy"]["x"], 1);
    assert!(parse_tree("yaml", &"a".repeat(TREE_INPUT_MAX + 1)).is_err());
    assert!(parse_tree("json", &format!("\"{}\"", "a".repeat(TREE_INPUT_MAX))).is_err());
    let deep = format!("{}1{}", "[".repeat(TREE_DEPTH_MAX + 1), "]".repeat(TREE_DEPTH_MAX + 1));
    assert!(parse_tree("json", &deep).is_err());
    assert!(parse_tree("yaml", &deep).is_err());
    let ok = format!("{}1{}", "[".repeat(TREE_DEPTH_MAX - 1), "]".repeat(TREE_DEPTH_MAX - 1));
    assert!(parse_tree("json", &ok).is_ok());
    let bomb = "a: &a [x,x,x,x,x,x,x,x,x]\nb: &b [*a,*a,*a,*a,*a,*a,*a,*a,*a]\nc: &c [*b,*b,*b,*b,*b,*b,*b,*b,*b]\nd: &d [*c,*c,*c,*c,*c,*c,*c,*c,*c]\ne: &e [*d,*d,*d,*d,*d,*d,*d,*d,*d]\nf: &f [*e,*e,*e,*e,*e,*e,*e,*e,*e]\ng: &g [*f,*f,*f,*f,*f,*f,*f,*f,*f]\nh: &h [*g,*g,*g,*g,*g,*g,*g,*g,*g]\ni: [*h,*h,*h,*h,*h,*h,*h,*h,*h]\n";
    let started = std::time::Instant::now();
    assert!(parse_tree("yaml", bomb).is_err());
    assert!(started.elapsed().as_secs() < 5);
}

#[test]
fn yaml_alias_bomb_hits_node_limit_fast() {
    let mut y = String::from("l0: &l0 [x,x,x,x,x,x,x,x,x,x]\n");
    for i in 1..9 {
        let refs = vec![format!("*l{}", i - 1); 10].join(",");
        y.push_str(&format!("l{i}: &l{i} [{refs}]\n"));
    }
    let started = std::time::Instant::now();
    assert!(parse_tree("yaml", &y).is_err());
    assert!(started.elapsed().as_secs() < 2);
    let big = "a: b\n".repeat(60_000);
    assert!(parse_tree("yaml", &big).unwrap_err().contains("larger"));
}

#[test]
fn yaml_non_string_keys_do_not_panic() {
    let _ = parse_tree("yaml", "? [1, 2]\n: v\n");
    let a = parse_tree("yaml", "1: a\ntrue: b\n").unwrap();
    assert_eq!(a["1"], "a");
    assert_eq!(a["true"], "b");
}
