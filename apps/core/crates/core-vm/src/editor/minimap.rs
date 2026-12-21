pub const MAX_BANDS: usize = 240;
pub const FULL_BAR_CHARS: f64 = 100.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum MinimapTone {
    #[default]
    Plain,
    Matched,
    Added,
    Removed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MinimapRow {
    pub length: usize,
    pub tone: MinimapTone,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Band {
    pub first: usize,
    pub count: usize,
    pub weight: f64,
    pub tone: MinimapTone,
}

fn band_tone(slice: &[MinimapRow]) -> MinimapTone {
    [MinimapTone::Removed, MinimapTone::Added, MinimapTone::Matched]
        .into_iter()
        .find(|t| slice.iter().any(|r| r.tone == *t))
        .unwrap_or(MinimapTone::Plain)
}

pub fn bands(rows: &[MinimapRow], max_bands: usize) -> Vec<Band> {
    if rows.is_empty() || max_bands == 0 {
        return Vec::new();
    }
    let per = rows.len().div_ceil(max_bands);
    rows.chunks(per)
        .enumerate()
        .map(|(i, slice)| {
            let avg = slice.iter().map(|r| r.length).sum::<usize>() as f64 / slice.len() as f64;
            Band { first: i * per, count: slice.len(), weight: (avg / FULL_BAR_CHARS).min(1.0), tone: band_tone(slice) }
        })
        .collect()
}

pub fn fits(count: usize, row_height: f64, viewport_height: f64) -> bool {
    viewport_height > 0.0 && count as f64 * row_height <= viewport_height
}

pub fn line_at_fraction(fraction: f64, count: usize) -> usize {
    if count == 0 {
        return 0;
    }
    let i = (fraction * count as f64).floor();
    if i.is_nan() || i < 0.0 {
        0
    } else {
        (i as usize).min(count - 1)
    }
}

pub fn visible_range(top: usize, viewport_height: f64, row_height: f64, count: usize) -> std::ops::Range<usize> {
    if count == 0 || row_height <= 0.0 {
        return 0..0;
    }
    let lo = top.min(count - 1);
    let rows = ((viewport_height / row_height).ceil() as usize).max(1);
    lo..(lo + rows).min(count)
}
