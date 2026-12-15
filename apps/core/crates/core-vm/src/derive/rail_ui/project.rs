use serde::Serialize;

use crate::derive::rail::{RailCheckout, RailState};
use crate::remote::{ser_num, ser_opt_num};

#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct RunCounts {
    #[serde(serialize_with = "ser_num")]
    pub running: f64,
    #[serde(serialize_with = "ser_num")]
    pub waiting: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum AgoKey {
    Now,
    Minutes,
    Hours,
    Yesterday,
    Days,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct Ago {
    pub key: AgoKey,
    #[serde(skip_serializing_if = "Option::is_none", serialize_with = "ser_opt_num")]
    pub n: Option<f64>,
}

pub fn monogram(name: &str) -> String {
    let t = crate::js::js_trim(name);
    t.chars().find(|c| c.is_alphanumeric()).map_or_else(|| "?".to_string(), |c| c.to_uppercase().collect())
}

pub fn run_counts(checkouts: &[RailCheckout]) -> RunCounts {
    let (mut running, mut waiting) = (0.0, 0.0);
    for r in checkouts.iter().flat_map(|k| &k.rows) {
        match r.state {
            RailState::Working | RailState::Subagents => running += 1.0,
            RailState::Asked => waiting += 1.0,
            _ => {}
        }
    }
    RunCounts { running, waiting }
}

pub fn last_active(checkouts: &[RailCheckout]) -> Option<f64> {
    let best = checkouts.iter().flat_map(|k| &k.rows).map(|r| r.since).fold(0.0, f64::max);
    (best > 0.0).then_some(best)
}

pub fn ago_of(at: f64, now: f64) -> Ago {
    let sec = ((now - at) / 1000.0 + 0.5).floor().max(0.0);
    if sec < 60.0 {
        return Ago { key: AgoKey::Now, n: None };
    }
    if sec < 3600.0 {
        return Ago { key: AgoKey::Minutes, n: Some((sec / 60.0).floor()) };
    }
    if sec < 86_400.0 {
        return Ago { key: AgoKey::Hours, n: Some((sec / 3600.0).floor()) };
    }
    let days = (sec / 86_400.0).floor();
    if days == 1.0 {
        Ago { key: AgoKey::Yesterday, n: None }
    } else {
        Ago { key: AgoKey::Days, n: Some(days) }
    }
}
