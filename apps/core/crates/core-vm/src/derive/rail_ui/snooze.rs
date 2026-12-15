use std::collections::BTreeMap;

use serde_json::Value;

use crate::derive::rail_live::{clamp_snooze, is_snoozed_at, prune_snoozed, snooze_until, AttnKind};

pub const STORE_KEY: &str = "ccm.railSnooze";
const MAX_SAVED: usize = 500;

#[derive(Debug, Clone, Default, PartialEq)]
pub struct SnoozeSaved {
    pub until: BTreeMap<String, f64>,
    pub since: BTreeMap<String, f64>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum SinceNow {
    Unknown,
    Gone,
    At(f64),
}

#[derive(Debug, Clone, PartialEq)]
pub struct SnoozeUndo {
    key: String,
    prev: Option<f64>,
    prev_since: Option<f64>,
}

fn nums(v: Option<&Value>) -> BTreeMap<String, f64> {
    let Some(Value::Object(o)) = v else { return BTreeMap::new() };
    o.iter().filter_map(|(k, x)| x.as_f64().filter(|n| n.is_finite()).map(|n| (k.clone(), n))).take(MAX_SAVED).collect()
}

pub fn load_saved(raw: Option<&str>, now_ms: f64) -> SnoozeSaved {
    let Some(v) = raw.and_then(|r| serde_json::from_str::<Value>(r).ok()).filter(Value::is_object) else {
        return SnoozeSaved::default();
    };
    let until = prune_snoozed(&nums(v.get("until")), now_ms, None);
    let since = nums(v.get("since")).into_iter().filter(|(k, _)| until.contains_key(k)).collect();
    SnoozeSaved { until, since }
}

pub fn saved_json(s: &SnoozeSaved) -> String {
    serde_json::json!({ "until": s.until, "since": s.since }).to_string()
}

#[derive(Default)]
pub struct RailSnooze {
    saved: SnoozeSaved,
}

impl RailSnooze {
    pub fn from_saved(saved: SnoozeSaved) -> RailSnooze {
        RailSnooze { saved }
    }

    pub fn saved(&self) -> &SnoozeSaved {
        &self.saved
    }

    pub fn is_snoozed(&self, key: &str, now_ms: f64) -> bool {
        is_snoozed_at(&self.saved.until, key, now_ms)
    }

    pub fn snooze(&mut self, key: &str, kind: AttnKind, minutes: f64, now_ms: f64, since_of: Option<f64>) -> (f64, SnoozeUndo) {
        let undo = SnoozeUndo { key: key.to_string(), prev: self.saved.until.get(key).copied(), prev_since: self.saved.since.get(key).copied() };
        let m = clamp_snooze(kind, minutes);
        let mut until = prune_snoozed(&self.saved.until, now_ms, None);
        until.insert(key.to_string(), snooze_until(kind, m, now_ms));
        self.saved.until = until;
        match since_of {
            Some(at) => self.saved.since.insert(key.to_string(), at),
            None => self.saved.since.remove(key),
        };
        (m, undo)
    }

    pub fn undo(&mut self, u: &SnoozeUndo, now_ms: f64) {
        match u.prev.filter(|p| *p > now_ms) {
            Some(p) => {
                self.saved.until.insert(u.key.clone(), p);
                match u.prev_since {
                    Some(s) => self.saved.since.insert(u.key.clone(), s),
                    None => self.saved.since.remove(&u.key),
                };
            }
            None => {
                self.saved.until.remove(&u.key);
                self.saved.since.remove(&u.key);
            }
        }
    }

    pub fn clear(&mut self, key: &str) -> bool {
        if self.saved.until.remove(key).is_none() {
            return false;
        }
        self.saved.since.remove(key);
        true
    }

    pub fn forget(&mut self, alive: &dyn Fn(&str) -> bool, now_ms: f64) -> bool {
        let next = prune_snoozed(&self.saved.until, now_ms, Some(alive));
        if next.len() == self.saved.until.len() {
            return false;
        }
        self.saved.since.retain(|k, _| next.contains_key(k));
        self.saved.until = next;
        true
    }

    pub fn release_changed(&mut self, current: &dyn Fn(&str) -> SinceNow) -> bool {
        let changed = |k: &str| match (self.saved.since.get(k), current(k)) {
            (Some(_), SinceNow::Gone) => true,
            (Some(s), SinceNow::At(c)) => *s != c,
            _ => false,
        };
        let drop: Vec<String> = self.saved.until.keys().filter(|k| changed(k)).cloned().collect();
        for k in &drop {
            self.saved.until.remove(k);
            self.saved.since.remove(k);
        }
        !drop.is_empty()
    }

    pub fn reset(&mut self) {
        self.saved = SnoozeSaved::default();
    }
}
