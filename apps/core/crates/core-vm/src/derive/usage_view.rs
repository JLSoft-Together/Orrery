use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

use core_store::extra::{Dict, UsageBucket};

use crate::collate::locale_compare;
use crate::derive::local::shift_day;
use crate::derive::pricing::bucket_cost;
use crate::derive::usage::{
    drive_of, origin_ok, series_value, Aggregate, DayRow, GroupRow, PreviousWindow, ProjectRow, SeriesKey, SeriesValues, UsageQuery, UsageRange,
    UsageView, MODEL_SLOTS, SERIES, TOP_PROJECTS,
};

pub fn start_day(buckets: &[UsageBucket], range: UsageRange, today: &str) -> String {
    if let Some(days) = range.days() {
        return shift_day(today, -(days - 1));
    }
    let mut min = today;
    for b in buckets {
        if b.day.as_str() < min {
            min = &b.day;
        }
    }
    min.to_string()
}

pub fn select_day(current: Option<&str>, day: Option<&str>, start: &str, today: &str) -> Option<String> {
    let day = day?;
    if Some(day) == current || day < start || day > today {
        None
    } else {
        Some(day.to_string())
    }
}

struct Ctx<'a> {
    q: &'a UsageQuery,
    roots: &'a Dict<String>,
    start: String,
    visible: Vec<SeriesKey>,
}

impl Ctx<'_> {
    fn project_of<'b>(&'b self, dir: &'b str) -> &'b str {
        if self.q.group_repos {
            self.roots.get(dir).map_or(dir, String::as_str)
        } else {
            dir
        }
    }

    fn origin(&self, b: &UsageBucket) -> bool {
        origin_ok(&b.project, self.q.origin)
    }

    fn model_ok(&self, b: &UsageBucket) -> bool {
        self.q.model.as_deref().is_none_or(|m| b.model == m)
    }

    fn project_ok(&self, b: &UsageBucket) -> bool {
        self.q.project.as_deref().is_none_or(|p| self.project_of(&b.project) == p)
    }

    fn in_range(&self, day: &str) -> bool {
        day >= self.start.as_str() && day <= self.q.today.as_str()
    }

    fn value_of(&self, b: &UsageBucket) -> f64 {
        self.visible.iter().fold(0.0, |v, k| v + series_value(b, *k, self.q.metric))
    }

    fn group_by<'b>(&self, scoped: &[&'b UsageBucket], pick: impl Fn(&'b UsageBucket) -> String) -> Vec<GroupRow> {
        let mut order: Vec<String> = Vec::new();
        let mut map: HashMap<String, GroupRow> = HashMap::new();
        for b in scoped {
            let id = pick(b);
            let row = map.entry(id.clone()).or_insert_with(|| {
                order.push(id.clone());
                GroupRow { id, value: 0.0, agg: Aggregate::default() }
            });
            row.agg.add(b);
            row.value += self.value_of(b);
        }
        let mut rows: Vec<GroupRow> = order.into_iter().filter_map(|id| map.remove(&id)).collect();
        rows.sort_by(|a, b| b.value.partial_cmp(&a.value).unwrap_or(std::cmp::Ordering::Equal).then_with(|| locale_compare(&a.id, &b.id)));
        rows
    }

    fn previous(&self, all: &[UsageBucket]) -> Option<PreviousWindow> {
        let days = self.q.range.days()?;
        let to = shift_day(&self.start, -1);
        let from = shift_day(&self.start, -days);
        let mut totals = Aggregate::default();
        let mut value = 0.0;
        let mut any = false;
        for b in all {
            if b.day < from || b.day > to || !self.origin(b) || !self.project_ok(b) || !self.model_ok(b) {
                continue;
            }
            totals.add(b);
            value += self.value_of(b);
            any = true;
        }
        any.then_some(PreviousWindow { from, to, totals, value })
    }

    fn daily(&self, filtered: &[&UsageBucket]) -> Vec<DayRow> {
        let mut rows: Vec<DayRow> = Vec::new();
        let mut index: HashMap<String, usize> = HashMap::new();
        let mut d = self.start.clone();
        while d.as_str() <= self.q.today.as_str() {
            index.insert(d.clone(), rows.len());
            rows.push(DayRow { day: d.clone(), values: SeriesValues::default(), total: 0.0 });
            let next = shift_day(&d, 1);
            if next == d {
                break;
            }
            d = next;
        }
        for b in filtered {
            let Some(i) = index.get(&b.day) else { continue };
            for k in SERIES {
                rows[*i].values.add_value(k, series_value(b, k, self.q.metric));
            }
        }
        for row in &mut rows {
            row.total = self.visible.iter().fold(0.0, |s, k| s + row.values.get(*k));
        }
        rows
    }

    fn project_rows(&self, all: &[UsageBucket]) -> Vec<ProjectRow> {
        struct Acc {
            row: ProjectRow,
            models: HashSet<String>,
            days: HashSet<String>,
            folders: HashSet<String>,
        }
        let mut order: Vec<String> = Vec::new();
        let mut map: HashMap<String, Acc> = HashMap::new();
        for b in all {
            if !self.in_range(&b.day) || !self.model_ok(b) || !self.origin(b) {
                continue;
            }
            let id = self.project_of(&b.project).to_string();
            let acc = map.entry(id.clone()).or_insert_with(|| {
                order.push(id.clone());
                Acc {
                    row: ProjectRow {
                        drive: drive_of(&id),
                        id,
                        folders: 0,
                        tokens: 0,
                        value: 0.0,
                        models: 0,
                        active_days: 0,
                        last_day: b.day.clone(),
                        agg: Aggregate::default(),
                    },
                    models: HashSet::new(),
                    days: HashSet::new(),
                    folders: HashSet::new(),
                }
            });
            acc.folders.insert(b.project.clone());
            acc.row.agg.add(b);
            acc.row.value += self.value_of(b);
            acc.models.insert(b.model.clone());
            acc.days.insert(b.day.clone());
            if b.day > acc.row.last_day {
                acc.row.last_day = b.day.clone();
            }
        }
        order
            .into_iter()
            .filter_map(|id| map.remove(&id))
            .map(|acc| {
                let mut row = acc.row;
                row.folders = acc.folders.len();
                row.tokens = row.agg.input + row.agg.output + row.agg.cache_write + row.agg.cache_read;
                row.models = acc.models.len();
                row.active_days = acc.days.len();
                row
            })
            .collect()
    }
}

