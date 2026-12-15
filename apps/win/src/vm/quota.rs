use std::collections::HashMap;

pub const SAMPLE_GAP_SECS: i64 = 60;
pub const SAMPLE_KEEP_SECS: i64 = 2 * 3600;
pub const FORECAST_WINDOW_SECS: i64 = 30 * 60;
pub const FORECAST_MIN_SPAN_SECS: i64 = 15 * 60;
pub const FORECAST_MIN_RATE_PER_HOUR: f64 = 0.5;
const RESET_DROP: f64 = 2.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct QuotaSample {
    pub at: i64,
    pub pct: f64,
}

pub fn push_sample(samples: &[QuotaSample], at: i64, pct: f64) -> Vec<QuotaSample> {
    if !pct.is_finite() {
        return samples.to_vec();
    }
    let mut list: Vec<QuotaSample> = samples.iter().filter(|s| at - s.at <= SAMPLE_KEEP_SECS && s.at <= at).copied().collect();
    if list.last().is_some_and(|last| pct < last.pct - RESET_DROP) {
        list.clear();
    }
    if let Some(prev) = list.last().copied().filter(|p| at - p.at < SAMPLE_GAP_SECS) {
        if pct == prev.pct {
            return list;
        }
        list.pop();
    }
    list.push(QuotaSample { at, pct });
    list
}

pub fn forecast_full_at(samples: &[QuotaSample], now: i64, resets_at: Option<i64>) -> Option<i64> {
    let resets_at = resets_at.filter(|r| *r > now)?;
    let recent: Vec<&QuotaSample> = samples.iter().filter(|s| now - s.at <= FORECAST_WINDOW_SECS && s.at <= now).collect();
    let (first, last) = (recent.first()?, recent.last()?);
    if recent.len() < 2 {
        return None;
    }
    let span = last.at - first.at;
    if span < FORECAST_MIN_SPAN_SECS {
        return None;
    }
    let per_hour = (last.pct - first.pct) / span as f64 * 3600.0;
    if !per_hour.is_finite() || per_hour < FORECAST_MIN_RATE_PER_HOUR || last.pct >= 100.0 {
        return None;
    }
    let full_at = last.at as f64 + (100.0 - last.pct) / per_hour * 3600.0;
    (full_at > now as f64 && full_at < resets_at as f64).then_some(full_at.round() as i64)
}

#[derive(Clone, Debug, PartialEq)]
struct MemoEntry {
    resets_at: Option<i64>,
    count: usize,
    last_at: i64,
    minute: i64,
    value: Option<i64>,
}

#[derive(Clone, Debug, Default)]
pub struct ForecastMemo {
    cache: HashMap<String, MemoEntry>,
    pub computes: usize,
}

impl ForecastMemo {
    pub fn get(&mut self, key: &str, samples: &[QuotaSample], now: i64, resets_at: Option<i64>) -> Option<i64> {
        let minute = now.div_euclid(60);
        let last_at = samples.last().map_or(0, |s| s.at);
        if let Some(hit) = self.cache.get(key).filter(|h| h.minute == minute && h.resets_at == resets_at && h.count == samples.len() && h.last_at == last_at) {
            return hit.value;
        }
        let value = forecast_full_at(samples, now, resets_at);
        self.computes += 1;
        self.cache.insert(key.to_owned(), MemoEntry { resets_at, count: samples.len(), last_at, minute, value });
        value
    }
}

#[derive(Clone, Debug, Default)]
pub struct QuotaForecast {
    samples: HashMap<String, Vec<QuotaSample>>,
    memo: ForecastMemo,
}

impl QuotaForecast {
    pub fn take(&mut self, key: &str, now: i64, pct: f64) {
        let next = push_sample(self.samples.get(key).map_or(&[][..], Vec::as_slice), now, pct);
        self.samples.insert(key.to_owned(), next);
    }

    pub fn samples(&self, key: &str) -> &[QuotaSample] {
        self.samples.get(key).map_or(&[], Vec::as_slice)
    }

    pub fn full_at(&mut self, key: &str, now: i64, resets_at: Option<i64>) -> Option<i64> {
        let list = self.samples.get(key).map_or(&[][..], Vec::as_slice);
        let at = now.max(list.last().map_or(0, |s| s.at));
        self.memo.get(key, list, at, resets_at)
    }
}

