use term_core::copy::{in_links, selection_text, SelRange};
use term_core::links::{link_at, links_on_row, LinkTarget, OscLog};
use term_core::{ModelConfig, Platform, TermModel};

fn model(cols: u16, rows: u16) -> TermModel {
    TermModel::new(ModelConfig { cols, rows, scrollback: 200, platform: Platform::Windows })
}

fn url(u: &str) -> LinkTarget {
    LinkTarget::Url { url: u.into() }
}

const URL: &str = "https://example.com/oauth?client_id=abcdefghij&state=0123456789";

#[test]
fn plain_path_on_one_row() {
    let mut m = model(60, 5);
    m.feed(b"error at src/main.rs:42:7 here\r\n");
    let links = links_on_row(&m, 0);
    assert_eq!(links.len(), 1);
    assert_eq!(links[0].text, "src/main.rs:42:7");
    assert_eq!((links[0].start, links[0].end), ((0, 9), (0, 24)));
    assert_eq!(links[0].target, LinkTarget::File { path: "src/main.rs".into(), line: Some(42), col: Some(7) });
    assert!(link_at(&m, 0, 9).is_some());
    assert!(link_at(&m, 0, 24).is_some());
    assert!(link_at(&m, 0, 25).is_none());
    assert!(link_at(&m, 0, 8).is_none());
}

#[test]
fn soft_wrapped_url_is_one_link_on_both_rows() {
    let mut m = model(30, 6);
    m.feed(format!("{URL}\r\n").as_bytes());
    let top = links_on_row(&m, 0);
    let next = links_on_row(&m, 1);
    assert_eq!(top.len(), 1);
    assert_eq!(top[0].target, url(URL));
    assert_eq!(top[0].start, (0, 0));
    assert_eq!(top[0].end.0, 2);
    assert_eq!(next, top);
    assert_eq!(link_at(&m, 2, 0).map(|l| l.target), Some(url(URL)));
}

#[test]
fn url_cut_by_the_cli_inside_a_box_is_joined() {
    let mut m = model(40, 6);
    let a = &URL[..35];
    let b = &URL[35..];
    m.feed(format!("\u{2502} {a} \u{2502}\r\n\u{2502} {b}{} \u{2502}\r\nPress Enter\r\n", " ".repeat(35 - b.len())).as_bytes());
    let links = links_on_row(&m, 0);
    assert_eq!(links.len(), 1);
    assert_eq!(links[0].target, url(URL));
    assert_eq!(links[0].start, (0, 2));
    assert_eq!(links[0].end.0, 1);
    assert_eq!(links_on_row(&m, 1), links);
    assert!(links_on_row(&m, 2).is_empty());
}

#[test]
fn osc8_hyperlink_cells_become_links_and_plain_text_stays_text() {
    let mut m = model(50, 4);
    m.feed(b"see \x1b]8;;https://figma.com/oauth?x=1\x1b\\open this\x1b]8;;\x1b\\ then https://a.dev/z and \x1b]8;;mailto:x@y.z\x07mail\x1b]8;;\x07\r\n");
    let links = links_on_row(&m, 0);
    let texts: Vec<&str> = links.iter().map(|l| l.text.as_str()).collect();
    assert_eq!(texts, vec!["https://figma.com/oauth?x=1", "https://a.dev/z"]);
    assert_eq!((links[0].start.1, links[0].end.1), (4, 12));
    assert_eq!(link_at(&m, 0, 6).map(|l| l.target), Some(url("https://figma.com/oauth?x=1")));
    assert!(link_at(&m, 0, 40).is_none());
}

#[test]
fn links_follow_absolute_rows_after_scroll() {
    let mut m = model(40, 3);
    m.feed(b"first src/a.ts:1\r\n");
    for i in 0..10 {
        m.feed(format!("filler {i}\r\n").as_bytes());
    }
    assert!(m.total_scrolled() > 0);
    let links = links_on_row(&m, 0);
    assert_eq!(links.len(), 1);
    assert_eq!(links[0].text, "src/a.ts:1");
    assert!(links_on_row(&m, m.oldest_abs() - 1).is_empty());
}

#[test]
fn wide_chars_keep_columns_aligned() {
    let mut m = model(40, 3);
    m.feed("\u{4f60}\u{597d} src/a.ts:3\r\n".as_bytes());
    let links = links_on_row(&m, 0);
    assert_eq!(links.len(), 1);
    assert_eq!(links[0].start, (0, 5));
    assert_eq!(links[0].end, (0, 14));
}

