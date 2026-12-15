use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use crate::derive::header::js_round;
use crate::derive::resources::format_number;
use crate::remote::{num_value, ser_num, ser_opt_num};

pub const SYS_WARN_AT: f64 = 70.0;
pub const SYS_HIGH_AT: f64 = 90.0;
pub const SYS_POLL_MS: u64 = 3000;
pub const SYS_GB: f64 = 1_073_741_824.0;
pub const SLOT_MAX: f64 = 6.0;
pub const SLOT_SHARE: f64 = 0.9;
const MB: f64 = 1_048_576.0;
const MB_PER_SLOT: f64 = 2048.0;

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SysSample {
    #[serde(serialize_with = "ser_opt_num")]
    pub cpu: Option<f64>,
    #[serde(serialize_with = "ser_opt_num")]
    pub ram: Option<f64>,
    #[serde(serialize_with = "ser_num")]
    pub total_bytes: f64,
    #[serde(serialize_with = "ser_num")]
    pub used_bytes: f64,
    #[serde(serialize_with = "ser_num")]
    pub threads: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum SysLevel {
    Ok,
    Warn,
    High,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct SysTips {
    pub cpu: String,
    pub ram: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SlotProject {
    pub name: String,
    #[serde(serialize_with = "ser_num")]
    pub n: f64,
}

fn num(v: Option<&Value>) -> Option<f64> {
    v.and_then(Value::as_f64).filter(|n| n.is_finite())
}

pub fn parse_sample(raw: &Value) -> Option<SysSample> {
    let o = raw.as_object()?;
    let (cpu, ram) = (num(o.get("cpu")), num(o.get("ram")));
    if cpu.is_none() && ram.is_none() {
        return None;
    }
    Some(SysSample {
        cpu,
        ram,
        total_bytes: num(o.get("totalBytes")).unwrap_or(0.0),
        used_bytes: num(o.get("usedBytes")).unwrap_or(0.0),
        threads: js_round(num(o.get("threads")).unwrap_or(1.0)).max(1.0),
    })
}

pub fn sys_pct(value: Option<f64>) -> Option<f64> {
    value.map(|v| js_round(v).clamp(0.0, 100.0))
}

pub fn sys_level(pct: Option<f64>) -> SysLevel {
    match pct {
        None => SysLevel::Ok,
        Some(p) if p >= SYS_HIGH_AT => SysLevel::High,
        Some(p) if p >= SYS_WARN_AT => SysLevel::Warn,
        Some(_) => SysLevel::Ok,
    }
}

pub fn sys_changed(prev: Option<&SysSample>, next: &SysSample) -> bool {
    let Some(prev) = prev else { return true };
    let moved = |a: Option<f64>, b: Option<f64>| match (a, b) {
        (Some(x), Some(y)) => (x - y).abs() >= 1.0,
        (x, y) => x != y,
    };
    moved(prev.cpu, next.cpu) || moved(prev.ram, next.ram)
}

pub fn gb_label(bytes: f64, locale: &str) -> String {
    format_number(bytes / SYS_GB, 1, locale)
}

pub fn sys_tips(sample: &SysSample, locale: &str, t: &dyn Fn(&str, &Value) -> String) -> SysTips {
    let cpu = sys_pct(sample.cpu);
    let ram = sys_pct(sample.ram);
    SysTips {
        cpu: cpu.map_or_else(String::new, |p| t("footerSys.cpuTip", &json!({ "pct": num_value(p), "threads": num_value(sample.threads) }))),
        ram: ram.map_or_else(String::new, |_| {
            t("footerSys.ramTip", &json!({ "used": gb_label(sample.used_bytes, locale), "total": gb_label(sample.total_bytes, locale) }))
        }),
    }
}

pub fn slot_cap(threads: f64, total_bytes: f64) -> f64 {
    let budget_threads = (threads * SLOT_SHARE).floor().max(1.0);
    let budget_mb = (total_bytes / MB * SLOT_SHARE).floor();
    1f64.max(SLOT_MAX.min((budget_threads / 2.0).floor()).min((budget_mb / MB_PER_SLOT).floor()))
}

pub fn slot_pct(used: f64, cap: f64) -> f64 {
    if cap > 0.0 {
        js_round(used / cap * 100.0)
    } else {
        0.0
    }
}

pub fn slot_level(used: f64, cap: f64) -> SysLevel {
    sys_level(Some(slot_pct(used, cap)))
}

pub fn group_slots(names: &[String]) -> Vec<SlotProject> {
    let mut counts: Vec<(String, f64)> = Vec::new();
    for n in names {
        match counts.iter_mut().find(|(k, _)| k == n) {
            Some((_, c)) => *c += 1.0,
            None => counts.push((n.clone(), 1.0)),
        }
    }
    counts.sort_by(|a, b| b.1.total_cmp(&a.1).then_with(|| crate::collate::locale_compare(&a.0, &b.0)));
    counts.into_iter().map(|(name, n)| SlotProject { name, n }).collect()
}

pub fn slot_tip(used: f64, cap: f64, projects: &[SlotProject]) -> String {
    let head = format!("{}/{}", crate::js::js_num(used), crate::js::js_num(cap));
    if projects.is_empty() {
        head
    } else {
        let lines: Vec<String> = projects.iter().map(|p| format!("{}: {}", p.name, crate::js::js_num(p.n))).collect();
        format!("{head}\n{}", lines.join("\n"))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PollOp {
    Refresh,
    Schedule(u64),
    Cancel,
}

#[derive(Debug, Default)]
pub struct SysPoll {
    enabled: bool,
    watchers: u32,
    visible: bool,
    timer: bool,
    busy: bool,
}

impl SysPoll {
    pub fn new(enabled: bool, visible: bool) -> SysPoll {
        SysPoll { enabled, visible, ..SysPoll::default() }
    }

    fn tick(&mut self) -> Vec<PollOp> {
        self.timer = false;
        if self.watchers == 0 || !self.visible {
            return Vec::new();
        }
        vec![PollOp::Refresh]
    }

    fn cancel(&mut self) -> Option<PollOp> {
        std::mem::take(&mut self.timer).then_some(PollOp::Cancel)
    }

    pub fn start(&mut self) -> Vec<PollOp> {
        if !self.enabled {
            return Vec::new();
        }
        self.watchers += 1;
        if self.watchers == 1 && !self.timer {
            return self.tick();
        }
        Vec::new()
    }

    pub fn stop(&mut self) -> (Vec<PollOp>, bool) {
        if self.watchers == 0 {
            return (Vec::new(), false);
        }
        self.watchers -= 1;
        if self.watchers == 0 {
            return (self.cancel().into_iter().collect(), true);
        }
        (Vec::new(), false)
    }

    pub fn begin_refresh(&mut self) -> bool {
        if self.busy || !self.enabled {
            return false;
        }
        self.busy = true;
        true
    }

    pub fn refresh_done(&mut self) -> Vec<PollOp> {
        self.busy = false;
        if self.watchers > 0 && self.visible && !self.timer {
            self.timer = true;
            return vec![PollOp::Schedule(SYS_POLL_MS)];
        }
        Vec::new()
    }

    pub fn timer_fired(&mut self) -> Vec<PollOp> {
        self.tick()
    }

    pub fn set_visible(&mut self, visible: bool) -> Vec<PollOp> {
        self.visible = visible;
        let mut ops: Vec<PollOp> = self.cancel().into_iter().collect();
        if self.watchers > 0 && self.visible {
            ops.extend(self.tick());
        }
        ops
    }
}
