use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use crate::derive::header::js_round;
use crate::js::js_space;

pub const FONT_SCALES: [f64; 5] = [0.85, 1.0, 1.15, 1.3, 2.0];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum DensityKey {
    Small,
    Default,
    Large,
    Larger,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct DensityStep {
    pub value: f64,
    pub key: DensityKey,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Density {
    pub physical: Option<f64>,
    #[serde(rename = "override")]
    pub override_: Option<f64>,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct DevUiState {
    pub density: Density,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum LaunchKind {
    Uri,
    Activity,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct LaunchRow {
    pub key: String,
    pub kind: LaunchKind,
    pub target: String,
    pub activity: String,
    pub launcher: bool,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct DevDeepLink {
    pub activity: String,
    pub exported: bool,
    pub launcher: bool,
    pub links: Vec<String>,
}

fn truthy(v: Option<f64>) -> Option<f64> {
    v.filter(|x| *x != 0.0 && !x.is_nan())
}

pub fn density_steps(physical: Option<f64>) -> Vec<DensityStep> {
    let Some(p) = truthy(physical) else {
        return vec![DensityStep { value: 0.0, key: DensityKey::Default }];
    };
    vec![
        DensityStep { value: js_round(p * 0.85), key: DensityKey::Small },
        DensityStep { value: 0.0, key: DensityKey::Default },
        DensityStep { value: js_round(p * 1.15), key: DensityKey::Large },
        DensityStep { value: js_round(p * 1.3), key: DensityKey::Larger },
    ]
}

pub fn density_value(state: &DevUiState) -> f64 {
    let Some(o) = truthy(state.density.override_) else { return 0.0 };
    if state.density.physical == Some(o) {
        return 0.0;
    }
    if density_steps(state.density.physical).iter().any(|s| s.value == o) {
        o
    } else {
        -1.0
    }
}

pub fn font_value(scale: f64) -> f64 {
    FONT_SCALES.iter().copied().find(|f| (f - scale).abs() < 0.005).unwrap_or(-1.0)
}

pub fn launch_rows(activities: &[DevDeepLink]) -> Vec<LaunchRow> {
    let mut links = Vec::new();
    let mut starts = Vec::new();
    for a in activities {
        for uri in &a.links {
            links.push(LaunchRow { key: format!("u:{uri}:{}", a.activity), kind: LaunchKind::Uri, target: uri.clone(), activity: a.activity.clone(), launcher: a.launcher });
        }
        if a.exported {
            starts.push(LaunchRow { key: format!("a:{}", a.activity), kind: LaunchKind::Activity, target: a.activity.clone(), activity: a.activity.clone(), launcher: a.launcher });
        }
    }
    starts.sort_by_key(|r| std::cmp::Reverse(r.launcher));
    links.extend(starts);
    links
}

pub fn short_activity(cls: &str, pkg: Option<&str>) -> String {
    match pkg.filter(|p| !p.is_empty()) {
        Some(p) if cls.starts_with(&format!("{p}.")) => cls[p.len()..].to_string(),
        _ => cls.to_string(),
    }
}

pub fn is_launch_uri(s: &str) -> bool {
    if s.encode_utf16().count() > 2048 || s.chars().any(|c| (c as u32) <= 0x1f || c == '\u{7f}') {
        return false;
    }
    let Some((scheme, rest)) = s.split_once(':') else { return false };
    let mut chars = scheme.chars();
    let head = chars.next().is_some_and(|c| c.is_ascii_alphabetic());
    head && chars.all(|c| c.is_ascii_alphanumeric() || matches!(c, '+' | '.' | '-')) && !rest.is_empty() && !rest.chars().any(js_space)
}

pub fn is_package_name(s: &str) -> bool {
    if s.encode_utf16().count() > 255 {
        return false;
    }
    let parts: Vec<&str> = s.split('.').collect();
    parts.len() >= 2
        && parts.iter().all(|p| {
            let mut c = p.chars();
            c.next().is_some_and(|f| f.is_ascii_alphabetic()) && c.all(|c| c.is_ascii_alphanumeric() || c == '_')
        })
}
