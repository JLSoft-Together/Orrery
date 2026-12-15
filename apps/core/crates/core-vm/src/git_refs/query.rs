use serde::{Deserialize, Serialize};

use crate::derive::local::{days_from_civil, Zone};
use crate::js::js_trim;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum DatePreset {
    #[default]
    #[serde(rename = "any")]
    Any,
    #[serde(rename = "24h")]
    Day,
    #[serde(rename = "7d")]
    Week,
    #[serde(rename = "30d")]
    Month,
    #[serde(rename = "custom")]
    Custom,
}

pub const DATE_PRESETS: [DatePreset; 5] = [DatePreset::Any, DatePreset::Day, DatePreset::Week, DatePreset::Month, DatePreset::Custom];

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LogFilters {
    #[serde(default)]
    pub text: String,
    #[serde(default)]
    pub regex: bool,
    #[serde(default)]
    pub match_case: bool,
    #[serde(default)]
    pub branch: Option<String>,
    #[serde(default)]
    pub not_ref: Option<String>,
    #[serde(default)]
    pub author: Option<String>,
    #[serde(default)]
    pub date: DatePreset,
    #[serde(default)]
    pub from: String,
    #[serde(default)]
    pub to: String,
    #[serde(default)]
    pub paths: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LogQuery {
    pub branch: Option<String>,
    pub not_ref: Option<String>,
    pub author: Option<String>,
    pub since: Option<i64>,
    pub until: Option<i64>,
    pub text: Option<String>,
    pub regex: bool,
    pub match_case: bool,
    pub paths: Vec<String>,
    pub skip: i64,
}

pub fn empty_filters() -> LogFilters {
    LogFilters::default()
}

const DAY: i64 = 86_400;

fn some_str(s: &Option<String>) -> bool {
    s.as_deref().is_some_and(|x| !x.is_empty())
}

fn start_of_day(s: &str, plus_days: i64, zone: &dyn Zone) -> Option<i64> {
    let b = s.as_bytes();
    if b.len() != 10 || b[4] != b'-' || b[7] != b'-' || !s.char_indices().all(|(i, c)| i == 4 || i == 7 || c.is_ascii_digit()) {
        return None;
    }
    let y: i64 = s[0..4].parse().ok()?;
    let m: i64 = s[5..7].parse().ok()?;
    let d: i64 = s[8..10].parse().ok()?;
    let months = y * 12 + (m - 1);
    let (yy, mm) = (months.div_euclid(12), months.rem_euclid(12) + 1);
    let day = days_from_civil(yy, mm, 1) + d - 1 + plus_days;
    let local_ms = day * 86_400_000;
    let guess = local_ms - i64::from(zone.offset_min(local_ms)) * 60_000;
    let utc = local_ms - i64::from(zone.offset_min(guess)) * 60_000;
    Some(utc.div_euclid(1000))
}

pub fn to_query(f: &LogFilters, now_ms: i64, skip: i64, zone: &dyn Zone) -> LogQuery {
    let (since, until) = match f.date {
        DatePreset::Custom => {
            let since = start_of_day(&f.from, 0, zone);
            let until = start_of_day(&f.to, 1, zone).map(|n| n - 1);
            (since, until)
        }
        DatePreset::Any => (None, None),
        DatePreset::Day => (Some(now_ms.div_euclid(1000) - DAY), None),
        DatePreset::Week => (Some(now_ms.div_euclid(1000) - 7 * DAY), None),
        DatePreset::Month => (Some(now_ms.div_euclid(1000) - 30 * DAY), None),
    };
    let text = js_trim(&f.text);
    LogQuery {
        branch: f.branch.clone(),
        not_ref: if some_str(&f.branch) { f.not_ref.clone() } else { None },
        author: f.author.clone(),
        since,
        until,
        text: if text.is_empty() { None } else { Some(text.to_string()) },
        regex: f.regex,
        match_case: f.match_case,
        paths: f.paths.clone(),
        skip,
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum GraphMode {
    Graph,
    Flat,
}

pub fn graph_mode(f: &LogFilters) -> GraphMode {
    if some_str(&f.author) || some_str(&f.not_ref) || !js_trim(&f.text).is_empty() || !f.paths.is_empty() || f.date != DatePreset::Any {
        GraphMode::Flat
    } else {
        GraphMode::Graph
    }
}

pub fn has_filters(f: &LogFilters) -> bool {
    some_str(&f.branch) || some_str(&f.not_ref) || some_str(&f.author) || !js_trim(&f.text).is_empty() || !f.paths.is_empty() || f.date != DatePreset::Any
}
