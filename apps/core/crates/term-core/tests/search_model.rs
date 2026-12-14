use term_core::problems::scan_model;
use term_core::search::{compile_query, dump_model, search_dump, PaneStatus, SearchOptions, MAX_ROWS};
use term_core::{ModelConfig, TermModel};

fn model(cols: u16, rows: u16, text: &str) -> TermModel {
    let mut m = TermModel::new(ModelConfig::new(cols, rows));
    m.feed(text.as_bytes());
    m
}

fn re(q: &str) -> regex::Regex {
    compile_query(q, SearchOptions { case_sensitive: false, regex: false }).unwrap().unwrap()
}

#[test]
fn problems_join_soft_wrapped_rows() {
    let m = model(20, 5, "src/very/long/path.ts(3,1): error TS1: x\r\n$ ");
    let scan = scan_model(&m, Some("/proj"));
    assert_eq!(scan.errors.len(), 1);
    assert_eq!(scan.errors[0].file, "/proj/src/very/long/path.ts");
    assert_eq!(scan.errors[0].line, 3);
    assert_eq!(scan.errors[0].message, "TS1: x");
}

#[test]
fn problems_read_scrollback_after_lines_scrolled_off() {
    let mut text = String::from("a/b.ts(9,2): error TS7: gone\r\n");
    for i in 0..200 {
        text.push_str(&format!("noise {i}\r\n"));
    }
    let m = model(80, 10, &text);
    assert_eq!(scan_model(&m, Some("/p")).errors.len(), 1);
}

#[test]
fn search_hit_row_is_absolute_and_wrapped_column_maps_back() {
    let mut text = String::new();
    for i in 0..100 {
        text.push_str(&format!("filler {i}\r\n"));
    }
    text.push_str("abcdefghijklmnopqrst NEEDLE\r\n");
    let m = model(20, 10, &text);
    let dump = dump_model(&m, MAX_ROWS);
    let r = search_dump("p", Some(dump), &re("needle"), 10);
    assert_eq!(r.status, PaneStatus::Ok);
    assert_eq!(r.hits.len(), 1);
    let h = &r.hits[0];
    let wrapped_row = m.line_text(h.row).unwrap();
    assert!(wrapped_row.contains("NEEDLE"), "{wrapped_row}");
    assert_eq!(h.col, 1);
    assert_eq!(h.before, vec!["filler 99".to_string()]);
}

#[test]
fn empty_model_is_unloaded() {
    let m = model(20, 5, "");
    let r = search_dump("p", Some(dump_model(&m, MAX_ROWS)), &re("x"), 10);
    assert_eq!(r.status, PaneStatus::Unloaded);
}

#[test]
fn dump_is_capped_to_max_rows() {
    let mut text = String::new();
    for i in 0..3000 {
        text.push_str(&format!("l{i}\r\n"));
    }
    let m = model(80, 10, &text);
    let d = dump_model(&m, 100);
    assert_eq!(d.rows.len(), 100);
    assert_eq!(m.line_text(d.first_row).unwrap(), d.rows[0].text);
}
