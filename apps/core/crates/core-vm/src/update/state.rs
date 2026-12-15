use serde::Deserialize;

const MB: f64 = 1024.0 * 1024.0;

#[derive(Debug, Clone, Default, Deserialize)]
pub struct UpdateRelease {
    pub version: String,
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct UpdateProgress {
    pub received: f64,
    pub total: f64,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct UpdateState {
    pub phase: String,
    pub release: Option<UpdateRelease>,
    pub progress: Option<UpdateProgress>,
    pub error: Option<String>,
    pub skipped: Option<String>,
}

pub fn update_available(s: Option<&UpdateState>) -> bool {
    let Some(s) = s else { return false };
    let Some(release) = &s.release else { return false };
    if matches!(s.phase.as_str(), "downloading" | "ready" | "installing") {
        return true;
    }
    let live = s.phase == "available" || (s.phase == "error" && s.error.as_deref() != Some("offline") && s.error.as_deref() != Some("feed"));
    live && s.skipped.as_deref() != Some(release.version.as_str())
}

pub fn progress_percent(s: Option<&UpdateState>) -> f64 {
    match s.and_then(|s| s.progress.as_ref()) {
        Some(p) if p.total > 0.0 => ((p.received / p.total) * 100.0).floor().min(100.0),
        _ => 0.0,
    }
}

pub(crate) fn to_fixed(x: f64, digits: u32) -> String {
    if x < 0.0 {
        return format!("-{}", to_fixed(-x, digits));
    }
    let scale = 10f64.powi(digits as i32);
    let n = (x * scale + 0.5).floor();
    render(n as i128, digits)
}

fn render(n: i128, digits: u32) -> String {
    if digits == 0 {
        return n.to_string();
    }
    let scale = 10i128.pow(digits);
    format!("{}.{:0width$}", n / scale, n % scale, width = digits as usize)
}

pub fn megabytes(bytes: f64) -> String {
    let digits = if bytes >= 100.0 * MB { 0 } else { 1 };
    if bytes.is_finite() && bytes.fract() == 0.0 && bytes.abs() < 1e15 {
        let mb = MB as i128;
        let b = (bytes.abs()) as i128;
        let scale = 10i128.pow(digits);
        let n = (b * scale * 2 + mb) / (2 * mb);
        let sign = if bytes < 0.0 { "-" } else { "" };
        return format!("{sign}{}", render(n, digits));
    }
    to_fixed(bytes / MB, digits)
}
