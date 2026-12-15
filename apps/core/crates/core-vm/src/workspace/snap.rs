use serde::{Deserialize, Serialize};

pub const SNAP_STOPS: [f64; 3] = [1.0 / 3.0, 1.0 / 2.0, 2.0 / 3.0];
pub const SNAP_PX: f64 = 12.0;
pub const HINT_MIN_PANES: usize = 5;
pub const HINT_MIN_W: f64 = 360.0;
pub const HINT_MIN_H: f64 = 180.0;
pub const SKIP_KEY: &str = "ccm.next.splitHintSkip";
pub const SKIP_MAX: usize = 200;

pub fn snap_ratio(ratio: f64, span_px: f64, threshold: Option<f64>, stops: Option<&[f64]>) -> f64 {
    let threshold = threshold.unwrap_or(SNAP_PX);
    let stops = stops.unwrap_or(&SNAP_STOPS);
    if span_px.is_nan() || span_px <= 0.0 || !ratio.is_finite() {
        return ratio;
    }
    let mut best = ratio;
    let mut best_dist = f64::INFINITY;
    for &s in stops {
        let d = (ratio - s).abs() * span_px;
        if d <= threshold && d < best_dist {
            best = s;
            best_dist = d;
        }
    }
    best
}

pub fn snapped_stop(ratio: f64, stops: Option<&[f64]>) -> Option<f64> {
    stops.unwrap_or(&SNAP_STOPS).iter().copied().find(|s| (s - ratio).abs() < 1e-9)
}

pub fn ratio_label(ratio: f64) -> String {
    let a = (1f64.min(0f64.max(ratio)) * 100.0 + 0.5).floor() as i64;
    format!("{a} / {}", 100 - a)
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PaneSize {
    pub key: String,
    pub w: f64,
    pub h: f64,
}

pub fn is_cramped(w: f64, h: f64, min_w: Option<f64>, min_h: Option<f64>) -> bool {
    w < min_w.unwrap_or(HINT_MIN_W) || h < min_h.unwrap_or(HINT_MIN_H)
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct HintOpts {
    pub min_panes: Option<usize>,
    pub min_w: Option<f64>,
    pub min_h: Option<f64>,
}

pub fn split_suggestion(panes: &[PaneSize], opts: HintOpts) -> Option<Vec<String>> {
    if panes.len() < opts.min_panes.unwrap_or(HINT_MIN_PANES) {
        return None;
    }
    if panes.iter().any(|p| p.w.is_nan() || p.w <= 0.0 || p.h.is_nan() || p.h <= 0.0) {
        return None;
    }
    let small: Vec<&PaneSize> = panes.iter().filter(|p| is_cramped(p.w, p.h, opts.min_w, opts.min_h)).collect();
    if small.is_empty() {
        return None;
    }
    if small.len() < panes.len() {
        return Some(small.iter().map(|p| p.key.clone()).collect());
    }
    Some(panes[panes.len() - panes.len() / 2..].iter().map(|p| p.key.clone()).collect())
}

pub fn parse_skipped(raw: Option<&str>) -> Vec<String> {
    let Some(raw) = raw.filter(|r| !r.is_empty()) else { return Vec::new() };
    match serde_json::from_str::<serde_json::Value>(raw) {
        Ok(serde_json::Value::Array(a)) => {
            let list: Vec<String> = a.into_iter().filter_map(|v| v.as_str().map(str::to_string)).collect();
            let from = list.len().saturating_sub(SKIP_MAX);
            list[from..].to_vec()
        }
        _ => Vec::new(),
    }
}

pub fn add_skipped(list: &[String], key: &str) -> Vec<String> {
    let mut out: Vec<String> = list.iter().filter(|k| *k != key).cloned().collect();
    out.push(key.to_string());
    let from = out.len().saturating_sub(SKIP_MAX);
    out.split_off(from)
}
