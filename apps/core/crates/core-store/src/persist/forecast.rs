use super::jsstr::js_round;
use super::localtime::Zone;
use crate::extra::LimitForecast;
use crate::num::JsNum;
use crate::time::iso_of_ms;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LimitSample {
    pub at: f64,
    pub pct: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WindowKey {
    FiveHour,
    SevenDay,
}

impl WindowKey {
    pub(super) const ALL: [WindowKey; 2] = [WindowKey::FiveHour, WindowKey::SevenDay];

    pub(super) fn name(self) -> &'static str {
        match self {
            WindowKey::FiveHour => "fiveHour",
            WindowKey::SevenDay => "sevenDay",
        }
    }

    pub(super) fn index(self) -> usize {
        self as usize
    }

    pub fn spec(self) -> WindowSpec {
        match self {
            WindowKey::FiveHour => WindowSpec { lookback_ms: 60.0 * 60_000.0, min_span_ms: 10.0 * 60_000.0, step_ms: 60_000.0 },
            WindowKey::SevenDay => WindowSpec { lookback_ms: 24.0 * 3_600_000.0, min_span_ms: 2.0 * 3_600_000.0, step_ms: 10.0 * 60_000.0 },
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WindowSpec {
    pub lookback_ms: f64,
    pub min_span_ms: f64,
    pub step_ms: f64,
}

const MIN_PCT_PER_HOUR: f64 = 0.05;

fn round1(n: f64) -> f64 {
    js_round(n * 10.0) / 10.0
}

pub fn forecast_window(samples: &[LimitSample], resets_at: Option<&str>, spec: WindowSpec, zone: Zone) -> Option<LimitForecast> {
    let last = samples.last()?;
    let recent: Vec<&LimitSample> = samples.iter().filter(|s| last.at - s.at <= spec.lookback_ms).collect();
    let first = recent.first()?;
    if recent.len() < 2 || last.at - first.at < spec.min_span_ms {
        return None;
    }
    let n = recent.len() as f64;
    let mx = recent.iter().fold(0.0, |a, s| a + s.at) / n;
    let my = recent.iter().fold(0.0, |a, s| a + s.pct) / n;
    let (mut num, mut den) = (0.0, 0.0);
    for s in &recent {
        num += (s.at - mx) * (s.pct - my);
        den += (s.at - mx) * (s.at - mx);
    }
    let slope = if den > 0.0 { num / den } else { 0.0 };
    let pct_per_hour = slope * 3_600_000.0;
    if pct_per_hour < MIN_PCT_PER_HOUR || last.pct >= 100.0 {
        return Some(LimitForecast { pct_per_hour: JsNum(round1(pct_per_hour.max(0.0))), full_at: None, before_reset: None });
    }
    let full_ms = last.at + (100.0 - last.pct) / slope;
    let reset = resets_at.and_then(|r| zone.parse_iso(r)).map(|r| r as f64);
    Some(LimitForecast {
        pct_per_hour: JsNum(round1(pct_per_hour)),
        full_at: Some(iso_of_ms(full_ms as i64)),
        before_reset: Some(reset.is_none_or(|r| full_ms < r)),
    })
}

pub use super::limit_history::LimitHistory;

#[cfg(test)]
mod tests {
    use super::*;

    const Z: Zone = Zone::Fixed(0);

    fn samples(points: &[(f64, f64)]) -> Vec<LimitSample> {
        points.iter().map(|&(at, pct)| LimitSample { at, pct }).collect()
    }

    #[test]
    fn forecast_needs_span_and_a_real_burn_rate() {
        let spec = WindowKey::FiveHour.spec();
        assert_eq!(forecast_window(&samples(&[(0.0, 10.0)]), None, spec, Z), None);
        assert_eq!(forecast_window(&samples(&[(0.0, 10.0), (60_000.0, 11.0)]), None, spec, Z), None);
        let flat = forecast_window(&samples(&[(0.0, 10.0), (900_000.0, 10.0)]), None, spec, Z).unwrap();
        assert_eq!(flat, LimitForecast { pct_per_hour: JsNum(0.0), full_at: None, before_reset: None });
        let steady = samples(&[(0.0, 10.0), (900_000.0, 20.0), (1_800_000.0, 30.0)]);
        let f = forecast_window(&steady, Some("1970-01-01T05:00:00.000Z"), spec, Z).unwrap();
        assert_eq!(f.pct_per_hour, JsNum(40.0));
        assert_eq!(f.full_at.as_deref(), Some("1970-01-01T02:15:00.000Z"));
        assert_eq!(f.before_reset, Some(true));
        let late = forecast_window(&steady, Some("1970-01-01T01:00:00.000Z"), spec, Z).unwrap();
        assert_eq!(late.before_reset, Some(false));
        assert_eq!(forecast_window(&steady, None, spec, Z).unwrap().before_reset, Some(true));
        let full = forecast_window(&samples(&[(0.0, 90.0), (900_000.0, 100.0)]), None, spec, Z).unwrap();
        assert_eq!((full.pct_per_hour, full.full_at), (JsNum(40.0), None));
    }
}
