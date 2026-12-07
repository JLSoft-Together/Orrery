use std::path::PathBuf;

use indexmap::IndexMap;
use serde_json::{json, Value};

use super::forecast::{forecast_window, LimitSample, WindowKey};
use super::json_file::JsonFile;
use super::localtime::Zone;
use super::{system_clock, Clock};
use crate::extra::{LimitWindow, PlanLimits};
use crate::num::JsNum;

pub const DEFAULT_HOME: &str = "system";
const MAX_HOMES: usize = 16;

#[derive(Debug, Clone, Default)]
pub(super) struct WindowState {
    pub(super) resets_at: Option<String>,
    pub(super) samples: Vec<LimitSample>,
}

#[derive(Debug, Clone, Default)]
pub(super) struct HomeState {
    pub(super) windows: [WindowState; 2],
    last_at: String,
}

pub struct LimitHistory {
    pub(super) homes: IndexMap<String, HomeState>,
    system_key: String,
    file: Option<JsonFile>,
    zone: Zone,
    clock: Clock,
}

fn window_of(l: &PlanLimits, key: WindowKey) -> Option<&LimitWindow> {
    match key {
        WindowKey::FiveHour => l.five_hour.as_ref(),
        WindowKey::SevenDay => l.seven_day.as_ref(),
    }
}

fn load_home(raw: &Value) -> HomeState {
    let mut home = HomeState::default();
    for key in WindowKey::ALL {
        let Some(w) = raw.get(key.name()) else { continue };
        let Some(Value::Array(samples)) = w.get("samples") else { continue };
        let kept: Vec<LimitSample> = samples
            .iter()
            .filter_map(|s| Some(LimitSample { at: s.get("at")?.as_f64()?, pct: s.get("pct")?.as_f64()? }))
            .collect();
        home.windows[key.index()] = WindowState {
            resets_at: w.get("resetsAt").and_then(Value::as_str).map(String::from),
            samples: kept[kept.len().saturating_sub(500)..].to_vec(),
        };
    }
    home
}

fn home_json(home: &HomeState) -> Value {
    let mut out = serde_json::Map::new();
    for key in WindowKey::ALL {
        let w = &home.windows[key.index()];
        let samples: Vec<Value> = w.samples.iter().map(|s| json!({ "at": JsNum(s.at), "pct": JsNum(s.pct) })).collect();
        let mut o = serde_json::Map::new();
        if let Some(r) = &w.resets_at {
            o.insert("resetsAt".into(), json!(r));
        }
        o.insert("samples".into(), Value::Array(samples));
        out.insert(key.name().into(), Value::Object(o));
    }
    Value::Object(out)
}

impl LimitHistory {
    pub fn new(file: Option<PathBuf>) -> Self {
        Self::with_clock(file, Zone::Local, system_clock())
    }

    pub fn with_clock(file: Option<PathBuf>, zone: Zone, clock: Clock) -> Self {
        Self { homes: IndexMap::new(), system_key: DEFAULT_HOME.into(), file: file.map(|f| JsonFile::new(f, 60_000)), zone, clock }
    }

    pub fn with_system_key(mut self, key: impl Into<String>) -> Self {
        self.system_key = key.into();
        self
    }

    pub fn load(&mut self) {
        let Some(Value::Object(raw)) = self.file.as_ref().and_then(JsonFile::read) else { return };
        if let Some(Value::Object(by_home)) = raw.get("byHome") {
            for (k, v) in by_home.iter().take(MAX_HOMES) {
                self.homes.insert(k.clone(), load_home(v));
            }
        } else if raw.contains_key("fiveHour") || raw.contains_key("sevenDay") {
            self.homes.insert(self.system_key.clone(), load_home(&Value::Object(raw)));
        }
    }

