use alacritty_terminal::grid::Dimensions;
use alacritty_terminal::index::Line;
use orrery_win::term::rows::{Colors, RowPlan, collect_row, row_hash};
use super::term_support;

use serde_json::Value;
use std::collections::HashMap;
use term_core::palette::TermPalette;
use term_core::snapshot::row_text;
use term_core::{ModelConfig, TermModel};
use term_support::{fixtures, names, replay};
use ui_base::theme::Scheme;
use ui_base::theme::resolve::ThemeInputs;

fn palette() -> TermPalette {
    TermPalette::for_theme("galaxy", Scheme::Dark, &ThemeInputs::default(), false).expect("palette")
}

fn painted_text(plan: &RowPlan, cols: usize) -> String {
    let mut slots: Vec<Option<String>> = vec![None; cols];
    let mut covered = vec![false; cols];
    for s in &plan.segs {
        let col = usize::from(s.col);
        if s.wide || s.text.chars().count() != usize::from(s.cells) {
            slots[col] = Some(s.text.clone());
            if s.wide && col + 1 < cols {
                covered[col + 1] = true;
            }
        } else {
            for (i, ch) in s.text.chars().enumerate() {
                slots[col + i] = Some(ch.to_string());
            }
        }
    }
    let mut out = String::new();
    for c in 0..cols {
        if covered[c] {
            continue;
        }
        out.push_str(slots[c].as_deref().unwrap_or(" "));
    }
    out.truncate(out.trim_end_matches(' ').len());
    out
}

fn visible_text(model: &TermModel, line: Line) -> String {
    let raw = row_text(model.term().grid(), line);
    raw.replace('\0', " ").trim_end_matches(' ').to_owned()
}

#[test]
fn grid_parity_thirty_fixtures_text_matches_model() {
    let list = names();
    assert!(list.len() >= 30, "{}", list.len());
    let p = palette();
    for name in &list {
        let m = replay(name);
        let mut colors: Colors = HashMap::new();
        let cols = m.term().columns();
        let mut screen: Vec<String> = Vec::new();
        for r in 0..m.term().screen_lines() as i32 {
            let plan = collect_row(&p, &mut colors, &m, Line(r), 0);
            let ours = painted_text(&plan, cols);
            assert_eq!(ours, visible_text(&m, Line(r)), "{name} row {r}");
            screen.push(ours);
        }
        while screen.last().is_some_and(|l| l.trim().is_empty()) {
            screen.pop();
        }
        let expect = std::fs::read_to_string(fixtures().join("expect").join(name).join("screen.txt")).expect("screen.txt");
        assert_eq!(screen.join("\n") + "\n", expect, "{name}");
    }
}

fn run_cells(run: &Value) -> usize {
    let t = run["t"].as_str().unwrap_or("");
    let wide = run["f"].as_str().unwrap_or("").contains('W');
    if wide { 2 } else { t.chars().filter(|c| !unicode_zero(*c)).count() }
}

fn unicode_zero(c: char) -> bool {
    matches!(c as u32, 0x0300..=0x036f | 0x200d | 0xfe0f | 0x1f3fb..=0x1f3ff)
}

#[test]
fn grid_parity_styles_match_grid_json() {
    let p = palette();
    let mut checked = 0;
    for name in names() {
        let path = fixtures().join("expect").join(&name).join("grid.json");
        let Ok(text) = std::fs::read_to_string(&path) else { continue };
        let grid: Value = serde_json::from_str(&text).expect("grid.json");
        let m = replay(&name);
        let mut colors: Colors = HashMap::new();
        for (r, runs) in grid["grid"].as_array().into_iter().flatten().enumerate() {
            let plan = collect_row(&p, &mut colors, &m, Line(r as i32), 0);
            for run in runs.as_array().into_iter().flatten() {
                let c0 = run["c"].as_u64().unwrap_or(0) as u16;
                let n = run_cells(run) as u16;
                let flags = run["f"].as_str().unwrap_or("");
                let bg = run["bg"].as_str().unwrap_or("d");
                if bg != "d" || flags.contains('R') {
                    let covered = (c0..c0 + n).all(|c| plan.bgs.iter().any(|(a, b, _)| *a <= c && c < *b));
                    assert!(covered, "{name} row {r} col {c0}: bg {bg} not painted");
                }
                let text = run["t"].as_str().unwrap_or("");
                if text.trim().is_empty() {
                    continue;
                }
                let lead = text.chars().take_while(|c| *c == ' ').count() as u16;
                let at = c0 + lead;
                let seg = plan.segs.iter().find(|s| s.col <= at && at < s.col + s.cells).unwrap_or_else(|| panic!("{name} row {r} col {at}: no seg"));
                assert_eq!(seg.bold, flags.contains('B'), "{name} row {r} col {at} bold");
                assert_eq!(seg.italic, flags.contains('I'), "{name} row {r} col {at} italic");
                assert_eq!(seg.strike, flags.contains('S'), "{name} row {r} col {at} strike");
                assert_eq!(seg.under.is_some(), flags.contains('U'), "{name} row {r} col {at} underline");
                if flags.contains('D') {
                    assert!(seg.fg.a < 0.99, "{name} row {r} dim");
                }
                checked += 1;
            }
        }
    }
    assert!(checked > 50, "{checked}");
}

#[test]
fn row_hash_tracks_content_and_style() {
    let mut a = TermModel::new(ModelConfig::new(20, 3));
    a.feed(b"hello");
    let h1 = row_hash(&a, Line(0));
    let mut b = TermModel::new(ModelConfig::new(20, 3));
    b.feed(b"\x1b[1mhello");
    assert_ne!(h1, row_hash(&b, Line(0)));
    let mut c = TermModel::new(ModelConfig::new(20, 3));
    c.feed(b"\x1b[4;58;5;1mhello");
    let mut d = TermModel::new(ModelConfig::new(20, 3));
    d.feed(b"\x1b[4;58;5;2mhello");
    assert_ne!(row_hash(&c, Line(0)), row_hash(&d, Line(0)), "underline color is part of the hash");
    let mut e = TermModel::new(ModelConfig::new(20, 3));
    e.feed(b"hello");
    assert_eq!(h1, row_hash(&e, Line(0)));
}