pub fn observe(f: &mut QuotaForecast, key: &str, limits: Option<&crate::vm::dto::PlanLimits>, now: i64) -> Option<i64> {
    let w = limits?.five_hour.as_ref()?;
    f.take(key, now, w.used_pct);
    let resets = w.resets_at.as_deref().and_then(|r| r.parse::<jiff::Timestamp>().ok()).map(|t| t.as_second());
    f.full_at(key, now, resets)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn observe_needs_a_real_window_and_enough_history() {
        let mut f = QuotaForecast::default();
        assert_eq!(observe(&mut f, "claude", None, T0), None);
        let lim = |pct: f64| crate::vm::dto::PlanLimits {
            five_hour: Some(crate::vm::dto::LimitWindow { used_pct: pct, resets_at: Some("2030-01-01T00:00:00Z".into()) }),
            ..Default::default()
        };
        assert_eq!(observe(&mut f, "claude", Some(&lim(10.0)), T0), None);
        let mut last = None;
        for i in 1..=20 {
            last = observe(&mut f, "claude", Some(&lim(10.0 + i as f64)), T0 + i * MIN);
        }
        assert!(last.is_some_and(|at| at > T0 + 20 * MIN));
    }

    const MIN: i64 = 60;
    const T0: i64 = 1_800_000_000;

    fn series(pairs: &[(i64, f64)]) -> Vec<QuotaSample> {
        pairs.iter().map(|(m, pct)| QuotaSample { at: T0 + m * MIN, pct: *pct }).collect()
    }

    #[test]
    fn projects_full_time() {
        let now = T0 + 20 * MIN;
        assert_eq!(forecast_full_at(&series(&[(0, 40.0), (20, 50.0)]), now, Some(now + 5 * 3600)), Some(T0 + 120 * MIN));
    }

    #[test]
    fn stays_silent() {
        let at = |m: i64| T0 + m * MIN;
        assert_eq!(forecast_full_at(&series(&[(0, 40.0), (10, 60.0)]), at(10), Some(at(300))), None);
        assert_eq!(forecast_full_at(&series(&[(0, 40.0), (20, 40.0)]), at(20), Some(at(300))), None);
        assert_eq!(forecast_full_at(&series(&[(0, 40.0), (20, 50.0)]), at(20), Some(at(80))), None);
        let s = series(&[(0, 40.0), (20, 60.0)]);
        assert_eq!(forecast_full_at(&s, at(20), None), None);
        assert_eq!(forecast_full_at(&s, at(120), Some(at(600))), None);
        assert_eq!(forecast_full_at(&series(&[(0, 90.0), (20, 100.0)]), at(20), Some(at(600))), None);
    }

    #[test]
    fn push_keeps_one_a_minute_and_two_hours() {
        let mut s = push_sample(&[], T0, 10.0);
        s = push_sample(&s, T0 + 20, 11.0);
        assert_eq!(s, vec![QuotaSample { at: T0 + 20, pct: 11.0 }]);
        s = push_sample(&s, T0 + 3 * 3600, 20.0);
        assert_eq!(s.len(), 1);
        assert_eq!(push_sample(&s, T0 + 3 * 3600 + 10, 20.0), s);
        assert_eq!(push_sample(&s, T0 + 5 * 3600, f64::NAN), s);
    }

    #[test]
    fn push_drops_history_after_reset() {
        let s = push_sample(&series(&[(0, 80.0), (20, 90.0)]), T0 + 30 * MIN, 2.0);
        assert_eq!(s, vec![QuotaSample { at: T0 + 30 * MIN, pct: 2.0 }]);
        assert_eq!(forecast_full_at(&s, T0 + 30 * MIN, Some(T0 + 5 * 3600)), None);
    }

    #[test]
    fn memo_computes_once_per_minute() {
        let mut memo = ForecastMemo::default();
        let samples = series(&[(0, 10.0), (20, 30.0)]);
        let resets = Some(T0 + 600 * MIN);
        let base = T0 + 21 * MIN;
        for i in 0..30 {
            memo.get("claude:5h", &samples, base + i, resets);
        }
        assert_eq!(memo.computes, 1);
        memo.get("claude:5h", &samples, base + 61, resets);
        assert_eq!(memo.computes, 2);
    }

    #[test]
    fn memo_recomputes_on_change() {
        let mut memo = ForecastMemo::default();
        let now = T0 + 21 * MIN;
        let resets = Some(T0 + 600 * MIN);
        memo.get("k", &series(&[(0, 10.0), (20, 30.0)]), now, resets);
        let more = series(&[(0, 10.0), (20, 30.0), (21, 32.0)]);
        memo.get("k", &more, now, resets);
        memo.get("k", &more, now, Some(T0 + 601 * MIN));
        assert_eq!(memo.computes, 3);
    }

    #[test]
    fn store_collects_and_forecasts() {
        let mut q = QuotaForecast::default();
        for m in 0..=20 {
            q.take("claude:5h", T0 + m * MIN, 40.0 + m as f64 * 0.5);
        }
        assert_eq!(q.samples("claude:5h").len(), 21);
        assert_eq!(q.full_at("claude:5h", T0 + 20 * MIN, Some(T0 + 600 * MIN)), Some(T0 + 120 * MIN));
        assert_eq!(q.full_at("none", T0, Some(T0 + 600 * MIN)), None);
    }
}
