mod grid;
mod logical;
mod osc;
mod scan;
mod target;
mod wrap;

use alacritty_terminal::index::Column;

pub use grid::GridView;
pub(crate) use grid::{cell_char, is_spacer};
pub use logical::{logical_line, LogicalLine};
pub use osc::{OscLog, OSC_LINKS_MAX};
pub use target::{file_url_to_path, is_loopback_url, join_path, osc_link_uri, resolve_target, LinkTarget};
pub use wrap::{breaks_inside_url, ends_at_edge, is_decor, is_space, RowInfo, Rows};

use scan::{scan, RawKind};
use target::{file_target, trim_url_end};

use crate::model::TermModel;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FoundLink {
    pub start: usize,
    pub end: usize,
    pub text: String,
    pub target: LinkTarget,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Link {
    pub start: (i64, u16),
    pub end: (i64, u16),
    pub text: String,
    pub target: LinkTarget,
}

pub fn find_links_chars(c: &[char]) -> Vec<FoundLink> {
    let mut out = Vec::new();
    for m in scan(c) {
        let slice = &c[m.start..m.end];
        match m.kind {
            RawKind::Url => {
                let n = trim_url_end(slice);
                let url: String = slice[..n].iter().collect();
                out.push(FoundLink { start: m.start, end: m.start + n, text: url.clone(), target: LinkTarget::Url { url } });
            }
            RawKind::FileUrl => {
                let n = trim_url_end(slice);
                let raw: String = slice[..n].iter().collect();
                if let Some(path) = file_url_to_path(&raw) {
                    out.push(FoundLink {
                        start: m.start,
                        end: m.start + n,
                        text: raw,
                        target: LinkTarget::File { path, line: None, col: None },
                    });
                }
            }
            RawKind::Path { path_end, line, col } => {
                let Some(t) = file_target(&c[m.start..path_end], line, col) else {
                    continue;
                };
                let len = if t.line.is_some() { m.end - m.start } else { t.path.chars().count() };
                let text: String = c[m.start..m.start + len].iter().collect();
                out.push(FoundLink {
                    start: m.start,
                    end: m.start + len,
                    text,
                    target: LinkTarget::File { path: t.path, line: t.line, col: t.col },
                });
            }
        }
    }
    out
}

pub fn find_links(text: &str) -> Vec<FoundLink> {
    let chars: Vec<char> = text.chars().collect();
    find_links_chars(&chars)
}

fn hyperlink_uri(model: &TermModel, abs: i64, col: u16) -> Option<String> {
    let line = model.counted().line_of(abs)?;
    let grid = model.counted().term().grid();
    if usize::from(col) >= alacritty_terminal::grid::Dimensions::columns(grid) {
        return None;
    }
    grid[line][Column(usize::from(col))].hyperlink().map(|h| h.uri().to_string())
}

fn is_web(uri: &str) -> bool {
    let l = uri.get(..8).unwrap_or(uri).to_ascii_lowercase();
    l.starts_with("http://") || l.starts_with("https://")
}

fn osc_spans(model: &TermModel, abs: i64) -> Vec<Link> {
    let Some(line) = model.counted().line_of(abs) else {
        return Vec::new();
    };
    let grid = model.counted().term().grid();
    let cols = alacritty_terminal::grid::Dimensions::columns(grid);
    let row = &grid[line];
    let mut out: Vec<Link> = Vec::new();
    let mut open: Option<(usize, String)> = None;
    let mut close = |open: &mut Option<(usize, String)>, upto: usize| {
        if let Some((from, uri)) = open.take() {
            if is_web(&uri) {
                let t = LinkTarget::Url { url: uri.clone() };
                out.push(Link { start: (abs, from as u16), end: (abs, (upto - 1) as u16), text: uri, target: t });
            }
        }
    };
    for x in 0..cols {
        let uri = row[Column(x)].hyperlink().map(|h| h.uri().to_string());
        match (&open, uri) {
            (Some((_, cur)), Some(u)) if *cur == u => {}
            (_, Some(u)) => {
                close(&mut open, x);
                open = Some((x, u));
            }
            (_, None) => close(&mut open, x),
        }
    }
    close(&mut open, cols);
    out
}

pub fn links_on_row(model: &TermModel, abs: i64) -> Vec<Link> {
    let view = GridView::new(model);
    if !view.exists(abs) {
        return Vec::new();
    }
    let osc = osc_spans(model, abs);
    let ll = logical_line(&view, abs);
    let mut out = osc;
    for f in find_links_chars(&ll.text) {
        let (Some(&a), Some(&b)) = (ll.cells.get(f.start), ll.cells.get(f.end - 1)) else {
            continue;
        };
        if a.0 > abs || b.0 < abs {
            continue;
        }
        let overlaps = out.iter().any(|o| o.start.0 == abs && a.0 == abs && b.0 == abs && a.1 <= o.end.1 && o.start.1 <= b.1);
        if !overlaps {
            out.push(Link { start: a, end: b, text: f.text, target: f.target });
        }
    }
    out.sort_by_key(|l| (l.start.0, l.start.1));
    out
}

pub fn link_at(model: &TermModel, abs: i64, col: u16) -> Option<Link> {
    if let Some(uri) = hyperlink_uri(model, abs, col) {
        if is_web(&uri) {
            return osc_spans(model, abs).into_iter().find(|l| l.start.1 <= col && col <= l.end.1);
        }
    }
    links_on_row(model, abs).into_iter().find(|l| (l.start.0, l.start.1) <= (abs, col) && (abs, col) <= (l.end.0, l.end.1))
}
