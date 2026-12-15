use serde::{Deserialize, Serialize};

use crate::remote::{ser_num, ser_opt_num};

pub const SAMPLE_GAP_MS: f64 = 60_000.0;
pub const SAMPLE_KEEP_MS: f64 = 2.0 * 3_600_000.0;
pub const FORECAST_WINDOW_MS: f64 = 30.0 * 60_000.0;
pub const FORECAST_MIN_SPAN_MS: f64 = 15.0 * 60_000.0;
pub const FORECAST_MIN_RATE: f64 = 0.5;
pub const ETA_WINDOW_MS: f64 = 60.0 * 60_000.0;
pub const ETA_MIN_SPAN_MS: f64 = 15.0 * 60_000.0;
const RESET_DROP: f64 = 2.0;
const HOUR_MS: f64 = 3_600_000.0;

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct QuotaSample {
    #[serde(serialize_with = "ser_num")]
    pub at: f64,
    #[serde(serialize_with = "ser_num")]
    pub pct: f64,
}

pub fn push_sample(samples: &[QuotaSample], at: f64, pct: f64) -> Vec<QuotaSample> {
    if !pct.is_finite() || !at.is_finite() {
        return samples.to_vec();
    }
    let mut list: Vec<QuotaSample> = samples.iter().filter(|s| at - s.at <= SAMPLE_KEEP_MS && s.at <= at).copied().collect();
    if list.last().is_some_and(|l| pct < l.pct - RESET_DROP) {
        list.clear();
    }
    if let Some(prev) = list.last().copied() {
        if at - prev.at < SAMPLE_GAP_MS {
            if pct == prev.pct {
                return list;
            }
            list.pop();
        }
    }
    list.push(QuotaSample { at, pct });
    list
}

pub fn forecast_full_at(samples: &[QuotaSample], now_ms: f64, resets_at: Option<f64>) -> Option<f64> {
    let resets_at = resets_at.filter(|r| *r > now_ms)?;
    let recent: Vec<&QuotaSample> = samples.iter().filter(|s| now_ms - s.at <= FORECAST_WINDOW_MS && s.at <= now_ms).collect();
    if recent.len() < 2 {
        return None;
    }
    let (first, last) = (recent[0], recent[recent.len() - 1]);
    let span = last.at - first.at;
    if span < FORECAST_MIN_SPAN_MS {
        return None;
    }
    let per_hour = (last.pct - first.pct) / span * HOUR_MS;
    if !per_hour.is_finite() || per_hour < FORECAST_MIN_RATE || last.pct >= 100.0 {
        return None;
    }
    let full_at = last.at + (100.0 - last.pct) / per_hour * HOUR_MS;
    (full_at > now_ms && full_at < resets_at).then_some(full_at)
}

#[derive(Debug, Clone, Copy)]
struct MemoEntry {
    resets_at: Option<f64>,
    count: usize,
    last_at: f64,
    minute: f64,
    value: Option<f64>,
}

#[derive(Debug, Default)]
pub struct ForecastMemo {
    cache: std::collections::BTreeMap<String, MemoEntry>,
}

impl ForecastMemo {
    pub fn get(&mut self, key: &str, samples: &[QuotaSample], now_ms: f64, resets_at: Option<f64>) -> Option<f64> {
        let minute = (now_ms / 60_000.0).floor();
        let last_at = samples.last().map_or(0.0, |s| s.at);
        if let Some(hit) = self.cache.get(key) {
            if hit.minute == minute && hit.resets_at == resets_at && hit.count == samples.len() && hit.last_at == last_at {
                return hit.value;
            }
        }
        let value = forecast_full_at(samples, now_ms, resets_at);
        self.cache.insert(key.to_string(), MemoEntry { resets_at, count: samples.len(), last_at, minute, value });
        value
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum EtaReason {
    Ok,
    Nodata,
    Idle,
    Limit,
    Reset,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WindowEta {
    #[serde(serialize_with = "ser_opt_num")]
    pub per_hour: Option<f64>,
    #[serde(serialize_with = "ser_opt_num")]
    pub eta_ms: Option<f64>,
    pub reason: EtaReason,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EtaInput {
    pub samples: Vec<QuotaSample>,
    #[serde(default)]
    pub resets_at: Option<f64>,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EtaSummary {
    #[serde(serialize_with = "ser_opt_num")]
    pub per_hour: Option<f64>,
    #[serde(serialize_with = "ser_opt_num")]
    pub eta_ms: Option<f64>,
    pub no_data: bool,
}

const NO_DATA: WindowEta = WindowEta { per_hour: None, eta_ms: None, reason: EtaReason::Nodata };

pub fn window_eta(samples: &[QuotaSample], clock: f64, resets_at: Option<f64>) -> WindowEta {
    let now_ms = clock.max(samples.last().map_or(0.0, |s| s.at));
    let recent: Vec<&QuotaSample> = samples.iter().filter(|s| now_ms - s.at <= ETA_WINDOW_MS && s.at <= now_ms && s.pct.is_finite()).collect();
    if recent.len() < 2 {
        return NO_DATA;
    }
    let (first, last) = (recent[0], recent[recent.len() - 1]);
    let span = last.at - first.at;
    if span < ETA_MIN_SPAN_MS {
        return NO_DATA;
    }
    let per_hour = ((last.pct - first.pct) / span * HOUR_MS).max(0.0);
    if last.pct >= 100.0 {
        return WindowEta { per_hour: Some(per_hour), eta_ms: None, reason: EtaReason::Limit };
    }
    if per_hour <= 0.0 {
        return WindowEta { per_hour: Some(0.0), eta_ms: None, reason: EtaReason::Idle };
    }
    let eta_ms = (last.at + (100.0 - last.pct) / per_hour * HOUR_MS - now_ms).max(0.0);
    if resets_at.is_some_and(|r| r > now_ms && now_ms + eta_ms >= r) {
        return WindowEta { per_hour: Some(per_hour), eta_ms: None, reason: EtaReason::Reset };
    }
    WindowEta { per_hour: Some(per_hour), eta_ms: Some(eta_ms), reason: EtaReason::Ok }
}

pub fn summarize_eta(wins: &[Option<WindowEta>]) -> EtaSummary {
    let live: Vec<&WindowEta> = wins.iter().flatten().filter(|w| w.reason != EtaReason::Nodata).collect();
    if live.is_empty() {
        return EtaSummary { per_hour: None, eta_ms: None, no_data: true };
    }
    let mut hits: Vec<&&WindowEta> = live.iter().filter(|w| w.reason == EtaReason::Ok && w.eta_ms.is_some()).collect();
    hits.sort_by(|a, b| a.eta_ms.unwrap_or(0.0).total_cmp(&b.eta_ms.unwrap_or(0.0)));
    let hit = hits.first().map(|h| **h);
    let pick = hit.unwrap_or(live[0]);
    EtaSummary { per_hour: pick.per_hour, eta_ms: hit.and_then(|h| h.eta_ms), no_data: false }
}

pub fn eta_summary_of(five: Option<&EtaInput>, seven: Option<&EtaInput>, now_ms: f64) -> EtaSummary {
    let one = |i: Option<&EtaInput>| i.map(|i| window_eta(&i.samples, now_ms, i.resets_at));
    summarize_eta(&[one(five), one(seven)])
}

pub fn burn_label(per_hour: f64) -> String {
    let v = if per_hour >= 10.0 { (per_hour + 0.5).floor() } else { ((per_hour * 10.0) + 0.5).floor() / 10.0 };
    format!("{}%", crate::js::js_num(v))
}
