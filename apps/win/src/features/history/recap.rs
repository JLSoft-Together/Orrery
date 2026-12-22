use crate::ui::i18n::{t, t_args};
use crate::ui::icons::Icon;
use crate::ui::kit::{ButtonKind, SheetAct, SheetModel, SheetRow, Step};
use crate::vm::dto::UsageBucket as DtoBucket;
use crate::vm::tree::project_name;
use crate::vm::usage::compact;
use core_vm::derive::local::{FixedZone, day_key, shift_day};
use core_vm::derive::recap::{PeriodTotals, Recap, RecapInput, UsageBucket, build_recap, period_days, period_totals, recap_csv};
use gpui::{App, SharedString};
use serde_json::Value;
use std::collections::HashMap;

pub fn convert(b: &DtoBucket) -> UsageBucket {
    UsageBucket {
        key: b.key.clone(),
        day: b.day.clone(),
        model: b.model.clone(),
        project: b.project.clone(),
        messages: b.messages,
        input: b.input,
        output: b.output,
        cache_write5m: b.cache_write_5m,
        cache_write1h: b.cache_write_1h,
        cache_read: b.cache_read,
        fast: None,
    }
}

pub fn change_pct(now: u64, before: u64) -> Option<i64> {
    (before > 0).then(|| ((now as f64 - before as f64) * 100.0 / before as f64).round() as i64)
}

pub struct RecapSheet {
    buckets: Vec<UsageBucket>,
    names: HashMap<String, String>,
    now_ms: i64,
    offset_min: i32,
    pub today: String,
    pub day: String,
    pub span: usize,
    pub recap: Option<Recap>,
    pub previous: Option<PeriodTotals>,
    history: Vec<Value>,
}

impl RecapSheet {
    pub fn new(buckets: &[DtoBucket], now_ms: i64, offset_min: i32) -> RecapSheet {
        let today = day_key(now_ms, &FixedZone(offset_min));
        let names = buckets.iter().map(|b| (b.project.clone(), if b.project.is_empty() { "~".to_owned() } else { project_name(&b.project) })).collect();
        let mut s = RecapSheet { buckets: buckets.iter().map(convert).collect(), names, now_ms, offset_min, day: today.clone(), today, span: 1, recap: None, previous: None, history: Vec::new() };
        s.compute();
        s
    }

    pub fn with_history(mut self, records: Vec<Value>) -> RecapSheet {
        self.history = records;
        self.compute();
        self
    }

    pub fn file_tag(&self) -> String {
        if self.span == 1 { self.day.clone() } else { format!("week-{}", self.day) }
    }

    pub fn has_data(&self) -> bool {
        self.recap.as_ref().is_some_and(|r| r.tokens.messages > 0 || !r.ended.is_empty())
    }

    pub fn csv(&self) -> Option<String> {
        self.recap.as_ref().filter(|_| self.has_data()).map(recap_csv)
    }

    pub fn compute(&mut self) {
        let records: Vec<_> = self.history.iter().filter_map(|v| serde_json::from_value(v.clone()).ok()).collect();
        let names = &self.names;
        let project_of = |dir: &str| names.get(dir).cloned().unwrap_or_else(|| dir.to_owned());
        let zone = FixedZone(self.offset_min);
        let recap = build_recap(&RecapInput { day: &self.day, span: self.span, buckets: &self.buckets, project_of: &project_of, history: &records, timeline: None, response: None, now_ms: self.now_ms, zone: &zone });
        let before = period_days(&self.day, self.span * 2);
        self.previous = Some(period_totals(&self.buckets, &before[..self.span])).filter(|p| p.tokens > 0);
        self.recap = Some(recap);
    }

    pub fn step(&mut self, back: bool) {
        let delta = self.span as i64 * if back { -1 } else { 1 };
        let next = shift_day(&self.day, delta);
        if next <= self.today {
            self.day = next;
        }
    }

    pub fn total(&self) -> u64 {
        self.recap.as_ref().map_or(0, |r| r.tokens.input + r.tokens.output + r.tokens.cache_write + r.tokens.cache_read)
    }
}

