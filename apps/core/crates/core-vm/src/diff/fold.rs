use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};

pub const MIN_FOLD: usize = 3;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SegKind {
    Rows,
    Fold,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct FoldSegment {
    pub kind: SegKind,
    pub from: usize,
    pub to: usize,
}

pub fn fold_rows(changed: &[bool], context: usize, expanded: &BTreeSet<usize>) -> Vec<FoldSegment> {
    let n = changed.len();
    let mut keep = vec![false; n];
    for (i, _) in changed.iter().enumerate().filter(|(_, c)| **c) {
        let hi = (i + context).min(n - 1);
        keep[i.saturating_sub(context)..=hi].fill(true);
    }
    let mut out: Vec<FoldSegment> = Vec::new();
    let mut push = |kind: SegKind, from: usize, to: usize| match out.last_mut() {
        Some(last) if kind == SegKind::Rows && last.kind == SegKind::Rows && last.to == from => last.to = to,
        _ => out.push(FoldSegment { kind, from, to }),
    };
    let mut i = 0;
    while i < n {
        let mut j = i;
        if keep[i] {
            while j < n && keep[j] {
                j += 1;
            }
            push(SegKind::Rows, i, j);
        } else {
            while j < n && !keep[j] {
                j += 1;
            }
            push(if j - i >= MIN_FOLD && !expanded.contains(&i) { SegKind::Fold } else { SegKind::Rows }, i, j);
        }
        i = j;
    }
    out
}
