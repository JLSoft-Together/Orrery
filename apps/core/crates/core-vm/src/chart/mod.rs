mod scale;
mod small;

pub use scale::{NiceScale, downsample, format_value, nice_scale, r2, tick_values};
pub use small::{GaugeGeom, GaugeLevel, HeatCell, gauge, heat_level, heatmap, heatmap_size, sparkline};

use serde::Serialize;

#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct Pt {
    pub x: f64,
    pub y: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct Rect {
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Line,
    Area,
    Bar,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Pad {
    pub left: f64,
    pub right: f64,
    pub top: f64,
    pub bottom: f64,
}

#[derive(Debug, Clone)]
pub struct ChartSpec {
    pub width: f64,
    pub height: f64,
    pub pad: Pad,
    pub kind: Kind,
    pub stacked: bool,
    pub y_ticks: usize,
    pub max_x_labels: usize,
    pub categories: Vec<String>,
    pub series: Vec<Vec<f64>>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Tick {
    pub value: f64,
    pub y: f64,
    pub label: String,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct XLabel {
    pub index: usize,
    pub x: f64,
    pub text: String,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ChartGeom {
    pub plot: Rect,
    pub y_min: f64,
    pub y_max: f64,
    pub baseline: f64,
    pub y_ticks: Vec<Tick>,
    pub x_labels: Vec<XLabel>,
    pub x_centers: Vec<f64>,
    pub lines: Vec<Vec<Pt>>,
    pub areas: Vec<Vec<Pt>>,
    pub bars: Vec<Vec<Rect>>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AltRow {
    pub label: String,
    pub values: Vec<String>,
}

fn count_of(spec: &ChartSpec) -> usize {
    spec.series.iter().map(Vec::len).max().unwrap_or(0).max(spec.categories.len())
}

fn value_at(series: &[f64], i: usize) -> f64 {
    series.get(i).copied().filter(|v| v.is_finite()).unwrap_or(0.0)
}

fn range_of(spec: &ChartSpec, n: usize) -> (f64, f64) {
    let (mut lo, mut hi) = (f64::INFINITY, f64::NEG_INFINITY);
    for i in 0..n {
        if spec.stacked && spec.kind != Kind::Line {
            let sum: f64 = spec.series.iter().map(|s| value_at(s, i)).sum();
            lo = lo.min(sum.min(0.0));
            hi = hi.max(sum.max(0.0));
        } else {
            for s in &spec.series {
                let v = value_at(s, i);
                lo = lo.min(v);
                hi = hi.max(v);
            }
        }
    }
    if !lo.is_finite() {
        return (0.0, 1.0);
    }
    if spec.kind != Kind::Line {
        lo = lo.min(0.0);
        hi = hi.max(0.0);
    }
    (lo, hi)
}

pub fn layout(spec: &ChartSpec) -> ChartGeom {
    let n = count_of(spec);
    let plot = Rect { x: spec.pad.left, y: spec.pad.top, w: (spec.width - spec.pad.left - spec.pad.right).max(0.0), h: (spec.height - spec.pad.top - spec.pad.bottom).max(0.0) };
    let (lo, hi) = range_of(spec, n);
    let sc = nice_scale(lo, hi, spec.y_ticks);
    let span = sc.max - sc.min;
    let y_of = |v: f64| r2(plot.y + plot.h * (1.0 - (v - sc.min) / span));
    let baseline = y_of(0.0f64.clamp(sc.min, sc.max));
    let y_ticks = tick_values(&sc).into_iter().map(|v| Tick { value: v, y: y_of(v), label: format_value(v, sc.step) }).collect();
    let bars_mode = spec.kind == Kind::Bar;
    let slot = if n == 0 { 0.0 } else { plot.w / n as f64 };
    let center = |i: usize| {
        if bars_mode {
            plot.x + slot * (i as f64 + 0.5)
        } else if n <= 1 {
            plot.x + plot.w / 2.0
        } else {
            plot.x + plot.w * i as f64 / (n - 1) as f64
        }
    };
    let x_centers: Vec<f64> = (0..n).map(|i| r2(center(i))).collect();
    let every = n.div_ceil(spec.max_x_labels.max(1)).max(1);
    let x_labels = (0..n).step_by(every).filter_map(|i| spec.categories.get(i).map(|t| XLabel { index: i, x: x_centers[i], text: t.clone() })).collect();
    let mut geom = ChartGeom { plot, y_min: sc.min, y_max: sc.max, baseline, y_ticks, x_labels, x_centers: x_centers.clone(), lines: Vec::new(), areas: Vec::new(), bars: Vec::new() };
    if bars_mode {
        let group = if spec.stacked { 1 } else { spec.series.len().max(1) };
        let bar_w = slot * 0.7 / group as f64;
        let mut acc = vec![0.0; n];
        for (si, s) in spec.series.iter().enumerate() {
            let mut rects = Vec::with_capacity(n);
            for (i, base) in acc.iter_mut().enumerate() {
                let v = value_at(s, i);
                let (from, to) = if spec.stacked { (*base, *base + v) } else { (0.0, v) };
                *base += v;
                let (ya, yb) = (y_of(from), y_of(to));
                let left = if spec.stacked { center(i) - bar_w / 2.0 } else { center(i) - slot * 0.35 + bar_w * si as f64 };
                rects.push(Rect { x: r2(left), y: ya.min(yb), w: r2(bar_w), h: r2((ya - yb).abs()) });
            }
            geom.bars.push(rects);
        }
        return geom;
    }
    let mut acc = vec![0.0; n];
    for s in &spec.series {
        let mut top = Vec::with_capacity(n);
        for i in 0..n {
            let v = value_at(s, i);
            let level = if spec.stacked && spec.kind == Kind::Area { acc[i] + v } else { v };
            acc[i] += v;
            top.push(Pt { x: x_centers[i], y: y_of(level) });
        }
        if spec.kind == Kind::Area && n > 0 {
            let mut poly = top.clone();
            poly.push(Pt { x: x_centers[n - 1], y: baseline });
            poly.push(Pt { x: x_centers[0], y: baseline });
            geom.areas.push(poly);
        }
        geom.lines.push(top);
    }
    geom
}

pub fn hit_index(geom: &ChartGeom, x: f64) -> Option<usize> {
    if geom.x_centers.is_empty() || x < geom.plot.x || x > geom.plot.x + geom.plot.w {
        return None;
    }
    geom.x_centers.iter().enumerate().min_by(|a, b| (a.1 - x).abs().total_cmp(&(b.1 - x).abs())).map(|(i, _)| i)
}

pub fn alt_rows(spec: &ChartSpec, series_names: &[String]) -> Vec<AltRow> {
    let n = count_of(spec);
    let (lo, hi) = range_of(spec, n);
    let step = nice_scale(lo, hi, spec.y_ticks).step;
    (0..n)
        .map(|i| {
            let label = spec.categories.get(i).cloned().unwrap_or_else(|| (i + 1).to_string());
            let values = spec
                .series
                .iter()
                .enumerate()
                .map(|(si, s)| {
                    let v = format_value(value_at(s, i), step);
                    match series_names.get(si) {
                        Some(name) if spec.series.len() > 1 => format!("{name} {v}"),
                        _ => v,
                    }
                })
                .collect();
            AltRow { label, values }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn spec(kind: Kind, stacked: bool) -> ChartSpec {
        ChartSpec {
            width: 300.0,
            height: 140.0,
            pad: Pad { left: 30.0, right: 10.0, top: 10.0, bottom: 20.0 },
            kind,
            stacked,
            y_ticks: 5,
            max_x_labels: 4,
            categories: ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"].map(String::from).to_vec(),
            series: vec![vec![3.0, 8.0, 5.0, 12.0, 0.0, 7.0, 9.0], vec![1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0]],
        }
    }

    #[test]
    fn line_points_stay_inside_plot_and_ordered() {
        let g = layout(&spec(Kind::Line, false));
        assert_eq!(g.lines.len(), 2);
        for p in g.lines.iter().flatten() {
            assert!(p.x >= g.plot.x && p.x <= g.plot.x + g.plot.w);
            assert!(p.y >= g.plot.y - 0.01 && p.y <= g.plot.y + g.plot.h + 0.01);
        }
        assert!(g.lines[0].windows(2).all(|w| w[0].x < w[1].x));
        assert!(g.y_ticks.first().unwrap().y > g.y_ticks.last().unwrap().y);
        assert!(g.areas.is_empty());
    }

    #[test]
    fn area_closes_to_baseline() {
        let g = layout(&spec(Kind::Area, false));
        let a = &g.areas[0];
        assert_eq!(a.len(), 9);
        assert_eq!(a[7].y, g.baseline);
        assert_eq!(g.y_min, 0.0);
    }

    #[test]
    fn grouped_bars_sit_side_by_side_inside_slot() {
        let g = layout(&spec(Kind::Bar, false));
        let slot = g.plot.w / 7.0;
        let (a, b) = (g.bars[0][0], g.bars[1][0]);
        assert!(b.x > a.x && b.x + b.w <= g.plot.x + slot + 0.01);
        assert!(a.y + a.h <= g.baseline + 0.01);
        assert_eq!(g.bars[0][4].h, 0.0);
    }

    #[test]
    fn stacked_bars_share_x_and_stack_up() {
        let g = layout(&spec(Kind::Bar, true));
        let (a, b) = (g.bars[0][1], g.bars[1][1]);
        assert_eq!(a.x, b.x);
        assert!((b.y + b.h - a.y).abs() < 0.02);
        assert!(g.y_max >= 10.0);
    }

    #[test]
    fn hit_index_snaps_to_nearest_category() {
        let g = layout(&spec(Kind::Bar, false));
        assert_eq!(hit_index(&g, g.x_centers[3] + 1.0), Some(3));
        assert_eq!(hit_index(&g, 1.0), None);
    }

    #[test]
    fn x_labels_thin_out_and_alt_rows_cover_all_points() {
        let s = spec(Kind::Line, false);
        let g = layout(&s);
        assert_eq!(g.x_labels.iter().map(|l| l.index).collect::<Vec<_>>(), vec![0, 2, 4, 6]);
        let alt = alt_rows(&s, &["A".to_string(), "B".to_string()]);
        assert_eq!(alt.len(), 7);
        assert_eq!(alt[3].label, "Thu");
        assert_eq!(alt[3].values, vec!["A 12", "B 4"]);
    }

    #[test]
    fn empty_and_single_point_do_not_panic() {
        let mut s = spec(Kind::Line, false);
        s.series = vec![];
        s.categories = vec![];
        assert!(layout(&s).lines.is_empty());
        s.series = vec![vec![4.0]];
        s.categories = vec!["x".into()];
        let g = layout(&s);
        assert_eq!(g.lines[0].len(), 1);
        assert_eq!(g.lines[0][0].x, 160.0);
    }
}