#[test]
fn selection_text_joins_soft_wrap_and_cut_urls() {
    let mut m = model(30, 8);
    m.feed(format!("intro line\r\n{URL}\r\nPress Enter\r\n").as_bytes());
    let osc = OscLog::default();
    let all = SelRange { start: (0, 0), end: (4, 29) };
    assert_eq!(selection_text(&m, all, &osc), format!("intro line\n{URL}\nPress Enter"));

    let mut m = model(40, 8);
    let a = &URL[..38];
    let b = &URL[38..];
    m.feed(format!("  {a}\r\n  {b}\r\nPress Enter\r\n").as_bytes());
    let sel = SelRange { start: (0, 0), end: (2, 39) };
    assert_eq!(selection_text(&m, sel, &osc), format!("  {URL}\nPress Enter"));
}

#[test]
fn selection_text_uses_osc_log_for_short_cut_links() {
    let mut m = model(10, 5);
    m.feed(b"abcdefghij\r\nklmnopqrst\r\n");
    let mut osc = OscLog::default();
    let sel = SelRange { start: (0, 0), end: (1, 9) };
    assert_eq!(selection_text(&m, sel, &osc), "abcdefghij\nklmnopqrst");
    osc.push("abcdefghijklmnopqrst");
    assert_eq!(selection_text(&m, sel, &osc), "abcdefghijklmnopqrst");
    let mut wide = model(60, 5);
    wide.feed(b"abcdefghij\r\nklmnopqrst\r\n");
    assert_eq!(selection_text(&wide, sel, &osc), "abcdefghij\nklmnopqrst");
}

#[test]
fn url_trailing_paren_kept_only_when_balanced() {
    let w = "https://en.wikipedia.org/wiki/Rust_(programming_language)";
    let mut m = model(80, 4);
    m.feed(format!("(xem {w})\r\n((https://a.dev/x))\r\n").as_bytes());
    assert_eq!(links_on_row(&m, 0).iter().map(|l| l.target.clone()).collect::<Vec<_>>(), [url(w)]);
    assert_eq!(links_on_row(&m, 1).iter().map(|l| l.target.clone()).collect::<Vec<_>>(), [url("https://a.dev/x")]);
}

#[test]
fn selection_text_keeps_real_newlines_when_osc_log_has_unrelated_uris() {
    let mut osc = OscLog::default();
    osc.push("http://localhost:4312/");
    osc.push("https://a.dev/src/index.html");
    let mut m = model(60, 6);
    m.feed(b"1\r\n2\r\n3\r\n");
    let sel = SelRange { start: (0, 0), end: (2, 59) };
    assert_eq!(selection_text(&m, sel, &osc), "1\n2\n3");
    let mut m = model(60, 6);
    m.feed(b"look in\r\ndex.html now\r\n");
    let sel = SelRange { start: (0, 0), end: (1, 59) };
    assert_eq!(selection_text(&m, sel, &osc), "look in\ndex.html now");
    let test = in_links(osc.as_slice());
    assert!(!test("in", "dex.html", 0));
    assert!(!test("1", "2", 0));
    assert!(test("(http://local", "host:4312/", 0));
    assert!(test("https://a.dev/src/", "index.html", 0));
    assert!(test("a.dev/src/index.h", "tml", 0));
    assert!(!test("dev/src/index.h", "tml", 0));
}

#[test]
fn selection_text_joins_osc_uri_cut_at_the_right_edge() {
    let uri = "file:///Users/me/project/some/long/path/index.html";
    let a = &uri[..30];
    let b = &uri[30..];
    let mut m = model(30, 6);
    m.feed(format!("{a}\r\n{b}\r\n").as_bytes());
    let sel = SelRange { start: (0, 0), end: (1, 29) };
    let mut osc = OscLog::default();
    assert_eq!(selection_text(&m, sel, &osc), format!("{a}\n{b}"));
    osc.push(uri);
    assert_eq!(selection_text(&m, sel, &osc), uri);
}

#[test]
fn selection_text_partial_rows_and_reversed_range() {
    let mut m = model(20, 4);
    m.feed(b"hello world\r\nsecond row\r\n");
    let osc = OscLog::default();
    let sel = SelRange { start: (0, 6), end: (1, 5) };
    assert_eq!(selection_text(&m, sel, &osc), "world\nsecond");
    let rev = SelRange { start: sel.end, end: sel.start };
    assert_eq!(selection_text(&m, rev, &osc), "world\nsecond");
}

#[test]
fn osc_log_keeps_newest_50_without_duplicates() {
    let mut log = OscLog::default();
    for i in 0..60 {
        log.push(&format!("https://a.dev/{i}"));
    }
    log.push("https://a.dev/55");
    log.push("");
    assert_eq!(log.as_slice().len(), 50);
    assert_eq!(log.as_slice().last().unwrap(), "https://a.dev/55");
    assert_eq!(log.as_slice().first().unwrap(), "https://a.dev/10");
    log.clear();
    assert!(log.as_slice().is_empty());
}
