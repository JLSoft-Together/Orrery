use std::collections::{BTreeSet, HashMap};

use serde::{Deserialize, Serialize};

use super::blocks::{Block, BlockType};
use super::fold::{fold_rows, FoldSegment, SegKind};
use super::model::{DiffFile, DiffLine, LineType};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum SplitRow {
    Line { line: DiffLine, block: Option<usize> },
    Note { text: String },
    Fold { key: String, count: usize },
    Gap,
    Pad { block: usize },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Fragment {
    pub block: usize,
    #[serde(rename = "type")]
    pub kind: BlockType,
    pub l1_start: usize,
    pub l1_end: usize,
    pub l2_start: usize,
    pub l2_end: usize,
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct SplitModel {
    pub left: Vec<SplitRow>,
    pub right: Vec<SplitRow>,
    pub frags: Vec<Fragment>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct SplitOpts {
    pub collapse: bool,
    pub context: usize,
    #[serde(default)]
    pub expanded: Vec<String>,
    #[serde(default)]
    pub align: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Side {
    Left,
    Right,
}

enum Unit<'a> {
    Ctx { line: &'a DiffLine, notes: Vec<&'a str> },
    Block(usize),
}

pub fn split_model(file: &DiffFile, blocks: &[Block], opts: &SplitOpts) -> SplitModel {
    let mut left: Vec<SplitRow> = Vec::new();
    let mut right: Vec<SplitRow> = Vec::new();
    let mut frags: Vec<Fragment> = Vec::new();
    let mut start_of: HashMap<(usize, usize), usize> = HashMap::new();
    for (i, b) in blocks.iter().enumerate() {
        start_of.insert((b.hunk, b.from), i);
    }
    for (hi, h) in file.hunks.iter().enumerate() {
        if hi > 0 {
            left.push(SplitRow::Gap);
            right.push(SplitRow::Gap);
        }
        let mut units: Vec<Unit<'_>> = Vec::new();
        let mut i = 0;
        while i < h.lines.len() {
            if let Some(&bi) = start_of.get(&(hi, i)) {
                units.push(Unit::Block(bi));
                i = blocks[bi].to.max(i + 1);
                continue;
            }
            let l = &h.lines[i];
            if l.kind == LineType::Note {
                if let Some(Unit::Ctx { notes, .. }) = units.last_mut() {
                    notes.push(&l.text);
                }
            } else {
                units.push(Unit::Ctx { line: l, notes: Vec::new() });
            }
            i += 1;
        }
        let changed: Vec<bool> = units.iter().map(|u| matches!(u, Unit::Block(_))).collect();
        let prefix = format!("{hi}:");
        let open: BTreeSet<usize> = opts.expanded.iter().filter_map(|k| k.strip_prefix(&prefix)).filter_map(|r| r.parse::<usize>().ok()).collect();
        let segments = if opts.collapse { fold_rows(&changed, opts.context, &open) } else { vec![FoldSegment { kind: SegKind::Rows, from: 0, to: units.len() }] };
        for seg in segments {
            if seg.kind == SegKind::Fold {
                let row = SplitRow::Fold { key: format!("{hi}:{}", seg.from), count: seg.to - seg.from };
                left.push(row.clone());
                right.push(row);
                continue;
            }
            for unit in &units[seg.from..seg.to] {
                match unit {
                    Unit::Ctx { line, notes } => {
                        left.push(SplitRow::Line { line: (*line).clone(), block: None });
                        right.push(SplitRow::Line { line: (*line).clone(), block: None });
                        for t in notes {
                            left.push(SplitRow::Note { text: (*t).to_string() });
                            right.push(SplitRow::Note { text: (*t).to_string() });
                        }
                    }
                    Unit::Block(bi) => {
                        let b = &blocks[*bi];
                        let (l1_start, l2_start) = (left.len(), right.len());
                        let mut prev: Option<LineType> = None;
                        for l in h.lines.iter().skip(b.from).take(b.to.saturating_sub(b.from)) {
                            match l.kind {
                                LineType::Del => left.push(SplitRow::Line { line: l.clone(), block: Some(*bi) }),
                                LineType::Add => right.push(SplitRow::Line { line: l.clone(), block: Some(*bi) }),
                                LineType::Note => {
                                    if let Some(p) = prev {
                                        let side = if p == LineType::Del { &mut left } else { &mut right };
                                        side.push(SplitRow::Note { text: l.text.clone() });
                                    }
                                }
                                LineType::Ctx => {}
                            }
                            if l.kind != LineType::Note {
                                prev = Some(l.kind);
                            }
                        }
                        if opts.align {
                            let pad = (left.len() - l1_start) as i64 - (right.len() - l2_start) as i64;
                            for _ in 0..pad.unsigned_abs() {
                                let side = if pad > 0 { &mut right } else { &mut left };
                                side.push(SplitRow::Pad { block: *bi });
                            }
                        }
                        frags.push(Fragment { block: *bi, kind: b.kind, l1_start, l1_end: left.len(), l2_start, l2_end: right.len() });
                    }
                }
            }
        }
    }
    SplitModel { left, right, frags }
}

pub fn map_row(row: f64, frags: &[Fragment], from: Side) -> f64 {
    let mut offset = 0.0;
    for f in frags {
        let (a_s, a_e, b_s, b_e) = match from {
            Side::Left => (f.l1_start, f.l1_end, f.l2_start, f.l2_end),
            Side::Right => (f.l2_start, f.l2_end, f.l1_start, f.l1_end),
        };
        let (a_s, a_e, b_s, b_e) = (a_s as f64, a_e as f64, b_s as f64, b_e as f64);
        if row < a_s {
            break;
        }
        if row < a_e {
            return b_s + ((row - a_s) / (a_e - a_s)) * (b_e - b_s);
        }
        offset = b_e - a_e;
    }
    row + offset
}

fn js_num(v: f64) -> String {
    if v == 0.0 {
        "0".to_string()
    } else {
        format!("{v}")
    }
}

pub fn connector_path(f: &Fragment, lh: f64, top1: f64, top2: f64, w: f64) -> String {
    let y1a = f.l1_start as f64 * lh - top1;
    let y1b = f.l1_end as f64 * lh - top1;
    let y2a = f.l2_start as f64 * lh - top2;
    let y2b = f.l2_end as f64 * lh - top2;
    let m = w / 2.0;
    let (y1a, y1b, y2a, y2b, m, w) = (js_num(y1a), js_num(y1b), js_num(y2a), js_num(y2b), js_num(m), js_num(w));
    format!("M0 {y1a} C{m} {y1a} {m} {y2a} {w} {y2a} L{w} {y2b} C{m} {y2b} {m} {y1b} 0 {y1b} Z")
}

pub fn visible_fragments(frags: &[Fragment], lh: f64, top1: f64, top2: f64, height: f64) -> Vec<Fragment> {
    let on = |start: usize, end: usize, top: f64| end as f64 * lh - top >= 0.0 && start as f64 * lh - top <= height;
    frags.iter().filter(|f| on(f.l1_start, f.l1_end, top1) || on(f.l2_start, f.l2_end, top2)).copied().collect()
}

pub fn mid_row(scroll_top: f64, client_height: f64, lh: f64) -> f64 {
    (scroll_top + client_height / 2.0) / lh
}

pub fn scroll_top_for(row: f64, lh: f64, client_height: f64) -> f64 {
    (row * lh - client_height / 2.0).max(0.0)
}
