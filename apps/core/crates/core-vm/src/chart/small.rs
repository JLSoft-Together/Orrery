use super::scale::r2;
use super::{Pt, Rect};
use serde::Serialize;

pub fn sparkline(values: &[f64], width: f64, height: f64) -> Vec<Pt> {
    let n = values.len();
    if n == 0 {
        return Vec::new();
    }
    let lo = values.iter().copied().fold(f64::INFINITY, f64::min);
    let hi = values.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    let span = if hi > lo { hi - lo } else { 1.0 };
    values
        .iter()
        .enumerate()
        .map(|(i, v)| {
            let x = if n == 1 { width / 2.0 } else { width * i as f64 / (n - 1) as f64 };
            let y = if hi > lo { height * (1.0 - (v - lo) / span) } else { height / 2.0 };
            Pt { x: r2(x), y: r2(y) }
        })
        .collect()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum GaugeLevel {
    Ok,
    Warn,
    Crit,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct GaugeGeom {
    pub track: Rect,
    pub fill: Rect,
    pub ratio: f64,
    pub level: GaugeLevel,
}

pub fn gauge(value: f64, max: f64, width: f64, height: f64) -> GaugeGeom {
    let ratio = if max > 0.0 && value.is_finite() { (value / max).clamp(0.0, 1.0) } else { 0.0 };
    let level = if ratio >= 0.9 {
        GaugeLevel::Crit
    } else if ratio >= 0.7 {
        GaugeLevel::Warn
    } else {
        GaugeLevel::Ok
    };
    GaugeGeom { track: Rect { x: 0.0, y: 0.0, w: width, h: height }, fill: Rect { x: 0.0, y: 0.0, w: r2(width * ratio), h: height }, ratio: r2(ratio), level }
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct HeatCell {
    pub rect: Rect,
    pub level: u8,
    pub index: usize,
}

pub fn heat_level(value: f64, max: f64) -> u8 {
    if value.is_nan() || max.is_nan() || value <= 0.0 || max <= 0.0 {
        return 0;
    }
    ((value / max * 4.0).ceil() as i64).clamp(1, 4) as u8
}

pub fn heatmap(values: &[f64], columns: usize, cell: f64, gap: f64) -> Vec<HeatCell> {
    let columns = columns.max(1);
    let max = values.iter().copied().fold(0.0, f64::max);
    values
        .iter()
        .enumerate()
        .map(|(i, v)| {
            let (col, row) = (i % columns, i / columns);
            let rect = Rect { x: r2(col as f64 * (cell + gap)), y: r2(row as f64 * (cell + gap)), w: cell, h: cell };
            HeatCell { rect, level: heat_level(*v, max), index: i }
        })
        .collect()
}

pub fn heatmap_size(count: usize, columns: usize, cell: f64, gap: f64) -> (f64, f64) {
    let columns = columns.max(1);
    let rows = count.div_ceil(columns);
    let dim = |n: usize| if n == 0 { 0.0 } else { n as f64 * cell + (n - 1) as f64 * gap };
    (dim(columns.min(count)), dim(rows))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sparkline_fits_box_and_flips_y() {
        let p = sparkline(&[0.0, 10.0, 5.0], 100.0, 20.0);
        assert_eq!(p[0], Pt { x: 0.0, y: 20.0 });
        assert_eq!(p[1], Pt { x: 50.0, y: 0.0 });
        assert_eq!(p[2].y, 10.0);
        assert_eq!(sparkline(&[3.0, 3.0], 10.0, 4.0)[0].y, 2.0);
        assert!(sparkline(&[], 1.0, 1.0).is_empty());
    }

    #[test]
    fn gauge_levels_switch_at_70_and_90() {
        assert_eq!(gauge(50.0, 100.0, 80.0, 6.0).level, GaugeLevel::Ok);
        assert_eq!(gauge(70.0, 100.0, 80.0, 6.0).level, GaugeLevel::Warn);
        assert_eq!(gauge(90.0, 100.0, 80.0, 6.0).level, GaugeLevel::Crit);
        let g = gauge(500.0, 100.0, 80.0, 6.0);
        assert_eq!(g.fill.w, 80.0);
        assert_eq!(gauge(1.0, 0.0, 80.0, 6.0).ratio, 0.0);
    }

    #[test]
    fn heat_levels_are_quartiles_with_zero_empty() {
        assert_eq!(heat_level(0.0, 10.0), 0);
        assert_eq!(heat_level(1.0, 10.0), 1);
        assert_eq!(heat_level(5.0, 10.0), 2);
        assert_eq!(heat_level(10.0, 10.0), 4);
        assert_eq!(heat_level(f64::NAN, 10.0), 0);
    }

    #[test]
    fn heatmap_places_cells_in_rows() {
        let h = heatmap(&[0.0, 1.0, 2.0, 4.0], 2, 10.0, 2.0);
        assert_eq!(h[3].rect, Rect { x: 12.0, y: 12.0, w: 10.0, h: 10.0 });
        assert_eq!(heatmap_size(4, 2, 10.0, 2.0), (22.0, 22.0));
        assert_eq!(heatmap_size(0, 2, 10.0, 2.0), (0.0, 0.0));
    }
}