impl SeriesValues {
    fn add_value(&mut self, k: SeriesKey, v: f64) {
        match k {
            SeriesKey::Input => self.input += v,
            SeriesKey::Output => self.output += v,
            SeriesKey::CacheWrite => self.cache_write += v,
            SeriesKey::CacheRead => self.cache_read += v,
        }
    }
}

fn sorted_unique<'a>(it: impl Iterator<Item = &'a str>) -> Vec<String> {
    let set: BTreeSet<&str> = it.collect();
    let mut out: Vec<String> = set.into_iter().map(str::to_string).collect();
    out.sort_by(|a, b| a.encode_utf16().cmp(b.encode_utf16()));
    out
}

impl UsageView {
    pub fn compute(all: &[UsageBucket], roots: &Dict<String>, q: &UsageQuery) -> UsageView {
        let visible: Vec<SeriesKey> = SERIES.iter().copied().filter(|k| !q.hidden.contains(k)).collect();
        let ctx = Ctx { q, roots, start: start_day(all, q.range, &q.today), visible };
        let selected = q.selected_day.clone().filter(|d| ctx.in_range(d));
        let models = sorted_unique(all.iter().map(|b| b.model.as_str()));
        let projects = sorted_unique(all.iter().filter(|b| ctx.origin(b)).map(|b| ctx.project_of(&b.project)));
        let model_slot: BTreeMap<String, Option<usize>> = models.iter().enumerate().map(|(i, m)| (m.clone(), (i < MODEL_SLOTS).then_some(i + 1))).collect();
        let filtered: Vec<&UsageBucket> = all.iter().filter(|b| ctx.in_range(&b.day) && ctx.origin(b) && ctx.project_ok(b) && ctx.model_ok(b)).collect();
        let scoped: Vec<&UsageBucket> = match &selected {
            None => filtered.clone(),
            Some(d) => filtered.iter().copied().filter(|b| &b.day == d).collect(),
        };
        let mut totals = Aggregate::default();
        let mut series_totals = SeriesValues::default();
        for b in &scoped {
            totals.add(b);
            for k in SERIES {
                series_totals.add_value(k, series_value(b, k, q.metric));
            }
        }
        let hero_total = ctx.visible.iter().fold(0.0, |s, k| s + series_totals.get(*k));
        let daily = ctx.daily(&filtered);
        let daily_average = (daily.len() > 1).then(|| daily.iter().fold(0.0, |s, r| s + r.total) / daily.len() as f64);
        let by_model = ctx.group_by(&scoped, |b| b.model.clone());
        let by_project = ctx.group_by(&scoped, |b| ctx.project_of(&b.project).to_string());
        let top_projects = by_project.iter().take(TOP_PROJECTS).cloned().collect();
        let mut today_cost = 0.0;
        let mut today_tokens = 0;
        let mut today_unpriced = false;
        for b in all.iter().filter(|b| b.day == q.today) {
            match bucket_cost(b) {
                Some(c) => today_cost += c,
                None => today_unpriced = true,
            }
            today_tokens += b.input + b.output + b.cache_write5m + b.cache_write1h;
        }
        UsageView {
            models,
            projects,
            model_slot,
            start_day: ctx.start.clone(),
            selected_day: selected,
            filtered: filtered.iter().map(|b| b.key.clone()).collect(),
            visible_series: ctx.visible.clone(),
            totals,
            series_totals,
            hero_total,
            previous: ctx.previous(all),
            daily,
            daily_average,
            by_model,
            by_project,
            top_projects,
            project_rows: ctx.project_rows(all),
            today_cost,
            today_tokens,
            today_unpriced,
        }
    }
}
