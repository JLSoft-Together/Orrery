use core_store::extra::{LimitWindow, PlanLimits};
use core_store::model::Provider;
use serde::{Deserialize, Serialize};

use crate::derive::groups::{ended_today, group_of, SessionGroupKey};
use crate::derive::local::Zone;
use crate::entities::parse_ms;
use crate::state::MonitorState;

pub const LIMIT_ALERT_LEFT: i64 = 10;
pub const LIMIT_WARN_LEFT: i64 = 20;
pub const LIMITS_STALE_MS: i64 = 30 * 60_000;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum LimitKey {
    #[serde(rename = "fiveHour")]
    FiveHour,
    #[serde(rename = "sevenDay")]
    SevenDay,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum LimitLevel {
    Ok,
    Warn,
    Critical,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct WorstLimit {
    pub provider: Provider,
    pub key: LimitKey,
    pub left: i64,
    pub level: LimitLevel,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LimitRisk {
    pub provider: Provider,
    pub key: LimitKey,
    pub full_at_ms: i64,
}

pub fn limit_level(left: i64) -> LimitLevel {
    if left <= LIMIT_ALERT_LEFT {
        LimitLevel::Critical
    } else if left <= LIMIT_WARN_LEFT {
        LimitLevel::Warn
    } else {
        LimitLevel::Ok
    }
}

pub fn js_round(x: f64) -> f64 {
    (x + 0.5).floor()
}

fn windows(limits: &PlanLimits) -> [(LimitKey, Option<&LimitWindow>); 2] {
    [(LimitKey::FiveHour, limits.five_hour.as_ref()), (LimitKey::SevenDay, limits.seven_day.as_ref())]
}

pub fn worst_limit(claude: Option<&PlanLimits>, codex: Option<&PlanLimits>) -> Option<WorstLimit> {
    let mut best: Option<WorstLimit> = None;
    for (provider, limits) in [(Provider::Claude, claude), (Provider::Codex, codex)] {
        let Some(limits) = limits else { continue };
        for (key, w) in windows(limits) {
            let Some(w) = w else { continue };
            if !w.used_pct.0.is_finite() {
                continue;
            }
            let left = (100.0 - js_round(w.used_pct.0)).max(0.0) as i64;
            if best.is_none_or(|b| left < b.left) {
                best = Some(WorstLimit { provider, key, left, level: limit_level(left) });
            }
        }
    }
    best
}

pub fn limits_stale(limits: Option<&PlanLimits>, now_ms: i64) -> bool {
    let at = limits.map_or(f64::NAN, |l| parse_ms(&l.updated_at));
    at.is_finite() && (now_ms as f64) - at > LIMITS_STALE_MS as f64
}

pub fn limit_risk(claude: Option<&PlanLimits>, codex: Option<&PlanLimits>, now_ms: i64, within_ms: Option<i64>, only: Option<Provider>) -> Option<LimitRisk> {
    let mut best: Option<LimitRisk> = None;
    for (provider, limits) in [(Provider::Claude, claude), (Provider::Codex, codex)] {
        let Some(limits) = limits else { continue };
        if only.is_some_and(|o| o != provider) || limits_stale(Some(limits), now_ms) {
            continue;
        }
        for (key, w) in windows(limits) {
            let Some(w) = w else { continue };
            let Some(f) = w.forecast.as_ref() else { continue };
            let full_at = f.full_at.as_deref().map_or(f64::NAN, parse_ms);
            if f.before_reset != Some(true) || !w.used_pct.0.is_finite() || w.used_pct.0 >= 100.0 {
                continue;
            }
            if !full_at.is_finite() {
                continue;
            }
            let full_at_ms = full_at as i64;
            if full_at_ms <= now_ms || within_ms.is_some_and(|m| full_at_ms - now_ms > m) {
                continue;
            }
            if best.is_none_or(|b| full_at_ms < b.full_at_ms) {
                best = Some(LimitRisk { provider, key, full_at_ms });
            }
        }
    }
    best
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct HeaderSlice {
    pub needs: u32,
    pub running: u32,
    pub idle: u32,
    pub ended: u32,
    pub worst: Option<WorstLimit>,
    pub worst_stale: bool,
    pub risk: Option<LimitRisk>,
}

impl HeaderSlice {
    pub fn derive(state: &MonitorState, now_ms: i64, zone: &dyn Zone) -> HeaderSlice {
        let mut out = HeaderSlice::default();
        for t in state.terminals.values() {
            if !ended_today(t.as_ref(), now_ms, zone) {
                continue;
            }
            match group_of(t.status) {
                SessionGroupKey::Needs => out.needs += 1,
                SessionGroupKey::Running => out.running += 1,
                SessionGroupKey::Idle => out.idle += 1,
                SessionGroupKey::Ended => out.ended += 1,
            }
        }
        let claude = state.extras.limits.as_ref();
        let codex = state.extras.codex_limits.as_ref();
        out.worst = worst_limit(claude, codex);
        out.worst_stale = out.worst.is_some_and(|w| limits_stale(if w.provider == Provider::Codex { codex } else { claude }, now_ms));
        out.risk = limit_risk(claude, codex, now_ms, None, None);
        out
    }
}
