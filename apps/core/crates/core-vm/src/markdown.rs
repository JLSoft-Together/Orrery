use crate::chat::inline::{Inline, LinkRule};
use crate::chat::markdown::{Block, parse_markdown_with};
use serde::Serialize;

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct Span {
    pub text: String,
    pub bold: bool,
    pub italic: bool,
    pub code: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub href: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Item {
    pub marker: String,
    pub spans: Vec<Span>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(tag = "k", rename_all = "lowercase")]
pub enum MdBlock {
    Heading { level: usize, scale: f64, spans: Vec<Span> },
    Para { spans: Vec<Span> },
    Code { lang: String, lines: Vec<String> },
    List { items: Vec<Item> },
    Quote { spans: Vec<Span> },
    Rule,
    Table { head: Vec<Vec<Span>>, rows: Vec<Vec<Vec<Span>>>, weights: Vec<f64> },
}

pub fn heading_scale(level: usize) -> f64 {
    match level {
        0 | 1 => 1.6,
        2 => 1.4,
        3 => 1.2,
        4 => 1.1,
        5 => 1.0,
        _ => 0.95,
    }
}

#[derive(Clone, Copy, Default)]
struct Style {
    bold: bool,
    italic: bool,
}

fn flatten(inl: &[Inline], style: Style, href: Option<&str>, out: &mut Vec<Span>) {
    for i in inl {
        match i {
            Inline::Text { v } => out.push(Span { text: v.clone(), bold: style.bold, italic: style.italic, code: false, href: href.map(String::from) }),
            Inline::Code { v } => out.push(Span { text: v.clone(), bold: style.bold, italic: style.italic, code: true, href: href.map(String::from) }),
            Inline::Strong { c } => flatten(c, Style { bold: true, ..style }, href, out),
            Inline::Em { c } => flatten(c, Style { italic: true, ..style }, href, out),
            Inline::Link { href: h, c } => flatten(c, style, Some(h), out),
        }
    }
}

pub fn spans(inl: &[Inline]) -> Vec<Span> {
    let mut out = Vec::new();
    flatten(inl, Style::default(), None, &mut out);
    out
}

pub fn plain(spans: &[Span]) -> String {
    spans.iter().map(|s| s.text.as_str()).collect()
}

fn weights(head: &[Vec<Span>], rows: &[Vec<Vec<Span>>]) -> Vec<f64> {
    let cols = rows.iter().map(Vec::len).chain([head.len()]).max().unwrap_or(0);
    let mut widest = vec![0usize; cols];
    for row in rows.iter().map(Vec::as_slice).chain([head]) {
        for (w, cell) in widest.iter_mut().zip(row) {
            *w = (*w).max(cell.iter().map(|s| s.text.chars().count()).sum());
        }
    }
    let mut w: Vec<f64> = widest.into_iter().map(|n| n.clamp(4, 40) as f64).collect();
    let total: f64 = w.iter().sum();
    if total > 0.0 {
        for x in &mut w {
            *x = (*x / total * 1000.0).round() / 1000.0;
        }
    }
    w
}

pub fn layout(src: &str) -> Vec<MdBlock> {
    layout_with(src, LinkRule::Web)
}

pub fn layout_local(src: &str) -> Vec<MdBlock> {
    layout_with(src, LinkRule::Local)
}

fn layout_with(src: &str, rule: LinkRule) -> Vec<MdBlock> {
    parse_markdown_with(src, rule)
        .iter()
        .map(|b| match b {
            Block::P { c } => MdBlock::Para { spans: spans(c) },
            Block::H { level, c } => MdBlock::Heading { level: *level, scale: heading_scale(*level), spans: spans(c) },
            Block::Code { lang, text } => MdBlock::Code { lang: lang.clone(), lines: text.split('\n').map(String::from).collect() },
            Block::List { ordered, start, items } => MdBlock::List {
                items: items
                    .iter()
                    .enumerate()
                    .map(|(i, it)| Item { marker: if *ordered { format!("{}.", start + i as u64) } else { "\u{2022}".to_string() }, spans: spans(it) })
                    .collect(),
            },
            Block::Quote { c } => MdBlock::Quote { spans: spans(c) },
            Block::Hr => MdBlock::Rule,
            Block::Table { head, rows } => {
                let head: Vec<Vec<Span>> = head.iter().map(|c| spans(c)).collect();
                let rows: Vec<Vec<Vec<Span>>> = rows.iter().map(|r| r.iter().map(|c| spans(c)).collect()).collect();
                let weights = weights(&head, &rows);
                MdBlock::Table { head, rows, weights }
            }
        })
        .collect()
}

pub fn links(blocks: &[MdBlock]) -> Vec<(String, String)> {
    let mut out = Vec::new();
    let mut scan = |sp: &[Span]| {
        for s in sp {
            if let Some(h) = &s.href {
                out.push((s.text.clone(), h.clone()));
            }
        }
    };
    for b in blocks {
        match b {
            MdBlock::Heading { spans, .. } | MdBlock::Para { spans } | MdBlock::Quote { spans } => scan(spans),
            MdBlock::List { items } => items.iter().for_each(|i| scan(&i.spans)),
            MdBlock::Table { head, rows, .. } => {
                head.iter().for_each(|c| scan(c));
                rows.iter().flatten().for_each(|c| scan(c));
            }
            MdBlock::Code { .. } | MdBlock::Rule => {}
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn heading_list_and_links_flatten() {
        let b = layout("# Title\n\nsome **bold _both_** and `code` [site](https://a.dev)\n\n1. one\n2. two\n\n- x\n");
        assert!(matches!(&b[0], MdBlock::Heading { level: 1, scale, .. } if *scale == 1.6));
        let MdBlock::Para { spans } = &b[1] else { panic!() };
        assert!(spans.iter().any(|s| s.bold && s.italic && s.text == "both"));
        assert!(spans.iter().any(|s| s.code && s.text == "code"));
        assert_eq!(links(&b), vec![("site".to_string(), "https://a.dev".to_string())]);
        let MdBlock::List { items } = &b[2] else { panic!() };
        assert_eq!(items[1].marker, "2.");
        let MdBlock::List { items } = &b[3] else { panic!() };
        assert_eq!(items[0].marker, "\u{2022}");
    }

    #[test]
    fn unsafe_links_become_plain_text() {
        let b = layout("[x](javascript:alert)");
        assert!(links(&b).is_empty());
        assert_eq!(plain(&match &b[0] {
            MdBlock::Para { spans } => spans.clone(),
            _ => panic!(),
        }), "x");
    }

    #[test]
    fn code_fence_splits_lines_and_table_weights_sum_to_one() {
        let b = layout("```rust\nfn a() {}\n\nfn b() {}\n```\n\n| a | longer header |\n|---|---|\n| 1 | 2 |\n");
        let MdBlock::Code { lang, lines } = &b[0] else { panic!() };
        assert_eq!((lang.as_str(), lines.len()), ("rust", 3));
        let MdBlock::Table { weights, rows, .. } = &b[1] else { panic!() };
        assert_eq!(rows.len(), 1);
        assert!((weights.iter().sum::<f64>() - 1.0).abs() < 0.01);
        assert!(weights[1] > weights[0]);
    }

    #[test]
    fn empty_input_is_empty() {
        assert!(layout("").is_empty());
        assert!(layout("\n\n").is_empty());
    }
}
