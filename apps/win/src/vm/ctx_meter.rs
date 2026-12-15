use std::collections::BTreeSet;

pub const METER_WARN_AT: f64 = 0.8;
pub const CONTEXT_WARN_DEFAULT: u64 = 500_000;
pub const CONTEXT_WARN_MAX: u64 = 2_000_000;
pub const WARNED_MAX: usize = 200;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MeterTone {
    Ok,
    Warn,
    Over,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MeterState {
    pub ratio: f64,
    pub fill: f32,
    pub now: u64,
    pub max: u64,
    pub tone: MeterTone,
}

pub fn meter_state(tokens: Option<u64>, limit: Option<u64>) -> Option<MeterState> {
    let (t, l) = (tokens?, limit?);
    if t == 0 || l == 0 {
        return None;
    }
    let ratio = t as f64 / l as f64;
    let tone = if ratio > 1.0 {
        MeterTone::Over
    } else if ratio >= METER_WARN_AT {
        MeterTone::Warn
    } else {
        MeterTone::Ok
    };
    Some(MeterState { ratio, fill: ratio.min(1.0) as f32, now: t, max: l, tone })
}

pub fn clamp_warn(v: u64) -> u64 {
    v.min(CONTEXT_WARN_MAX)
}

pub fn over_warn(tokens: Option<u64>, threshold: u64) -> bool {
    threshold > 0 && tokens.is_some_and(|t| t >= threshold)
}

pub fn crossings(armed: &BTreeSet<String>, samples: &[(String, Option<u64>)], threshold: u64) -> (Vec<String>, BTreeSet<String>) {
    let mut next = BTreeSet::new();
    let mut fire = Vec::new();
    for (id, tokens) in samples {
        if tokens.is_none() && armed.contains(id) {
            next.insert(id.clone());
            continue;
        }
        if !over_warn(*tokens, threshold) {
            continue;
        }
        next.insert(id.clone());
        if !armed.contains(id) {
            fire.push(id.clone());
        }
    }
    (fire, next)
}

pub fn keep_warned(armed: BTreeSet<String>) -> Vec<String> {
    let v: Vec<String> = armed.into_iter().collect();
    let skip = v.len().saturating_sub(WARNED_MAX);
    v.into_iter().skip(skip).collect()
}

pub fn compact_tokens(n: u64) -> String {
    if n >= 1_000_000 {
        format!("{:.1}M", n as f64 / 1_000_000.0)
    } else if n >= 1000 {
        format!("{}k", n / 1000)
    } else {
        n.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn meter_needs_real_numbers() {
        assert_eq!(meter_state(None, Some(100)), None);
        assert_eq!(meter_state(Some(0), Some(100)), None);
        assert_eq!(meter_state(Some(50), Some(100)).map(|m| m.tone), Some(MeterTone::Ok));
        assert_eq!(meter_state(Some(80), Some(100)).map(|m| m.tone), Some(MeterTone::Warn));
        let over = meter_state(Some(150), Some(100)).unwrap();
        assert_eq!((over.tone, over.fill), (MeterTone::Over, 1.0));
    }

    #[test]
    fn crossing_fires_once_and_keeps_armed_without_data() {
        let armed = BTreeSet::new();
        let (fire, armed) = crossings(&armed, &[("a".into(), Some(600_000)), ("b".into(), Some(10))], CONTEXT_WARN_DEFAULT);
        assert_eq!(fire, vec!["a".to_owned()]);
        let (fire, armed) = crossings(&armed, &[("a".into(), None)], CONTEXT_WARN_DEFAULT);
        assert!(fire.is_empty() && armed.contains("a"));
        let (fire, armed) = crossings(&armed, &[("a".into(), Some(700_000))], CONTEXT_WARN_DEFAULT);
        assert!(fire.is_empty() && armed.len() == 1);
        assert!(!over_warn(Some(1), 0));
        assert_eq!(clamp_warn(9_000_000), CONTEXT_WARN_MAX);
    }

    #[test]
    fn warned_list_is_capped_and_tokens_compact() {
        let many: BTreeSet<String> = (0..300).map(|i| format!("{i:03}")).collect();
        assert_eq!(keep_warned(many).len(), WARNED_MAX);
        assert_eq!((compact_tokens(950), compact_tokens(42_300), compact_tokens(1_250_000)), ("950".into(), "42k".into(), "1.2M".into()));
    }
}