impl SheetModel for RecapSheet {
    fn id(&self) -> &'static str {
        "recap"
    }
    fn icon(&self) -> Icon {
        Icon::History
    }
    fn title(&self, cx: &App) -> SharedString {
        t(cx, "history.recap.title")
    }
    fn wide(&self) -> bool {
        true
    }
    fn load(&self) -> Option<(&'static str, Vec<Value>)> {
        None
    }
    fn parse(&mut self, _: &Value) -> bool {
        self.compute();
        false
    }
    fn tabs(&self, cx: &App) -> Vec<(&'static str, SharedString)> {
        vec![("day", t(cx, "history.recap.day")), ("week", t(cx, "history.recap.week"))]
    }
    fn tab(&self) -> &'static str {
        if self.span == 1 { "day" } else { "week" }
    }
    fn set_tab(&mut self, tab: &'static str) {
        self.span = if tab == "week" { 7 } else { 1 };
    }
    fn hint(&self, cx: &App) -> Option<SharedString> {
        let days = self.recap.as_ref().map(|r| r.days.clone()).unwrap_or_default();
        let (from, to) = (days.first().cloned().unwrap_or_default(), days.last().cloned().unwrap_or_default());
        Some(if self.span == 1 { t_args(cx, "history.recap.hintDay", &[("day", to)]) } else { t_args(cx, "history.recap.hintWeek", &[("from", from), ("to", to)]) })
    }
    fn stats(&self, cx: &App) -> Vec<(SharedString, SharedString)> {
        let Some(r) = &self.recap else { return Vec::new() };
        let mut v = vec![
            (t(cx, "history.recap.total"), SharedString::from(compact(self.total()))),
            (t(cx, "history.recap.input"), SharedString::from(compact(r.tokens.input))),
            (t(cx, "history.recap.output"), SharedString::from(compact(r.tokens.output))),
            (t(cx, "history.recap.messages"), SharedString::from(r.tokens.messages.to_string())),
        ];
        if !r.ended.is_empty() {
            v.push((t(cx, "x2.recap.ended"), SharedString::from(r.ended.len().to_string())));
        }
        if let Some(p) = change_pct(self.total(), self.previous.map_or(0, |p| p.tokens)) {
            v.push((t(cx, "history.recap.change"), SharedString::from(format!("{p:+}%"))));
        }
        v
    }
    fn rows(&self, cx: &App) -> Vec<SheetRow> {
        let Some(r) = &self.recap else { return Vec::new() };
        let mut out = Vec::new();
        if r.days.len() > 1 {
            let g = t(cx, "history.recap.days").to_string();
            out.extend(r.per_day.iter().map(|d| SheetRow { id: format!("d:{}", d.day), title: d.day.clone(), meta: Some(compact(d.tokens)), group: Some(g.clone()), ..Default::default() }));
        }
        let g = t(cx, "history.recap.models").to_string();
        out.extend(r.models.iter().map(|m| SheetRow { id: format!("m:{}", m.id), title: m.id.clone(), meta: Some(compact(m.tokens)), group: Some(g.clone()), ..Default::default() }));
        let g = t(cx, "history.recap.projects").to_string();
        out.extend(r.projects.iter().map(|p| SheetRow { id: format!("p:{}", p.id), title: crate::vm::share::name(cx, &p.id), meta: Some(compact(p.tokens)), group: Some(g.clone()), ..Default::default() }));
        out
    }
    fn foot(&self, _: &[String], _: &str, cx: &App) -> Vec<SheetAct> {
        vec![
            SheetAct::new("prev", t(cx, "history.recap.prev"), ButtonKind::Ghost).icon(Icon::ArrowLeft),
            SheetAct::new("next", t(cx, "history.recap.next"), ButtonKind::Ghost).enabled(self.day < self.today),
            SheetAct::new("today", t(cx, "history.recap.today"), ButtonKind::Secondary).enabled(self.day != self.today),
            SheetAct::new("csv", t(cx, "x2.recap.csv"), ButtonKind::Ghost).icon(Icon::Download).enabled(self.has_data()),
        ]
    }
    fn act(&mut self, act: &str, _: Option<&str>, _: &[String], _: &str, _: &App) -> Step {
        match act {
            "prev" => self.step(true),
            "next" => self.step(false),
            "today" => self.day = self.today.clone(),
            "csv" => return self.csv().map_or(Step::Nothing, |csv| Step::Event("recap.csv", super::export::payload(&self.file_tag(), &csv))),
            _ => return Step::Nothing,
        }
        Step::Reload
    }
    fn empty(&self, cx: &App) -> (SharedString, SharedString) {
        (t(cx, "history.recap.emptyTitle"), t(cx, "history.recap.emptyBody"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bucket(day: &str, model: &str, project: &str, input: u64, output: u64) -> DtoBucket {
        DtoBucket { key: format!("{day}{model}{project}"), day: day.into(), model: model.into(), project: project.into(), messages: 2, input, output, ..Default::default() }
    }

    #[test]
    fn recap_uses_core_totals_and_steps_back_but_never_past_today() {
        let now = 1_766_300_000_000i64;
        let today = day_key(now, &FixedZone(0));
        let yday = shift_day(&today, -1);
        let b = vec![bucket(&today, "claude-opus-4-5", "/w/orrery", 100, 50), bucket(&yday, "claude-sonnet-4-5", "/w/other", 40, 10)];
        let mut s = RecapSheet::new(&b, now, 0);
        assert_eq!(s.total(), 150);
        assert_eq!(s.recap.as_ref().unwrap().projects[0].id, "orrery");
        assert_eq!(change_pct(150, 50), Some(200));
        assert_eq!(s.previous.map(|p| p.tokens), Some(50));
        s.step(false);
        assert_eq!(s.day, today);
        s.step(true);
        s.compute();
        assert_eq!((s.day.clone(), s.total()), (yday, 50));
        s.span = 7;
        s.day = today.clone();
        s.compute();
        assert_eq!((s.total(), s.recap.as_ref().unwrap().per_day.len()), (200, 7));
        assert_eq!(change_pct(1, 0), None);
    }

    #[test]
    fn csv_lists_ended_sessions_of_the_period_and_defuses_formulas() {
        let now = 1_766_300_000_000i64;
        let today = day_key(now, &FixedZone(0));
        let at = jiff::Timestamp::from_millisecond(now).unwrap().to_string();
        let record = |title: &str, ended: &str| serde_json::json!({"id": title, "title": title, "cwd": "@cwd", "endedAt": ended, "inputTokens": 1, "outputTokens": 2, "cacheReadTokens": 3, "subagents": 0});
        let s = RecapSheet::new(&[], now, 0);
        assert_eq!(s.csv(), None);
        let s = s.with_history(vec![record("=1+1", &at), record("say \"hi\",\nbye", &at), record("-old", "2020-01-01T00:00:00Z"), serde_json::json!({"title": "broken"})]);
        let csv = s.csv().unwrap();
        assert!(csv.starts_with("title,cwd,branch"));
        assert!(csv.contains("\r\n'=1+1,'@cwd,"), "{csv}");
        assert!(csv.contains("\"say \"\"hi\"\",\nbye\""), "{csv}");
        assert!(!csv.contains("-old"));
        assert_eq!(s.file_tag(), today);
    }
}
