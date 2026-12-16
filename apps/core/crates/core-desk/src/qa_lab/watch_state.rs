use super::crash_sig::{top_lines, Crash};
use serde_json::{json, Value};

pub const SIGS_MAX: usize = 100;
pub const LINES_MAX: usize = 40;
pub const DEVICES_MAX: usize = 8;
pub const PUSH_GAP_MS: i64 = 60_000;
pub const PUSH_KEY_MS: i64 = 30 * 60_000;
pub const PUSH_LINE_MAX: usize = 60;
pub const VERSION: i64 = 1;

#[derive(Clone, Debug, PartialEq)]
pub struct Sig {
    pub key: String,
    pub kind: String,
    pub exception: String,
    pub package: Option<String>,
    pub top: Vec<String>,
    pub lines: Vec<String>,
    pub count: u64,
    pub devices: Vec<String>,
    pub first: i64,
    pub last: i64,
}

#[derive(Default, Debug, PartialEq)]
pub struct Store {
    pub list: Vec<Sig>,
}

fn clip(s: &str, max: usize) -> String {
    let t: String = s.chars().take(max).collect();
    if s.chars().count() > max {
        format!("{t}...")
    } else {
        t
    }
}

impl Store {
    pub fn note(&mut self, c: &Crash, device: &str, mask: &dyn Fn(&str) -> String) -> bool {
        let device = clip(device, 64);
        if let Some(s) = self.list.iter_mut().find(|s| s.key == c.key) {
            s.count += 1;
            s.last = c.at;
            s.lines = c.lines.iter().take(LINES_MAX).map(|l| mask(l)).collect();
            if !s.devices.contains(&device) {
                s.devices.push(device);
                if s.devices.len() > DEVICES_MAX {
                    s.devices.remove(0);
                }
            }
            return false;
        }
        self.list.push(Sig {
            key: c.key.clone(),
            kind: c.kind.to_string(),
            exception: mask(&c.exception),
            package: c.package.clone(),
            top: top_lines(c, 3).iter().map(|l| mask(l)).collect(),
            lines: c.lines.iter().take(LINES_MAX).map(|l| mask(l)).collect(),
            count: 1,
            devices: vec![device],
            first: c.at,
            last: c.at,
        });
        if self.list.len() > SIGS_MAX {
            self.list.sort_by_key(|a| std::cmp::Reverse(a.last));
            self.list.truncate(SIGS_MAX);
        }
        true
    }

    pub fn get(&self, key: &str) -> Option<&Sig> {
        self.list.iter().find(|s| s.key == key)
    }

    pub fn remove(&mut self, key: Option<&str>) {
        match key {
            Some(k) => self.list.retain(|s| s.key != k),
            None => self.list.clear(),
        }
    }

    pub fn to_value(&self) -> Value {
        let list: Vec<Value> = self.list.iter().map(sig_value).collect();
        json!({"v": VERSION, "sigs": list})
    }

    pub fn from_value(v: &Value) -> Store {
        if v["v"].as_i64() != Some(VERSION) {
            return Store::default();
        }
        let strs = |x: &Value, max: usize| -> Vec<String> { x.as_array().map(|a| a.iter().filter_map(Value::as_str).take(max).map(str::to_string).collect()).unwrap_or_default() };
        let list = v["sigs"]
            .as_array()
            .map(|a| {
                a.iter()
                    .filter_map(|s| {
                        Some(Sig {
                            key: s["key"].as_str().filter(|k| !k.is_empty() && k.len() <= 4000)?.to_string(),
                            kind: s["kind"].as_str()?.to_string(),
                            exception: s["exception"].as_str()?.to_string(),
                            package: s["package"].as_str().map(str::to_string),
                            top: strs(&s["top"], 3),
                            lines: strs(&s["lines"], LINES_MAX),
                            count: s["count"].as_u64().filter(|n| *n > 0)?,
                            devices: strs(&s["devices"], DEVICES_MAX),
                            first: s["first"].as_i64()?,
                            last: s["last"].as_i64()?,
                        })
                    })
                    .take(SIGS_MAX)
                    .collect()
            })
            .unwrap_or_default();
        Store { list }
    }
}

pub fn sig_value(s: &Sig) -> Value {
    json!({"key": s.key, "kind": s.kind, "exception": s.exception, "package": s.package, "top": s.top, "lines": s.lines, "count": s.count, "devices": s.devices, "first": s.first, "last": s.last})
}

#[derive(Default, Debug)]
pub struct PushGate {
    last_any: Option<i64>,
    sent: Vec<(String, i64)>,
    pending: Vec<String>,
}

impl PushGate {
    pub fn offer(&mut self, key: &str, now: i64) {
        self.sent.retain(|(_, t)| now - t < PUSH_KEY_MS);
        if self.sent.iter().any(|(k, _)| k == key) || self.pending.iter().any(|k| k == key) {
            return;
        }
        self.pending.push(key.to_string());
    }

    pub fn take(&mut self, now: i64) -> Option<Vec<String>> {
        if self.pending.is_empty() || self.last_any.is_some_and(|t| now - t < PUSH_GAP_MS) {
            return None;
        }
        self.last_any = Some(now);
        let keys = std::mem::take(&mut self.pending);
        self.sent.extend(keys.iter().map(|k| (k.clone(), now)));
        Some(keys)
    }

    pub fn pending(&self) -> usize {
        self.pending.len()
    }
}

pub fn push_text(sigs: &[&Sig], vi: bool) -> Option<(String, String)> {
    let first = sigs.first()?;
    let app = first.package.clone().unwrap_or_else(|| "App".into());
    let devices = first.devices.join(", ");
    let lines: Vec<String> = first.top.iter().take(3).map(|l| clip(l, PUSH_LINE_MAX)).collect();
    let head = match (sigs.len(), vi) {
        (1, true) => format!("Crash {} lần trên {}", first.count, devices),
        (1, false) => format!("Crashed {} times on {}", first.count, devices),
        (n, true) => format!("{n} lỗi crash mới, lỗi đầu {} lần trên {}", first.count, devices),
        (n, false) => format!("{n} new crashes, first {} times on {}", first.count, devices),
    };
    let name = if vi { format!("{app} crash") } else { format!("{app} crashed") };
    Some((name, format!("{head}: {}", lines.join(" | "))))
}

pub fn remote_alert(sigs: &[&Sig]) -> Option<Value> {
    let first = sigs.first()?;
    let lines: Vec<String> = first.top.iter().take(2).map(|l| clip(l, PUSH_LINE_MAX)).collect();
    Some(json!({"app": first.package.clone().unwrap_or_default(), "count": first.count, "devices": first.devices, "lines": lines, "more": sigs.len() - 1}))
}
