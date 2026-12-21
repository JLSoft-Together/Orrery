use std::collections::{BTreeMap, BTreeSet};

use core_store::extra::UsageBucket;
use serde::{Deserialize, Serialize};

use crate::derive::pricing::{bucket_cost, estimate_cost, Tokens};

pub const MODEL_SLOTS: usize = 8;
pub const TOP_PROJECTS: usize = 6;
pub const USAGE_KEY: &str = "ccm.usage";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub enum UsageRange {
    #[serde(rename = "today")]
    Today,
    #[default]
    #[serde(rename = "7d")]
    Week,
    #[serde(rename = "30d")]
    Month,
    #[serde(rename = "all")]
    All,
}

impl UsageRange {
    pub fn days(self) -> Option<i64> {
        match self {
            UsageRange::Today => Some(1),
            UsageRange::Week => Some(7),
            UsageRange::Month => Some(30),
            UsageRange::All => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum UsageMetric {
    #[default]
    Tokens,
    Cost,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum SeriesKey {
    Input,
    Output,
    CacheWrite,
    CacheRead,
}

pub const SERIES: [SeriesKey; 4] = [SeriesKey::Input, SeriesKey::Output, SeriesKey::CacheWrite, SeriesKey::CacheRead];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum OriginFilter {
    #[default]
    All,
    Mine,
    Machine,
}

#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Aggregate {
    pub messages: u64,
    pub input: u64,
    pub output: u64,
    pub cache_write: u64,
    pub cache_read: u64,
    pub cost: f64,
    pub unpriced: u64,
}

impl Aggregate {
    pub fn add(&mut self, b: &UsageBucket) {
        self.messages += b.messages;
        self.input += b.input;
        self.output += b.output;
        self.cache_write += b.cache_write5m + b.cache_write1h;
        self.cache_read += b.cache_read;
        match bucket_cost(b) {
            None => self.unpriced += b.messages,
            Some(c) => self.cost += c,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GroupRow {
    pub id: String,
    pub value: f64,
    #[serde(flatten)]
    pub agg: Aggregate,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProjectRow {
    pub id: String,
    pub folders: usize,
    pub drive: String,
    pub tokens: u64,
    pub value: f64,
    pub models: usize,
    pub active_days: usize,
    pub last_day: String,
    #[serde(flatten)]
    pub agg: Aggregate,
}

#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SeriesValues {
    pub input: f64,
    pub output: f64,
    pub cache_write: f64,
    pub cache_read: f64,
}

impl SeriesValues {
    pub fn get(&self, k: SeriesKey) -> f64 {
        match k {
            SeriesKey::Input => self.input,
            SeriesKey::Output => self.output,
            SeriesKey::CacheWrite => self.cache_write,
            SeriesKey::CacheRead => self.cache_read,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DayRow {
    pub day: String,
    pub values: SeriesValues,
    pub total: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PreviousWindow {
    pub from: String,
    pub to: String,
    pub totals: Aggregate,
    pub value: f64,
}

pub fn drive_of(path: &str) -> String {
    let b = path.as_bytes();
    if b.len() >= 2 && b[0].is_ascii_alphabetic() && b[1] == b':' {
        return format!("{}:", (b[0] as char).to_ascii_uppercase());
    }
    if path.starts_with("\\\\") {
        "\\\\".to_string()
    } else {
        "/".to_string()
    }
}

pub fn cache_hit_rate(input: f64, cache_write: f64, cache_read: f64) -> Option<f64> {
    let denom = cache_read + input + cache_write;
    (denom > 0.0).then(|| cache_read / denom)
}

pub fn change(current: f64, previous: f64) -> Option<f64> {
    (previous > 0.0).then(|| (current - previous) / previous)
}

pub fn series_tokens(b: &UsageBucket, key: SeriesKey) -> u64 {
    match key {
        SeriesKey::Input => b.input,
        SeriesKey::Output => b.output,
        SeriesKey::CacheWrite => b.cache_write5m + b.cache_write1h,
        SeriesKey::CacheRead => b.cache_read,
    }
}

pub fn series_value(b: &UsageBucket, key: SeriesKey, metric: UsageMetric) -> f64 {
    if metric == UsageMetric::Tokens {
        return series_tokens(b, key) as f64;
    }
    let mut t = Tokens::default();
    match key {
        SeriesKey::Input => t.input = b.input as f64,
        SeriesKey::Output => t.output = b.output as f64,
        SeriesKey::CacheWrite => {
            t.cache_write5m = b.cache_write5m as f64;
            t.cache_write1h = b.cache_write1h as f64;
        }
        SeriesKey::CacheRead => t.cache_read = b.cache_read as f64,
    }
    estimate_cost(&t, &b.model, b.fast == Some(true)).unwrap_or(0.0)
}

const TEMP_ROOTS: [&str; 5] = ["/tmp", "/private/tmp", "/var/tmp", "/var/folders", "/private/var/folders"];

pub fn is_machine_cwd(cwd: &str) -> bool {
    if cwd.is_empty() {
        return false;
    }
    let p = cwd.replace('\\', "/").to_lowercase();
    let p = p.trim_end_matches('/');
    if TEMP_ROOTS.iter().any(|r| p == *r || p.strip_prefix(r).is_some_and(|rest| rest.starts_with('/'))) {
        return true;
    }
    p.contains("/appdata/local/temp") || p.contains("/ccm-e2e")
}

pub fn origin_ok(project: &str, filter: OriginFilter) -> bool {
    match filter {
        OriginFilter::All => true,
        OriginFilter::Machine => is_machine_cwd(project),
        OriginFilter::Mine => !is_machine_cwd(project),
    }
}

pub fn toggle_series(hidden: &[SeriesKey], key: SeriesKey) -> Vec<SeriesKey> {
    let mut set: BTreeSet<SeriesKey> = hidden.iter().copied().collect();
    if set.contains(&key) {
        set.remove(&key);
    } else if SERIES.len() - set.len() > 1 {
        set.insert(key);
    }
    SERIES.iter().copied().filter(|k| set.contains(k)).collect()
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UsageQuery {
    pub range: UsageRange,
    pub metric: UsageMetric,
    pub hidden: Vec<SeriesKey>,
    pub project: Option<String>,
    pub model: Option<String>,
    pub today: String,
    pub selected_day: Option<String>,
    pub group_repos: bool,
    pub origin: OriginFilter,
}

impl Default for UsageQuery {
    fn default() -> Self {
        UsageQuery {
            range: UsageRange::Week,
            metric: UsageMetric::Tokens,
            hidden: vec![SeriesKey::CacheRead],
            project: None,
            model: None,
            today: String::new(),
            selected_day: None,
            group_repos: true,
            origin: OriginFilter::All,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UsageView {
    pub models: Vec<String>,
    pub projects: Vec<String>,
    pub model_slot: BTreeMap<String, Option<usize>>,
    pub start_day: String,
    pub selected_day: Option<String>,
    pub filtered: Vec<String>,
    pub visible_series: Vec<SeriesKey>,
    pub totals: Aggregate,
    pub series_totals: SeriesValues,
    pub hero_total: f64,
    pub previous: Option<PreviousWindow>,
    pub daily: Vec<DayRow>,
    pub daily_average: Option<f64>,
    pub by_model: Vec<GroupRow>,
    pub by_project: Vec<GroupRow>,
    pub top_projects: Vec<GroupRow>,
    pub project_rows: Vec<ProjectRow>,
    pub today_cost: f64,
    pub today_tokens: u64,
    pub today_unpriced: bool,
}

pub use super::usage_view::{select_day, start_day};
