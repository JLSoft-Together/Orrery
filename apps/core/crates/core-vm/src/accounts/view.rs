use std::collections::{BTreeMap, HashSet};

use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::expiry::{login_expiry, parse_expires_at, LoginExpiry};
use crate::remote::{field, ser_num, ser_opt_num};

pub const SYSTEM_ID: &str = "system";
pub const AUTO_PICK: &str = "auto";
pub const NEAR_LIMIT_PCT: f64 = 80.0;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AccountInfo {
    pub id: String,
    #[serde(default)]
    pub email: Option<String>,
    #[serde(default)]
    pub plan: Option<String>,
    pub logged_in: bool,
    pub home_key: String,
    #[serde(default, skip_serializing_if = "Option::is_none", serialize_with = "ser_opt_num")]
    pub login_expires_at: Option<f64>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AccountGroup {
    pub pick: String,
    pub list: Vec<AccountInfo>,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AccountLimit {
    #[serde(serialize_with = "ser_num")]
    pub used_pct: f64,
    #[serde(default, serialize_with = "ser_opt_num")]
    pub resets_at: Option<f64>,
}

pub type LimitsByHome = BTreeMap<String, AccountLimit>;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum ChipLabel {
    Auto { email: Option<String> },
    Account { email: Option<String> },
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct RowTags {
    pub system: bool,
    pub relogin: bool,
    pub panes: u32,
    pub limit: Option<AccountLimit>,
    pub expiry: Option<LoginExpiry>,
}

fn system_account() -> AccountInfo {
    AccountInfo { id: SYSTEM_ID.into(), email: None, plan: None, logged_in: true, home_key: SYSTEM_ID.into(), login_expires_at: None }
}

pub fn empty_group() -> AccountGroup {
    AccountGroup { pick: SYSTEM_ID.into(), list: vec![system_account()] }
}

fn non_empty(v: &Value, key: &str) -> Option<String> {
    field(v, key).and_then(Value::as_str).filter(|s| !s.is_empty()).map(String::from)
}

pub fn normalize_group(raw: &Value) -> AccountGroup {
    if !matches!(raw, Value::Object(_) | Value::Array(_)) {
        return empty_group();
    }
    let mut list: Vec<AccountInfo> = Vec::new();
    let mut seen: HashSet<String> = HashSet::new();
    if let Some(items) = field(raw, "list").and_then(Value::as_array) {
        for item in items {
            if !matches!(item, Value::Object(_) | Value::Array(_)) {
                continue;
            }
            let Some(id) = non_empty(item, "id") else { continue };
            if !seen.insert(id.clone()) {
                continue;
            }
            list.push(AccountInfo {
                email: non_empty(item, "email"),
                plan: non_empty(item, "plan"),
                logged_in: field(item, "loggedIn") != Some(&Value::Bool(false)),
                home_key: non_empty(item, "homeKey").unwrap_or_else(|| id.clone()),
                login_expires_at: field(item, "loginExpiresAt").and_then(parse_expires_at),
                id,
            });
        }
    }
    if !seen.contains(SYSTEM_ID) {
        list.insert(0, system_account());
    }
    AccountGroup { pick: non_empty(raw, "pick").unwrap_or_else(|| SYSTEM_ID.into()), list }
}

pub fn signed_in(g: &AccountGroup) -> Vec<&AccountInfo> {
    g.list.iter().filter(|a| a.logged_in).collect()
}

pub fn can_auto(g: &AccountGroup) -> bool {
    signed_in(g).len() >= 2
}

pub fn show_switcher(g: &AccountGroup) -> bool {
    g.list.len() >= 2
}

fn system_or_first(g: &AccountGroup) -> String {
    g.list.iter().find(|a| a.id == SYSTEM_ID).or_else(|| g.list.first()).map_or_else(|| SYSTEM_ID.to_string(), |a| a.id.clone())
}

pub fn selected_id(g: &AccountGroup) -> String {
    if g.pick == AUTO_PICK {
        return if can_auto(g) { AUTO_PICK.to_string() } else { system_or_first(g) };
    }
    if g.list.iter().any(|a| a.id == g.pick) {
        g.pick.clone()
    } else {
        system_or_first(g)
    }
}

pub fn account_of<'a>(g: &'a AccountGroup, id: &str) -> Option<&'a AccountInfo> {
    g.list.iter().find(|a| a.id == id)
}

fn finite_limit<'a>(limits: &'a LimitsByHome, a: &AccountInfo) -> Option<&'a AccountLimit> {
    limits.get(&a.home_key).filter(|l| l.used_pct.is_finite())
}

pub fn auto_target<'a>(g: &'a AccountGroup, limits: &LimitsByHome, now: f64) -> Option<&'a AccountInfo> {
    let mut best: Option<(&AccountInfo, f64)> = None;
    for a in signed_in(g) {
        let Some(l) = finite_limit(limits, a) else { continue };
        let out = l.used_pct >= 100.0 && l.resets_at.is_none_or(|r| r > now);
        if out {
            continue;
        }
        if best.is_none_or(|(_, pct)| l.used_pct < pct) {
            best = Some((a, l.used_pct));
        }
    }
    best.map(|(a, _)| a)
}

pub fn effective_account<'a>(g: &'a AccountGroup, limits: &LimitsByHome, now: f64) -> Option<&'a AccountInfo> {
    let id = selected_id(g);
    if id == AUTO_PICK {
        auto_target(g, limits, now)
    } else {
        account_of(g, &id)
    }
}

pub fn near_limit(g: &AccountGroup, limits: &LimitsByHome, now: f64) -> bool {
    let Some(l) = effective_account(g, limits, now).and_then(|a| finite_limit(limits, a)) else { return false };
    if l.resets_at.is_some_and(|r| r <= now) {
        return false;
    }
    l.used_pct >= NEAR_LIMIT_PCT
}

pub fn chip_label(g: &AccountGroup, limits: &LimitsByHome, now: f64) -> ChipLabel {
    let id = selected_id(g);
    if id == AUTO_PICK {
        ChipLabel::Auto { email: auto_target(g, limits, now).and_then(|a| a.email.clone()) }
    } else {
        ChipLabel::Account { email: account_of(g, &id).and_then(|a| a.email.clone()) }
    }
}

fn to_int32(x: f64) -> i32 {
    if !x.is_finite() {
        return 0;
    }
    (x.trunc().rem_euclid(4_294_967_296.0) as u64) as u32 as i32
}

pub fn row_tags(a: &AccountInfo, panes: f64, limits: &LimitsByHome, now: f64) -> RowTags {
    RowTags {
        system: a.id == SYSTEM_ID,
        relogin: !a.logged_in,
        panes: to_int32(panes).max(0) as u32,
        limit: if a.logged_in { limits.get(&a.home_key).copied() } else { None },
        expiry: if a.logged_in { login_expiry(a.login_expires_at, now) } else { None },
    }
}

pub fn limit_pct(l: &AccountLimit) -> u32 {
    l.used_pct.round().clamp(0.0, 100.0) as u32
}