    pub fn apply(&mut self, limits: Option<&PlanLimits>) -> Option<PlanLimits> {
        let limits = limits?;
        let Some(by_home) = &limits.by_home else {
            let key = self.system_key.clone();
            return Some(self.apply_home(&key, limits));
        };
        let mut applied: IndexMap<String, PlanLimits> = IndexMap::new();
        for (k, l) in by_home.iter().take(MAX_HOMES) {
            applied.insert(k.clone(), self.apply_home(k, l));
        }
        let top = if applied.contains_key(&self.system_key) {
            Some(self.system_key.clone())
        } else {
            applied.iter().find(|(_, l)| l.updated_at == limits.updated_at).map(|(k, _)| k.clone())
        };
        let mut out = limits.clone();
        if let Some(l) = top.and_then(|k| applied.get(&k)) {
            out.five_hour = l.five_hour.clone();
            out.seven_day = l.seven_day.clone();
        }
        out.by_home = Some(applied);
        Some(out)
    }

    fn apply_home(&mut self, key: &str, limits: &PlanLimits) -> PlanLimits {
        let zone = self.zone;
        let at = zone.parse_iso(&limits.updated_at).map(|n| n as f64);
        if !self.homes.contains_key(key) && self.homes.len() >= MAX_HOMES {
            return limits.clone();
        }
        let home = self.homes.entry(key.to_string()).or_default();
        let fresh = limits.updated_at != home.last_at && at.is_some();
        if fresh {
            home.last_at = limits.updated_at.clone();
        }
        let mut out = limits.clone();
        out.by_home = None;
        for wk in WindowKey::ALL {
            let Some(w) = window_of(limits, wk) else { continue };
            if let (true, Some(at)) = (fresh, at) {
                Self::record(home, wk, w, at, zone);
            }
            let forecast = forecast_window(&home.windows[wk.index()].samples, w.resets_at.as_deref(), wk.spec(), zone);
            let mut next = w.clone();
            if forecast.is_some() {
                next.forecast = forecast;
            }
            match wk {
                WindowKey::FiveHour => out.five_hour = Some(next),
                WindowKey::SevenDay => out.seven_day = Some(next),
            }
        }
        if fresh {
            let now = (self.clock)();
            if let Some(f) = &mut self.file {
                f.schedule(now);
            }
        }
        out
    }

    fn record(home: &mut HomeState, key: WindowKey, w: &LimitWindow, at: f64, zone: Zone) {
        let spec = key.spec();
        let state = &mut home.windows[key.index()];
        let last = state.samples.last().copied();
        let reset_moved = match (&w.resets_at, &state.resets_at) {
            (Some(a), Some(b)) => match (zone.parse_iso(a), zone.parse_iso(b)) {
                (Some(x), Some(y)) => ((x - y) as f64).abs() > 5.0 * 60_000.0,
                _ => false,
            },
            _ => false,
        };
        let used = w.used_pct.0;
        if reset_moved || last.is_some_and(|l| used < l.pct - 0.5) {
            state.samples.clear();
        }
        if let Some(r) = &w.resets_at {
            state.resets_at = Some(r.clone());
        }
        match state.samples.last_mut() {
            Some(prev) if at - prev.at < spec.step_ms => prev.pct = used,
            _ => state.samples.push(LimitSample { at, pct: used }),
        }
        state.samples.retain(|s| at - s.at <= spec.lookback_ms * 2.0);
    }

    fn state(&self) -> Value {
        let by_home: serde_json::Map<String, Value> = self.homes.iter().map(|(k, h)| (k.clone(), home_json(h))).collect();
        json!({ "version": 2, "byHome": by_home })
    }

    pub fn next_flush_at(&self) -> Option<i64> {
        self.file.as_ref().and_then(JsonFile::next_due)
    }

    pub fn poll(&mut self, now: i64) -> bool {
        let state = self.state();
        self.file.as_mut().is_some_and(|f| f.poll(now, || state))
    }

    pub fn save(&mut self) -> bool {
        let state = self.state();
        self.file.as_mut().is_some_and(|f| f.flush(|| state))
    }
}

#[cfg(test)]
mod tests;
