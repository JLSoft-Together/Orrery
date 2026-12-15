use super::tree::{project_name, short_model};
use super::usage::{CHART_DAYS, TOP_ROWS, Tokens, UsageView, day_key};
use jiff::{Timestamp, tz::TimeZone};
use serde::Deserialize;
use serde_json::Value;
use std::collections::BTreeMap;

#[derive(Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
struct Agg {
    messages: u64,
    input: u64,
    output: u64,
    cache_write: u64,
    cache_read: u64,
}

impl Agg {
    fn tokens(&self) -> Tokens {
        Tokens { messages: self.messages, input: self.input, output: self.output, cache_write: self.cache_write, cache_read: self.cache_read }
    }
}

#[derive(Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
struct Values {
    input: f64,
    output: f64,
    cache_write: f64,
    cache_read: f64,
}

#[derive(Default, Deserialize)]
#[serde(default)]
struct Day {
    day: String,
    values: Values,
}

#[derive(Default, Deserialize)]
#[serde(default)]
struct Group {
    id: String,
    #[serde(flatten)]
    agg: Agg,
}

#[derive(Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
struct HostUsage {
    totals: Option<Agg>,
    daily: Vec<Day>,
    by_model: Vec<Group>,
    by_project: Vec<Group>,
}

fn add(t: &mut Tokens, o: &Tokens) {
    t.messages += o.messages;
    t.input += o.input;
    t.output += o.output;
    t.cache_write += o.cache_write;
    t.cache_read += o.cache_read;
}

fn day_tokens(d: &Day) -> Tokens {
    let v = &d.values;
    Tokens { messages: 0, input: v.input as u64, output: v.output as u64, cache_write: v.cache_write as u64, cache_read: v.cache_read as u64 }
}

fn top(groups: &[Group], name: impl Fn(&str) -> String) -> Vec<(String, Tokens)> {
    let mut map: BTreeMap<String, Tokens> = BTreeMap::new();
    for g in groups {
        add(map.entry(name(&g.id)).or_default(), &g.agg.tokens());
    }
    let mut v: Vec<(String, Tokens)> = map.into_iter().collect();
    v.sort_by(|a, b| b.1.total().cmp(&a.1.total()).then_with(|| a.0.cmp(&b.0)));
    v.truncate(TOP_ROWS);
    v
}

pub fn merge(local: UsageView, host: &Value, now: Timestamp, tz: &TimeZone) -> UsageView {
    let Ok(h) = serde_json::from_value::<HostUsage>(host.clone()) else { return local };
    let mut v = local;
    let (today, week_from) = (day_key(now, 0, tz), day_key(now, 6, tz));
    let (mut t, mut w) = (Tokens { messages: v.today.messages, ..Tokens::default() }, Tokens { messages: v.week.messages, ..Tokens::default() });
    let by_day: BTreeMap<&str, Tokens> = h.daily.iter().map(|d| (d.day.as_str(), day_tokens(d))).collect();
    for (day, tok) in &by_day {
        if *day == today {
            add(&mut t, tok);
        }
        if *day >= week_from.as_str() && *day <= today.as_str() {
            add(&mut w, tok);
        }
    }
    v.today = t;
    v.week = w;
    if let Some(totals) = &h.totals {
        v.month = totals.tokens();
    }
    v.days = (0..CHART_DAYS as i64).rev().map(|b| day_key(now, b, tz)).map(|k| (k.clone(), by_day.get(k.as_str()).copied().unwrap_or_default())).collect();
    if !h.by_model.is_empty() {
        v.models = top(&h.by_model, short_model);
    }
    if !h.by_project.is_empty() {
        v.projects = top(&h.by_project, |p| if p.is_empty() { "~".to_owned() } else { project_name(p) });
    }
    v.received = true;
    v
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn host(today: &str) -> Value {
        json!({
            "totals": {"messages": 9, "input": 100, "output": 50, "cacheWrite": 10, "cacheRead": 40, "cost": 1.5, "unpriced": 0},
            "daily": [
                {"day": today, "values": {"input": 10, "output": 5, "cacheWrite": 1, "cacheRead": 4}, "total": 20},
                {"day": "2000-01-01", "values": {"input": 999, "output": 0, "cacheWrite": 0, "cacheRead": 0}, "total": 999}
            ],
            "byModel": [{"id": "claude-opus-4-7", "value": 1, "messages": 1, "input": 5, "output": 5, "cacheWrite": 0, "cacheRead": 0}, {"id": "opus", "value": 1, "messages": 1, "input": 1, "output": 0, "cacheWrite": 0, "cacheRead": 0}],
            "byProject": [{"id": "/w/orrery", "value": 1, "messages": 1, "input": 3, "output": 0, "cacheWrite": 0, "cacheRead": 0}, {"id": "", "value": 1, "input": 1}],
            "todayTokens": 20
        })
    }

    #[test]
    fn host_numbers_replace_token_sums_and_local_messages_stay() {
        let now = Timestamp::now();
        let tz = TimeZone::system();
        let today = day_key(now, 0, &tz);
        let mut local = UsageView { received: false, ..Default::default() };
        local.today.messages = 7;
        let v = merge(local, &host(&today), now, &tz);
        assert!(v.received);
        assert_eq!((v.today.messages, v.today.total()), (7, 20));
        assert_eq!(v.week.total(), 20);
        assert_eq!((v.month.messages, v.month.total()), (9, 200));
        assert_eq!(v.days.len(), CHART_DAYS);
        assert_eq!(v.days.last().map(|d| d.1.total()), Some(20));
        assert_eq!(v.days.iter().map(|d| d.1.total()).sum::<u64>(), 20);
        assert_eq!(v.models.len(), 1);
        assert_eq!((v.models[0].0.as_str(), v.models[0].1.total()), ("opus", 11));
        let names: Vec<&str> = v.projects.iter().map(|p| p.0.as_str()).collect();
        assert_eq!(names, ["orrery", "~"]);
    }

    #[test]
    fn malformed_host_usage_keeps_the_local_view() {
        let local = UsageView { received: true, ..Default::default() };
        let out = merge(local.clone(), &json!("nope"), Timestamp::now(), &TimeZone::system());
        assert_eq!(out, local);
        let empty = merge(UsageView::default(), &json!({}), Timestamp::now(), &TimeZone::system());
        assert!(empty.received && empty.month.total() == 0 && empty.models.is_empty());
    }
}
