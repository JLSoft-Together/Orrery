use serde::{Deserialize, Serialize};

pub const WINDOW_MIN_ROWS: usize = 3000;
const CHUNK: usize = 64;
const OVERSCAN_PX: f64 = 1200.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct RowRange {
    pub start: usize,
    pub end: usize,
}

pub fn prefix_offsets(n: usize, height: &mut dyn FnMut(usize) -> f64) -> Vec<f64> {
    let mut out = vec![0.0; n + 1];
    for i in 0..n {
        out[i + 1] = out[i] + height(i);
    }
    out
}

pub fn row_at_offset(offsets: &[f64], y: f64) -> usize {
    let n = offsets.len().saturating_sub(1);
    if n == 0 {
        return 0;
    }
    let (mut lo, mut hi) = (0usize, n - 1);
    while lo < hi {
        let mid = (lo + hi + 1) >> 1;
        if offsets[mid] <= y {
            lo = mid;
        } else {
            hi = mid - 1;
        }
    }
    lo
}

pub fn window_range(offsets: &[f64], top: f64, height: f64) -> RowRange {
    let n = offsets.len().saturating_sub(1);
    if n == 0 {
        return RowRange::default();
    }
    let a = row_at_offset(offsets, top - OVERSCAN_PX);
    let b = row_at_offset(offsets, top + height + OVERSCAN_PX) + 1;
    RowRange { start: a / CHUNK * CHUNK, end: n.min(b.div_ceil(CHUNK) * CHUNK) }
}

pub fn same_range(a: RowRange, b: RowRange) -> bool {
    a == b
}

pub fn uniform_range(n: usize, row_h: f64, top: f64, height: f64) -> RowRange {
    if n == 0 || row_h.is_nan() || row_h <= 0.0 {
        return RowRange::default();
    }
    let nf = n as f64;
    let a = ((top - OVERSCAN_PX) / row_h).floor().max(0.0);
    let b = ((top + height + OVERSCAN_PX) / row_h).ceil().min(nf);
    let chunk = CHUNK as f64;
    let start = ((a / chunk).floor() * chunk).min(nf);
    let end = ((b / chunk).ceil() * chunk).min(nf);
    RowRange { start: to_index(start), end: to_index(end) }
}

fn to_index(x: f64) -> usize {
    if x.is_finite() && x > 0.0 {
        x as usize
    } else {
        0
    }
}

pub fn max_columns<S: AsRef<str>>(lines: &[S]) -> usize {
    let mut max = 0usize;
    for l in lines {
        let l = l.as_ref();
        let units = l.encode_utf16().count();
        if units * 4 <= max {
            continue;
        }
        let mut col = 0usize;
        for u in l.encode_utf16() {
            col += if u == 9 { 4 - col % 4 } else { 1 };
        }
        max = max.max(col);
    }
    max
}
