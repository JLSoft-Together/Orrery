use crate::ui::kit::{DiffItem, DiffKind, DiffRowItem, DiffSel};
use core_vm::markdown::{Item, MdBlock, Span};

pub const TEXT_MAX: usize = 6000;
pub const SPANS_MAX: usize = 300;
pub const CODE_LINE_MAX: usize = 1000;
pub const CELL_MAX: usize = 1000;
pub const COLUMNS_MAX: usize = 40;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MdRow {
    pub block: usize,
    pub part: usize,
    pub first: bool,
    pub last: bool,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct MdDoc {
    pub blocks: Vec<MdBlock>,
    pub rows: Vec<MdRow>,
    pub items: Vec<DiffItem>,
    pub trimmed: bool,
}

fn cut_at(text: &str, max: usize) -> usize {
    if text.len() <= max {
        return text.len();
    }
    let mut end = max;
    while !text.is_char_boundary(end) {
        end -= 1;
    }
    text[..end].rfind(char::is_whitespace).map_or(end, |i| i + text[i..].chars().next().map_or(1, char::len_utf8))
}

fn pieces(spans: Vec<Span>, max: usize) -> Vec<Vec<Span>> {
    let mut out = vec![Vec::new()];
    let mut used = 0;
    for s in spans {
        let mut rest = s.text.as_str();
        loop {
            let full = out.last().is_some_and(|p: &Vec<Span>| p.len() >= SPANS_MAX);
            if full || (used > 0 && used + rest.len() > max && (used >= max / 2 || rest.len() > max)) {
                out.push(Vec::new());
                used = 0;
            }
            let take = cut_at(rest, max);
            if let Some(p) = out.last_mut() {
                p.push(Span { text: rest[..take].to_owned(), ..s.clone() });
            }
            used += take;
            rest = &rest[take..];
            if rest.is_empty() {
                break;
            }
        }
    }
    out
}

fn first_piece(spans: Vec<Span>, trimmed: &mut bool) -> Vec<Span> {
    let mut all = pieces(spans, CELL_MAX);
    *trimmed |= all.len() > 1;
    all.swap_remove(0)
}

fn small(spans: &[Span], max: usize) -> bool {
    spans.len() <= SPANS_MAX && spans.iter().map(|s| s.text.len()).sum::<usize>() <= max
}

fn fit(b: MdBlock, out: &mut Vec<MdBlock>, trimmed: &mut bool) {
    match b {
        MdBlock::Para { spans } if !small(&spans, TEXT_MAX) => out.extend(pieces(spans, TEXT_MAX).into_iter().map(|spans| MdBlock::Para { spans })),
        MdBlock::Quote { spans } if !small(&spans, TEXT_MAX) => out.extend(pieces(spans, TEXT_MAX).into_iter().map(|spans| MdBlock::Quote { spans })),
        MdBlock::Heading { level, scale, spans } if !small(&spans, TEXT_MAX) => out.extend(pieces(spans, TEXT_MAX).into_iter().map(|spans| MdBlock::Heading { level, scale, spans })),
        MdBlock::List { items } => {
            let mut fitted = Vec::with_capacity(items.len());
            for it in items {
                if small(&it.spans, TEXT_MAX) {
                    fitted.push(it);
                    continue;
                }
                let mut marker = it.marker;
                for spans in pieces(it.spans, TEXT_MAX) {
                    fitted.push(Item { marker: std::mem::take(&mut marker), spans });
                }
            }
            out.push(MdBlock::List { items: fitted });
        }
        MdBlock::Code { lang, mut lines } => {
            for l in &mut lines {
                if l.len() > CODE_LINE_MAX {
                    let mut end = CODE_LINE_MAX;
                    while !l.is_char_boundary(end) {
                        end -= 1;
                    }
                    l.truncate(end);
                    *trimmed = true;
                }
            }
            out.push(MdBlock::Code { lang, lines });
        }
        MdBlock::Table { mut head, mut rows, mut weights } => {
            if weights.len() > COLUMNS_MAX {
                *trimmed = true;
                weights.truncate(COLUMNS_MAX);
                let total: f64 = weights.iter().sum();
                weights.iter_mut().for_each(|w| *w = if total > 0.0 { *w / total } else { 1.0 / COLUMNS_MAX as f64 });
            }
            for row in rows.iter_mut().chain([&mut head]) {
                row.truncate(COLUMNS_MAX);
                for cell in row.iter_mut().filter(|c| !small(c, CELL_MAX)) {
                    *cell = first_piece(std::mem::take(cell), trimmed);
                }
            }
            out.push(MdBlock::Table { head, rows, weights });
        }
        other => out.push(other),
    }
}

pub fn parts_of(b: &MdBlock) -> usize {
    match b {
        MdBlock::Code { lines, .. } => lines.len().max(1),
        MdBlock::List { items } => items.len().max(1),
        MdBlock::Table { rows, .. } => rows.len() + 1,
        _ => 1,
    }
}

fn plain_of(spans: &[Span]) -> String {
    spans.iter().map(|s| s.text.as_str()).collect()
}

pub fn cell_bases(cells: &[Vec<Span>]) -> Vec<usize> {
    let mut at = 0;
    cells
        .iter()
        .map(|c| {
            let base = at;
            at += c.iter().map(|s| s.text.len()).sum::<usize>() + 1;
            base
        })
        .collect()
}

pub fn row_text(b: &MdBlock, part: usize) -> String {
    match b {
        MdBlock::Heading { spans, .. } | MdBlock::Para { spans } | MdBlock::Quote { spans } => plain_of(spans),
        MdBlock::Rule => String::new(),
        MdBlock::Code { lines, .. } => lines.get(part).cloned().unwrap_or_default(),
        MdBlock::List { items } => items.get(part).map(|i| plain_of(&i.spans)).unwrap_or_default(),
        MdBlock::Table { head, rows, .. } => {
            let cells = if part == 0 { Some(head) } else { rows.get(part - 1) };
            cells.map(|c| c.iter().map(|s| plain_of(s)).collect::<Vec<_>>().join("\t")).unwrap_or_default()
        }
    }
}

fn item_of(ix: usize, kind: DiffKind, text: String) -> DiffItem {
    DiffItem::Row(DiffRowItem { kind, hunk: 0, line: ix, old: None, new: None, text, marks: Vec::new(), block: None, first_in_block: false, src: None })
}

fn items_of(blocks: &[MdBlock], rows: &[MdRow]) -> Vec<DiffItem> {
    rows.iter()
        .enumerate()
        .map(|(ix, r)| match blocks.get(r.block) {
            Some(MdBlock::Rule) | None => item_of(ix, DiffKind::Note, String::new()),
            Some(b) => item_of(ix, DiffKind::Ctx, row_text(b, r.part)),
        })
        .collect()
}

pub fn selection_text(doc: &MdDoc, sel: &DiffSel) -> String {
    let (a, b) = sel.bounds();
    let mut out = String::new();
    let mut last_block: Option<usize> = None;
    for ix in a.item..=b.item.min(doc.items.len().saturating_sub(1)) {
        let (Some(DiffItem::Row(r)), Some(row)) = (doc.items.get(ix), doc.rows.get(ix)) else { continue };
        if r.kind == DiffKind::Note {
            continue;
        }
        let Some(span) = sel.span(ix, r.text.len()) else { continue };
        if let Some(prev) = last_block {
            out.push_str(if prev == row.block { "\n" } else { "\n\n" });
        }
        last_block = Some(row.block);
        out.push_str(r.text.get(span).unwrap_or(""));
    }
    out
}

pub fn md_doc(src: Vec<MdBlock>) -> MdDoc {
    let mut doc = MdDoc { blocks: Vec::with_capacity(src.len()), ..MdDoc::default() };
    for b in src {
        fit(b, &mut doc.blocks, &mut doc.trimmed);
    }
    for (block, b) in doc.blocks.iter().enumerate() {
        let n = parts_of(b);
        doc.rows.extend((0..n).map(|part| MdRow { block, part, first: part == 0, last: part + 1 == n }));
    }
    doc.items = items_of(&doc.blocks, &doc.rows);
    doc
}

#[cfg(test)]
mod tests {
    use super::*;
    use core_vm::markdown::{layout_local, plain};

    fn doc(md: &str) -> MdDoc {
        md_doc(layout_local(md))
    }

    fn all_text(d: &MdDoc) -> String {
        d.blocks
            .iter()
            .map(|b| match b {
                MdBlock::Para { spans } | MdBlock::Quote { spans } | MdBlock::Heading { spans, .. } => plain(spans),
                MdBlock::List { items } => items.iter().map(|i| plain(&i.spans)).collect(),
                _ => String::new(),
            })
            .collect()
    }

    #[test]
    fn every_line_item_and_table_row_is_its_own_row() {
        let d = doc("# T\n\n```\na\nb\nc\n```\n\n- x\n- y\n\n| h |\n|---|\n| 1 |\n| 2 |\n");
        assert_eq!(d.rows.iter().map(|r| (r.block, r.part, r.last)).collect::<Vec<_>>(), [(0, 0, true), (1, 0, false), (1, 1, false), (1, 2, true), (2, 0, false), (2, 1, true), (3, 0, false), (3, 1, false), (3, 2, true)]);
        assert!(!d.trimmed);
        assert!(doc("").rows.is_empty());
    }

    #[test]
    fn the_table_header_keeps_its_own_case_for_select_and_copy() {
        let d = doc("| Tên cột | Ghi chú |\n|---|---|\n| a | b |\n");
        let head = d.items.iter().find_map(|i| if let DiffItem::Row(r) = i { Some(r.text.clone()) } else { None });
        assert_eq!(head.as_deref(), Some("Tên cột\tGhi chú"));
    }

    #[test]
    fn long_text_is_split_without_losing_a_character() {
        let long = "chữ có dấu và **đậm** ".repeat(4000);
        for md in [long.clone(), format!("> {long}"), format!("- {long}"), format!("# {long}"), "x".repeat(50_000), "[a](b.md)".repeat(5000)] {
            let d = doc(&md);
            assert!(d.rows.len() > 5, "{}", d.rows.len());
            assert!(!d.trimmed);
            assert_eq!(all_text(&d), all_text(&MdDoc { blocks: layout_local(&md), ..MdDoc::default() }));
            let widest = d.blocks.iter().map(|b| match b {
                MdBlock::Para { spans } | MdBlock::Quote { spans } | MdBlock::Heading { spans, .. } => (plain(spans).len(), spans.len()),
                MdBlock::List { items } => items.iter().map(|i| (plain(&i.spans).len(), i.spans.len())).max().unwrap_or_default(),
                _ => (0, 0),
            });
            assert!(widest.into_iter().all(|(bytes, spans)| bytes <= 2 * TEXT_MAX && spans <= SPANS_MAX));
        }
    }

    #[test]
    fn what_cannot_be_split_is_cut_and_said_so() {
        assert!(doc(&format!("```\n{}\n```\n", "é".repeat(5000))).trimmed);
        let wide = format!("|{}\n|{}\n|{}\n", "h|".repeat(90), "-|".repeat(90), "1|".repeat(90));
        let d = doc(&wide);
        let MdBlock::Table { head, rows, weights } = &d.blocks[0] else { panic!("table") };
        assert_eq!((head.len(), rows[0].len(), weights.len(), d.trimmed), (COLUMNS_MAX, COLUMNS_MAX, COLUMNS_MAX, true));
        assert!((weights.iter().sum::<f64>() - 1.0).abs() < 0.01);
        assert!(doc(&format!("| a |\n|---|\n| {} |\n", "word ".repeat(900))).trimmed);
    }
}
