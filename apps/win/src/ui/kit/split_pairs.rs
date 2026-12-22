use core_vm::diff::{Fragment, Side};

pub type Pair = (Option<usize>, Option<usize>);

pub fn pair_rows(left: usize, right: usize, frags: &[Fragment]) -> Vec<Pair> {
    let mut out = Vec::with_capacity(left.max(right));
    let (mut l, mut r) = (0usize, 0usize);
    for f in frags {
        while l < f.l1_start.min(left) && r < f.l2_start.min(right) {
            out.push((Some(l), Some(r)));
            l += 1;
            r += 1;
        }
        let (a, b) = (f.l1_end.min(left).saturating_sub(l), f.l2_end.min(right).saturating_sub(r));
        out.extend((0..a.max(b)).map(|i| ((i < a).then_some(l + i), (i < b).then_some(r + i))));
        l += a;
        r += b;
    }
    let (a, b) = (left.saturating_sub(l), right.saturating_sub(r));
    out.extend((0..a.max(b)).map(|i| ((i < a).then_some(l + i), (i < b).then_some(r + i))));
    out
}

pub fn pair_of(frags: &[Fragment], side: Side, row: usize) -> usize {
    let mut extra = 0;
    for f in frags {
        let (start, end) = match side {
            Side::Left => (f.l1_start, f.l1_end),
            Side::Right => (f.l2_start, f.l2_end),
        };
        if row < end {
            break;
        }
        let tall = (f.l1_end - f.l1_start).max(f.l2_end - f.l2_start);
        extra += tall - (end - start);
    }
    row + extra
}

pub fn pair_start(frags: &[Fragment], f: &Fragment) -> usize {
    if f.l1_end > f.l1_start { pair_of(frags, Side::Left, f.l1_start) } else { pair_of(frags, Side::Right, f.l2_start) }
}

#[cfg(test)]
mod tests;
