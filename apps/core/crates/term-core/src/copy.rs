use alacritty_terminal::index::Column;

use crate::links::{breaks_inside_url, ends_at_edge, is_decor, is_space, GridView, OscLog, Rows};
use crate::model::TermModel;

pub type JoinTest<'a> = &'a mut dyn FnMut(&str, &str, usize) -> bool;

const MIN_ANCHORED_PIECE: usize = 8;
const MIN_MIDDLE_PIECE: usize = 16;

pub fn is_link_piece(uri: &str, before: &str, after: &str) -> bool {
    let after_len = after.chars().count();
    let anchored = before
        .char_indices()
        .map(|(i, _)| &before[i..])
        .any(|tail| uri.starts_with(tail) && uri[tail.len()..].starts_with(after) && tail.chars().count() + after_len >= MIN_ANCHORED_PIECE);
    anchored || (before.chars().count() >= MIN_MIDDLE_PIECE && uri.contains(&format!("{before}{after}")))
}

pub fn in_links(uris: &[String]) -> impl Fn(&str, &str, usize) -> bool + '_ {
    move |before, after, _| uris.iter().any(|u| is_link_piece(u, before, after))
}

fn split_breaks(s: &str) -> (Vec<&str>, Vec<&str>) {
    let mut texts = Vec::new();
    let mut seps = Vec::new();
    let mut from = 0;
    let b = s.as_bytes();
    for (i, &ch) in b.iter().enumerate() {
        if ch == b'\n' {
            let cr = i > from && b[i - 1] == b'\r';
            let at = if cr { i - 1 } else { i };
            texts.push(&s[from..at]);
            seps.push(&s[at..=i]);
            from = i + 1;
        }
    }
    texts.push(&s[from..]);
    (texts, seps)
}

fn last_run(s: &str) -> &str {
    s.rsplit(is_space).next().unwrap_or("")
}

fn first_run(s: &str) -> &str {
    s.split(is_space).next().unwrap_or("")
}

pub fn join_wrapped_links(selection: &str, join: JoinTest) -> String {
    let (texts, seps) = split_breaks(selection);
    let mut out = String::with_capacity(selection.len());
    let mut line = texts[0].to_string();
    for (i, sep) in seps.iter().enumerate() {
        let head = line.trim_end_matches(is_decor);
        let rest = texts[i + 1].trim_start_matches(is_decor);
        let before = last_run(head);
        let after = first_run(rest);
        if !before.is_empty() && !after.is_empty() && join(before, after, i) {
            line = format!("{head}{rest}");
        } else {
            out.push_str(&line);
            out.push_str(sep);
            line = texts[i + 1].to_string();
        }
    }
    out.push_str(&line);
    out
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SelRange {
    pub start: (i64, u16),
    pub end: (i64, u16),
}

fn piece(view: &GridView, abs: i64, from: u16, to: u16) -> String {
    let Some(line) = view.model().counted().line_of(abs) else {
        return String::new();
    };
    let grid = view.model().counted().term().grid();
    let row = &grid[line];
    let last = (usize::from(to)).min(alacritty_terminal::grid::Dimensions::columns(grid) - 1);
    let mut s = String::new();
    for x in usize::from(from)..=last {
        let cell = &row[Column(x)];
        if crate::links::is_spacer(cell) {
            continue;
        }
        s.push(crate::links::cell_char(cell));
        if let Some(extra) = cell.zerowidth() {
            s.extend(extra.iter());
        }
    }
    s
}

pub fn selection_text(model: &TermModel, sel: SelRange, osc: &OscLog) -> String {
    let (a, b) = if sel.start <= sel.end { (sel.start, sel.end) } else { (sel.end, sel.start) };
    let view = GridView::new(model);
    let last_col = model.cols().saturating_sub(1);
    let mut text = String::new();
    let mut line_ends: Vec<i64> = Vec::new();
    for y in a.0..=b.0 {
        if !view.exists(y) {
            continue;
        }
        let from = if y == a.0 { a.1 } else { 0 };
        let to = if y == b.0 { b.1 } else { last_col };
        let mut p = piece(&view, y, from, to);
        let continues = y < b.0 && view.wrapped(y + 1);
        if !continues {
            p.truncate(p.trim_end_matches(' ').len());
        }
        text.push_str(&p);
        if y < b.0 {
            if continues {
                continue;
            }
            text.push('\n');
            line_ends.push(y);
        }
    }
    let rows = view.rows();
    let rows: Rows = &rows;
    let cols = view.cols();
    let osc_test = in_links(osc.as_slice());
    let mut test = |before: &str, after: &str, i: usize| {
        line_ends.get(i).is_some_and(|&y| (ends_at_edge(rows, y, cols) && osc_test(before, after, i)) || breaks_inside_url(rows, y, cols))
    };
    join_wrapped_links(&text, &mut test)
}
