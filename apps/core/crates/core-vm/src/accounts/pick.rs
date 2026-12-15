use std::collections::BTreeMap;

use serde::Deserialize;

use super::view::{AccountGroup, AccountInfo};

#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PickLimit {
    pub used_pct: f64,
    #[serde(default)]
    pub resets_at: Option<f64>,
    #[serde(default)]
    pub seven_day_pct: Option<f64>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PickContext {
    pub group: AccountGroup,
    pub limits: BTreeMap<String, PickLimit>,
    pub current_id: String,
    #[serde(default)]
    pub hits: Option<BTreeMap<String, Option<f64>>>,
    #[serde(default)]
    pub now: Option<f64>,
}

fn live(resets_at: Option<f64>, now: f64) -> bool {
    resets_at.is_none_or(|r| r > now)
}

pub fn out_of_quota(a: &AccountInfo, limits: &BTreeMap<String, PickLimit>, hits: Option<&BTreeMap<String, Option<f64>>>, now: f64) -> bool {
    if let Some(hit) = hits.and_then(|h| h.get(&a.id)) {
        if live(*hit, now) {
            return true;
        }
    }
    limits.get(&a.home_key).is_some_and(|l| l.used_pct.is_finite() && l.used_pct >= 100.0 && live(l.resets_at, now))
}

fn candidate_indices(ctx: &PickContext, now: f64) -> Vec<usize> {
    ctx.group
        .list
        .iter()
        .enumerate()
        .filter(|(_, a)| a.logged_in && a.id != ctx.current_id && !out_of_quota(a, &ctx.limits, ctx.hits.as_ref(), now))
        .map(|(i, _)| i)
        .collect()
}

pub fn pick_candidates(ctx: &PickContext, now: f64) -> Vec<&AccountInfo> {
    candidate_indices(ctx, now).into_iter().map(|i| &ctx.group.list[i]).collect()
}

fn used(ctx: &PickContext, a: &AccountInfo) -> Option<f64> {
    ctx.limits.get(&a.home_key).map(|l| l.used_pct).filter(|p| p.is_finite())
}

fn week(ctx: &PickContext, a: &AccountInfo) -> f64 {
    ctx.limits.get(&a.home_key).and_then(|l| l.seven_day_pct).unwrap_or(f64::INFINITY)
}

pub fn pick_account(ctx: &PickContext, now: f64) -> Option<&AccountInfo> {
    let idx = candidate_indices(ctx, now);
    if idx.is_empty() {
        return None;
    }
    let list = &ctx.group.list;
    let with_data: Vec<usize> = idx.iter().copied().filter(|i| used(ctx, &list[*i]).is_some()).collect();
    if let Some((&first, rest)) = with_data.split_first() {
        let best = rest.iter().fold(first, |best, &i| {
            let d = used(ctx, &list[i]).unwrap_or(0.0) - used(ctx, &list[best]).unwrap_or(0.0);
            if d < 0.0 || (d == 0.0 && week(ctx, &list[i]) < week(ctx, &list[best])) {
                i
            } else {
                best
            }
        });
        return Some(&list[best]);
    }
    let at = list.iter().position(|a| a.id == ctx.current_id).map_or(-1, |p| p as i64);
    for step in 1..=list.len() as i64 {
        let i = ((at + step).rem_euclid(list.len() as i64)) as usize;
        if idx.contains(&i) {
            return Some(&list[i]);
        }
    }
    idx.first().map(|i| &list[*i])
}
