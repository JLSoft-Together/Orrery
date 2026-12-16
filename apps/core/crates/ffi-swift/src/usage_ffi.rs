use core_vm::derive::header::LIMITS_STALE_MS;
use core_vm::derive::usage::{cache_hit_rate, change, select_day, toggle_series, SeriesKey};
use core_vm::entities::parse_ms;

fn series_of(word: &str) -> Option<SeriesKey> {
    serde_json::from_value(serde_json::Value::String(word.to_string())).ok()
}

fn word_of(key: SeriesKey) -> String {
    match serde_json::to_value(key) {
        Ok(serde_json::Value::String(s)) => s,
        _ => String::new(),
    }
}

#[uniffi::export]
pub fn usage_change(current: f64, previous: f64) -> Option<f64> {
    change(current, previous)
}

#[uniffi::export]
pub fn usage_cache_hit_rate(input: f64, cache_write: f64, cache_read: f64) -> Option<f64> {
    cache_hit_rate(input, cache_write, cache_read)
}

#[uniffi::export]
pub fn usage_toggle_series(hidden: Vec<String>, key: String) -> Vec<String> {
    let Some(k) = series_of(&key) else { return hidden };
    let list: Vec<SeriesKey> = hidden.iter().filter_map(|w| series_of(w)).collect();
    toggle_series(&list, k).into_iter().map(word_of).collect()
}

#[uniffi::export]
pub fn usage_select_day(current: Option<String>, day: Option<String>, start: String, today: String) -> Option<String> {
    select_day(current.as_deref(), day.as_deref(), &start, &today)
}

#[uniffi::export]
pub fn usage_limits_stale(updated_at: Option<String>, now_ms: i64) -> bool {
    let at = updated_at.as_deref().map_or(f64::NAN, parse_ms);
    at.is_finite() && (now_ms as f64) - at > LIMITS_STALE_MS as f64
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn toggle_keeps_one_series_visible() {
        let hidden = vec!["cacheRead".to_string()];
        assert_eq!(usage_toggle_series(hidden.clone(), "cacheRead".into()), Vec::<String>::new());
        assert_eq!(usage_toggle_series(hidden, "input".into()), vec!["input".to_string(), "cacheRead".to_string()]);
        let three = vec!["input".to_string(), "output".to_string(), "cacheWrite".to_string()];
        assert_eq!(usage_toggle_series(three.clone(), "cacheRead".into()), three);
    }

    #[test]
    fn change_needs_a_previous_value() {
        assert_eq!(usage_change(5.0, 0.0), None);
        assert_eq!(usage_change(15.0, 10.0), Some(0.5));
    }

    #[test]
    fn select_day_toggles_and_clamps() {
        let s = |d: &str| Some(d.to_string());
        assert_eq!(usage_select_day(None, s("2026-12-10"), "2026-12-05".into(), "2026-12-12".into()), s("2026-12-10"));
        assert_eq!(usage_select_day(s("2026-12-10"), s("2026-12-10"), "2026-12-05".into(), "2026-12-12".into()), None);
        assert_eq!(usage_select_day(None, s("2026-12-01"), "2026-12-05".into(), "2026-12-12".into()), None);
    }

    #[test]
    fn stale_limits_need_an_old_stamp() {
        assert!(!usage_limits_stale(None, 0));
        assert!(usage_limits_stale(Some("2026-12-10T00:00:00Z".into()), 1_800_000_000_000));
        assert!(!usage_limits_stale(Some("2026-12-10T00:00:00Z".into()), 1_796_860_800_000 + 60_000));
    }
}
