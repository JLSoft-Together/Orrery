use super::dto::{PlanLimits, UsageBucket, UsageScan};
use super::orbit::ts;
use super::state::MonitorState;
use super::tree::{Provider, project_name, short_model};
use jiff::{SignedDuration, Timestamp, tz::TimeZone};
use std::collections::{BTreeMap, BTreeSet};

pub const CHART_DAYS: usize = 14;
pub const TOP_ROWS: usize = 8;
pub const PROJECT_ROWS: usize = 60;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Tokens {
    pub messages: u64,
    pub input: u64,
    pub output: u64,
    pub cache_write: u64,
    pub cache_read: u64,
}

impl Tokens {
    fn add(&mut self, b: &UsageBucket) {
        self.messages += b.messages;
        self.input += b.input;
        self.output += b.output;
        self.cache_write += b.cache_write_5m + b.cache_write_1h;
        self.cache_read += b.cache_read;
    }

    pub fn total(&self) -> u64 {
        self.input + self.output + self.cache_write + self.cache_read
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LimitRow {
    pub provider: Provider,
    pub window: &'static str,
    pub used_pct: u32,
    pub resets_in: Option<i64>,
    pub plan: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ProjectRow {
    pub name: String,
    pub tokens: Tokens,
    pub days: usize,
    pub last_day: String,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct UsageView {
    pub received: bool,
    pub scan: Option<UsageScan>,
    pub today: Tokens,
    pub week: Tokens,
    pub month: Tokens,
    pub days: Vec<(String, Tokens)>,
    pub models: Vec<(String, Tokens)>,
    pub projects: Vec<(String, Tokens)>,
    pub project_rows: Vec<ProjectRow>,
    pub limits: Vec<LimitRow>,
}

pub fn day_key(now: Timestamp, back: i64, tz: &TimeZone) -> String {
    now.checked_sub(SignedDuration::from_hours(24 * back)).unwrap_or(now).to_zoned(tz.clone()).strftime("%Y-%m-%d").to_string()
}

fn top(map: BTreeMap<String, Tokens>) -> Vec<(String, Tokens)> {
    let mut v: Vec<(String, Tokens)> = map.into_iter().collect();
    v.sort_by(|a, b| b.1.total().cmp(&a.1.total()).then_with(|| a.0.cmp(&b.0)));
    v.truncate(TOP_ROWS);
    v
}

fn limit_rows(p: Provider, l: Option<&PlanLimits>, now: Timestamp) -> Vec<LimitRow> {
    let Some(l) = l else { return Vec::new() };
    [("5h", l.five_hour.as_ref()), ("7d", l.seven_day.as_ref())]
        .into_iter()
        .filter_map(|(window, w)| {
            let w = w?;
            let resets_in = w.resets_at.as_deref().and_then(ts).map(|t| (t.as_second() - now.as_second()).max(0));
            Some(LimitRow { provider: p, window, used_pct: w.used_pct.clamp(0.0, 100.0).round() as u32, resets_in, plan: l.plan.clone() })
        })
        .collect()
}

pub fn derive(state: &MonitorState, now: Timestamp, tz: &TimeZone) -> UsageView {
    derive_for(state, now, tz, None)
}

pub fn derive_for(state: &MonitorState, now: Timestamp, tz: &TimeZone, only: Option<&str>) -> UsageView {
    let today = day_key(now, 0, tz);
    let week_from = day_key(now, 6, tz);
    let month_from = day_key(now, 29, tz);
    let chart_from = day_key(now, CHART_DAYS as i64 - 1, tz);
    let mut v = UsageView { received: state.usage.received, scan: state.usage.scan.clone(), ..Default::default() };
    let mut days: BTreeMap<String, Tokens> = (0..CHART_DAYS as i64).map(|b| (day_key(now, b, tz), Tokens::default())).collect();
    let (mut models, mut projects) = (BTreeMap::new(), BTreeMap::new());
    let mut rows: BTreeMap<String, (Tokens, BTreeSet<String>)> = BTreeMap::new();
    for b in state.usage.buckets.values() {
        let name = if b.project.is_empty() { "~".to_owned() } else { project_name(&b.project) };
        if b.day >= month_from {
            let e = rows.entry(name.clone()).or_default();
            e.0.add(b);
            e.1.insert(b.day.clone());
        }
        if only.is_some_and(|p| p != name) {
            continue;
        }
        if b.day == today {
            v.today.add(b);
        }
        if b.day >= week_from {
            v.week.add(b);
        }
        if b.day < month_from {
            continue;
        }
        v.month.add(b);
        if b.day >= chart_from
            && let Some(d) = days.get_mut(&b.day)
        {
            d.add(b);
        }
        models.entry(short_model(&b.model)).or_insert_with(Tokens::default).add(b);
        projects.entry(name).or_insert_with(Tokens::default).add(b);
    }
    v.project_rows = rows.into_iter().map(|(name, (tokens, days))| ProjectRow { name, tokens, days: days.len(), last_day: days.last().cloned().unwrap_or_default() }).collect();
    v.project_rows.sort_by(|a, b| b.tokens.total().cmp(&a.tokens.total()).then_with(|| a.name.cmp(&b.name)));
    v.project_rows.truncate(PROJECT_ROWS);
    v.days = days.into_iter().collect();
    v.models = top(models);
    v.projects = top(projects);
    v.limits = limit_rows(Provider::Claude, state.limits.as_ref(), now);
    v.limits.extend(limit_rows(Provider::Codex, state.codex_limits.as_ref(), now));
    v
}

pub fn compact(n: u64) -> String {
    match n {
        0..=999 => n.to_string(),
        1_000..=999_999 => format!("{:.1}K", n as f64 / 1e3),
        1_000_000..=999_999_999 => format!("{:.1}M", n as f64 / 1e6),
        _ => format!("{:.2}B", n as f64 / 1e9),
    }
}

pub fn duration_label(secs: i64) -> String {
    let s = secs.max(0);
    match s {
        0..=59 => format!("{s}s"),
        60..=3599 => format!("{}m", s / 60),
        3600..=86_399 => format!("{}h {}m", s / 3600, (s % 3600) / 60),
        _ => format!("{}d {}h", s / 86_400, (s % 86_400) / 3600),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::vm::dto::Event;
    use crate::vm::fixture::snapshot;

    #[test]
    fn derive_sums_real_buckets_only() {
        let now = Timestamp::now();
        let tz = TimeZone::system();
        let state = MonitorState::from_snapshot(snapshot(now));
        let v = derive(&state, now, &tz);
        assert!(v.received);
        assert_eq!(v.days.len(), CHART_DAYS);
        assert!(v.today.total() > 0 && v.week.total() >= v.today.total() && v.month.total() >= v.week.total());
        assert_eq!(v.models.len(), 3);
        assert_eq!(v.models[0].0, "opus");
        assert_eq!(v.projects[0].0, "orrery");
        assert_eq!(v.limits.len(), 3);
        assert_eq!((v.limits[0].window, v.limits[0].used_pct), ("5h", 42));
        assert!(v.limits[0].resets_in.is_some_and(|s| s > 7000));
        let empty = derive(&MonitorState::default(), now, &tz);
        assert!(!empty.received && empty.today.total() == 0 && empty.limits.is_empty());
        let mut s = MonitorState::default();
        s.apply(Event::UsageUpdated(Vec::new()));
        assert!(derive(&s, now, &tz).received);
    }

    #[test]
    fn project_filter_scopes_totals_but_keeps_every_project_row() {
        let now = Timestamp::now();
        let tz = TimeZone::system();
        let state = MonitorState::from_snapshot(snapshot(now));
        let all = derive(&state, now, &tz);
        assert!(all.project_rows.len() >= 2);
        assert!(all.project_rows.windows(2).all(|w| w[0].tokens.total() >= w[1].tokens.total()));
        let only = derive_for(&state, now, &tz, Some("orrery"));
        assert_eq!(only.project_rows, all.project_rows);
        assert_eq!(only.projects.len(), 1);
        assert!(only.month.total() < all.month.total() && only.month.total() > 0);
        let row = all.project_rows.iter().find(|r| r.name == "orrery").unwrap();
        assert_eq!(row.tokens, only.month);
        assert!(row.days >= 1 && !row.last_day.is_empty());
    }

    #[test]
    fn labels() {
        assert_eq!(compact(950), "950");
        assert_eq!(compact(12_340), "12.3K");
        assert_eq!(compact(4_100_000), "4.1M");
        assert_eq!(duration_label(7260), "2h 1m");
        assert_eq!(duration_label(90_000), "1d 1h");
    }
}
