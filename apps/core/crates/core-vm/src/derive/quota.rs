use std::collections::BTreeMap;

use core_store::extra::{LimitWindow, PlanLimits};
use serde::{Deserialize, Serialize};

use super::header::{js_round, limit_level, limits_stale, LimitLevel};
use crate::accounts::view::{AccountInfo, AccountLimit, LimitsByHome};
use crate::entities::parse_ms;
use crate::remote::{ser_num, ser_opt_num};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum QuotaAgentId {
    Claude,
    Codex,
}

impl QuotaAgentId {
    pub fn as_str(self) -> &'static str {
        match self {
            QuotaAgentId::Claude => "claude",
            QuotaAgentId::Codex => "codex",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum QuotaKey {
    #[serde(rename = "5h")]
    FiveHour,
    #[serde(rename = "7d")]
    SevenDay,
}

impl QuotaKey {
    pub fn as_str(self) -> &'static str {
        match self {
            QuotaKey::FiveHour => "5h",
            QuotaKey::SevenDay => "7d",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct QuotaWindowView {
    pub key: QuotaKey,
    #[serde(serialize_with = "ser_num")]
    pub used: f64,
    pub tone: LimitLevel,
    #[serde(serialize_with = "ser_opt_num")]
    pub resets_at: Option<f64>,
    #[serde(serialize_with = "ser_opt_num")]
    pub full_at: Option<f64>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct QuotaAgent {
    pub id: QuotaAgentId,
    pub name: &'static str,
    pub stale: bool,
    pub windows: Vec<QuotaWindowView>,
}

pub type FullAtOf<'a> = &'a dyn Fn(QuotaAgentId, QuotaKey, Option<f64>) -> Option<f64>;

fn clamp_pct(v: f64) -> f64 {
    js_round(v).clamp(0.0, 100.0)
}

fn resets_ms(w: &LimitWindow) -> Option<f64> {
    let at = w.resets_at.as_deref().map_or(f64::NAN, parse_ms);
    at.is_finite().then_some(at)
}

fn windows_of(agent: QuotaAgentId, limits: &PlanLimits, full_at_of: Option<FullAtOf<'_>>) -> Vec<QuotaWindowView> {
    let mut out = Vec::new();
    for (key, w) in [(QuotaKey::FiveHour, limits.five_hour.as_ref()), (QuotaKey::SevenDay, limits.seven_day.as_ref())] {
        let Some(w) = w.filter(|w| w.used_pct.0.is_finite()) else { continue };
        let used = clamp_pct(w.used_pct.0);
        let resets_at = resets_ms(w);
        let full_at = if used < 100.0 { full_at_of.and_then(|f| f(agent, key, resets_at)) } else { None };
        let level = limit_level((100.0 - used) as i64);
        let tone = if full_at.is_some() && level == LimitLevel::Ok { LimitLevel::Warn } else { level };
        out.push(QuotaWindowView { key, used, tone, resets_at, full_at });
    }
    out
}

pub fn quota_agents(claude: Option<&PlanLimits>, codex: Option<&PlanLimits>, now_ms: f64, full_at_of: Option<FullAtOf<'_>>) -> Vec<QuotaAgent> {
    let mut list = Vec::new();
    for (id, name, limits) in [(QuotaAgentId::Claude, "Claude Code", claude), (QuotaAgentId::Codex, "Codex", codex)] {
        let Some(limits) = limits else { continue };
        let windows = windows_of(id, limits, full_at_of);
        if !windows.is_empty() {
            list.push(QuotaAgent { id, name, stale: limits_stale(Some(limits), now_ms as i64), windows });
        }
    }
    list
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RelativeUnits {
    pub d: String,
    pub h: String,
    pub min: String,
    #[serde(rename = "lessThanMin")]
    pub less_than_min: String,
}

pub fn reset_relative(resets_at: Option<f64>, now_ms: f64, units: &RelativeUnits) -> String {
    let Some(at) = resets_at.filter(|r| *r > now_ms) else { return String::new() };
    let mins = ((at - now_ms) / 60_000.0).ceil() as i64;
    if mins < 1 {
        return units.less_than_min.clone();
    }
    let (d, h, m) = (mins / 1440, (mins % 1440) / 60, mins % 60);
    let mut parts = Vec::new();
    if d > 0 {
        parts.push(format!("{d} {}", units.d));
    }
    if h > 0 {
        parts.push(format!("{h} {}", units.h));
    }
    if m > 0 && d == 0 {
        parts.push(format!("{m} {}", units.min));
    }
    parts.join(" ")
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AccountWindow {
    #[serde(serialize_with = "ser_num")]
    pub used: f64,
    #[serde(serialize_with = "ser_opt_num")]
    pub resets_at: Option<f64>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AccountQuotaRow {
    pub id: String,
    pub home_key: String,
    pub email: Option<String>,
    pub plan: Option<String>,
    pub five: Option<AccountWindow>,
    pub seven: Option<AccountWindow>,
    pub tone: LimitLevel,
    #[serde(serialize_with = "ser_opt_num")]
    pub exhausted_until: Option<f64>,
}

fn account_window(w: Option<&LimitWindow>) -> Option<AccountWindow> {
    let w = w.filter(|w| w.used_pct.0.is_finite())?;
    Some(AccountWindow { used: clamp_pct(w.used_pct.0), resets_at: resets_ms(w) })
}

pub fn to_limits_by_home(by_home: Option<&BTreeMap<String, PlanLimits>>) -> LimitsByHome {
    let mut out = LimitsByHome::new();
    for (home, l) in by_home.into_iter().flatten() {
        let wins: Vec<AccountWindow> = [account_window(l.five_hour.as_ref()), account_window(l.seven_day.as_ref())].into_iter().flatten().collect();
        let Some(first) = wins.first() else { continue };
        let worst = wins.iter().skip(1).fold(first, |a, b| if b.used > a.used { b } else { a });
        out.insert(home.clone(), AccountLimit { used_pct: worst.used, resets_at: worst.resets_at });
    }
    out
}

pub fn account_quota_rows(by_home: Option<&BTreeMap<String, PlanLimits>>, accounts: &[AccountInfo], now_ms: f64) -> Vec<AccountQuotaRow> {
    let mut rows = Vec::new();
    for a in accounts.iter().filter(|a| a.logged_in) {
        let l = by_home.and_then(|m| m.get(&a.home_key));
        let five = account_window(l.and_then(|l| l.five_hour.as_ref()));
        let seven = account_window(l.and_then(|l| l.seven_day.as_ref()));
        let used = five.map_or(-1.0, |w| w.used).max(seven.map_or(-1.0, |w| w.used));
        let full = [five, seven].into_iter().flatten().find(|w| w.used >= 100.0 && w.resets_at.is_some_and(|r| r > now_ms));
        rows.push(AccountQuotaRow {
            id: a.id.clone(),
            home_key: a.home_key.clone(),
            email: a.email.clone(),
            plan: a.plan.clone(),
            five,
            seven,
            tone: if used < 0.0 { LimitLevel::Ok } else { limit_level((100.0 - used) as i64) },
            exhausted_until: full.and_then(|w| w.resets_at),
        });
    }
    rows
}

pub fn has_quota_data(r: &AccountQuotaRow) -> bool {
    r.five.is_some() || r.seven.is_some()
}

pub fn show_account_rows(rows: &[AccountQuotaRow]) -> bool {
    rows.iter().filter(|r| has_quota_data(r)).count() >= 2
}
